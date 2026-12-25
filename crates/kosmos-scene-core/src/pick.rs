use glam::{DMat3, DMat4, DVec3, Vec3};

use crate::{Mesh, NodeId, Ray, Scene};

/// What a ray meets first ([`Scene::pick`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    pub node: NodeId,
    /// In data space.
    pub point: [f64; 3],
    /// Along the ray, in display space.
    pub distance: f64,
    /// Position in the mesh of the node: its vertices are `indices[3 * triangle..][..3]`.
    pub triangle: u32,
}

/// Columns closer than this to lying in one plane (scale 0, also inherited) have no usable inverse.
const FLAT: f64 = 1e-12;
/// Barycentric slack: a ray through a shared edge must not slip between the two triangles.
const EDGE: f64 = 1e-9;

impl Scene {
    /// The nearest triangle in front of the origin of a display space ray (from [`crate::Camera::ray`]), among the
    /// nodes that are visible, with their ancestors, and `pickable`. Lines, arrows, points and labels do not count.
    ///
    /// A back face is not drawn and so is not picked, unless the material is `double_sided`. A negative scale keeps the
    /// outside of a mesh outside, as in glTF. Skinned and morphed meshes are picked in their **rest shape**. At the
    /// same distance the lower node wins, then the lower triangle.
    ///
    /// The first call on a mesh builds its acceleration structure, shared by the clones of the scene.
    pub fn pick(&self, ray: Ray) -> Option<Hit> {
        let mut matrices = Vec::new();
        self.world_matrices(&mut matrices);
        let (origin, direction) = (DVec3::from(ray.origin), DVec3::from(ray.direction));
        let mut best = Nearest { distance: f64::INFINITY, triangle: 0 };
        let mut found = None;
        for (id, node) in self.nodes() {
            let (true, Some(mesh), Some(matrix)) = (node.pickable, node.mesh, matrices[id.index()]) else { continue };
            let Some(inverse) = invert(&matrix) else { continue };
            let Some((mesh, bvh)) = self.accelerated(mesh) else { continue };
            // The direction is not normalized again, so the parameter stays the display distance.
            let local = Local {
                origin: inverse * (origin - matrix.w_axis.truncate()),
                direction: inverse * direction,
                double_sided: node.material.and_then(|m| self.material(m)).is_some_and(|m| m.double_sided),
            };
            let before = best.distance;
            bvh.nearest(mesh, &local, &mut best);
            if best.distance < before {
                found = Some(id);
            }
        }
        Some(Hit {
            node: found?,
            point: self.to_data(ray.at(best.distance)),
            distance: best.distance,
            triangle: best.triangle,
        })
    }
}

fn invert(matrix: &DMat4) -> Option<DMat3> {
    let linear = DMat3::from_mat4(*matrix);
    let lengths = linear.x_axis.length() * linear.y_axis.length() * linear.z_axis.length();
    (linear.determinant().abs() > FLAT * lengths).then(|| linear.inverse())
}

/// A ray in the space of one mesh.
struct Local {
    origin: DVec3,
    direction: DVec3,
    double_sided: bool,
}

struct Nearest {
    distance: f64,
    triangle: u32,
}

/// Möller–Trumbore. In local space the front face is the same test whatever the sign of the scale.
fn intersect(ray: &Local, [a, b, c]: [DVec3; 3]) -> Option<f64> {
    let (e1, e2) = (b - a, c - a);
    // Exactly zero for collinear `f32` vertices: a degenerate triangle never gets past this.
    let normal = e1.cross(e2);
    let det = -ray.direction.dot(normal);
    if det == 0.0 || (det < 0.0 && !ray.double_sided) {
        return None;
    }
    let s = ray.origin - a;
    let r = s.cross(ray.direction);
    let (u, v, t) = (e2.dot(r) / det, -e1.dot(r) / det, s.dot(normal) / det);
    (u >= -EDGE && v >= -EDGE && u + v <= 1.0 + EDGE && t >= 0.0).then_some(t)
}

fn corners(mesh: &Mesh, triangle: u32) -> [Vec3; 3] {
    let first = triangle as usize * 3;
    [0, 1, 2].map(|i| Vec3::from(mesh.positions[mesh.indices[first + i] as usize]))
}

const LEAF: usize = 4;
const BINS: usize = 12;
/// Past this depth the split halves the triangles, which bounds the depth of any mesh below [`STACK`].
const SAH_DEPTH: u32 = 40;
const STACK: usize = 96;

#[derive(Debug, Clone, Copy)]
struct Bounds {
    min: Vec3,
    max: Vec3,
}

impl Bounds {
    const EMPTY: Self = Self { min: Vec3::INFINITY, max: Vec3::NEG_INFINITY };

    fn grow(&mut self, other: Self) {
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
    }

    /// Half of the surface.
    fn area(&self) -> f32 {
        let d = (self.max - self.min).max(Vec3::ZERO);
        d.x * d.y + d.y * d.z + d.z * d.x
    }

    /// Distance at which the ray enters, if it does so before `limit`.
    fn entry(&self, ray: &Local, inverse: DVec3, limit: f64) -> Option<f64> {
        let (mut near, mut far) = (0.0_f64, limit);
        for axis in 0..3 {
            let a = (f64::from(self.min[axis]) - ray.origin[axis]) * inverse[axis];
            let b = (f64::from(self.max[axis]) - ray.origin[axis]) * inverse[axis];
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
        (near <= far).then_some(near)
    }
}

/// A leaf holds `order[first..first + count]`; an inner node (`count` 0) has its children at the next index and `first`.
#[derive(Debug)]
struct BvhNode {
    bounds: Bounds,
    first: u32,
    count: u32,
}

/// Bounding volume hierarchy of one mesh, in its own space.
#[derive(Debug)]
pub(crate) struct Bvh {
    nodes: Vec<BvhNode>,
    order: Vec<u32>,
}

struct Item {
    bounds: Bounds,
    center: Vec3,
    triangle: u32,
}

impl Bvh {
    pub(crate) fn new(mesh: &Mesh) -> Self {
        // The boxes are slightly larger than the triangles, so that rounding never prunes a hit on a flat face.
        let largest = mesh.positions.iter().flatten().fold(0.0_f32, |m, v| m.max(v.abs()));
        let pad = Vec3::splat((largest * 8.0 * f32::EPSILON).max(f32::MIN_POSITIVE));
        let mut items: Vec<Item> = (0..mesh.triangle_count() as u32)
            .map(|triangle| {
                let [a, b, c] = corners(mesh, triangle);
                let (min, max) = (a.min(b).min(c), a.max(b).max(c));
                Item { bounds: Bounds { min: min - pad, max: max + pad }, center: min.midpoint(max), triangle }
            })
            .collect();
        let mut nodes = Vec::with_capacity(items.len() / 2);
        if !items.is_empty() {
            build(&mut nodes, &mut items, 0, 0);
        }
        Self { nodes, order: items.iter().map(|i| i.triangle).collect() }
    }

    /// Replaces `best` with a nearer hit, or with a lower triangle at the same distance.
    fn nearest(&self, mesh: &Mesh, ray: &Local, best: &mut Nearest) {
        let inverse = ray.direction.recip();
        if self.nodes.first().and_then(|n| n.bounds.entry(ray, inverse, best.distance)).is_none() {
            return;
        }
        let mut stack = [(0_u32, 0.0_f64); STACK];
        let mut len = 1;
        while len > 0 {
            len -= 1;
            let (index, entry) = stack[len];
            if entry > best.distance {
                continue;
            }
            let node = &self.nodes[index as usize];
            if node.count > 0 {
                for &triangle in &self.order[node.first as usize..][..node.count as usize] {
                    let Some(t) = intersect(ray, corners(mesh, triangle).map(|p| p.as_dvec3())) else { continue };
                    if t < best.distance || (t == best.distance && triangle < best.triangle) {
                        *best = Nearest { distance: t, triangle };
                    }
                }
                continue;
            }
            let mut children = [index + 1, node.first]
                .map(|c| self.nodes[c as usize].bounds.entry(ray, inverse, best.distance).map(|e| (c, e)));
            // The nearer child goes on top.
            if let [Some(a), Some(b)] = children
                && a.1 < b.1
            {
                children.swap(0, 1);
            }
            for child in children.into_iter().flatten() {
                stack[len] = child;
                len += 1;
            }
        }
    }
}

/// Appends the subtree of `items`, which starts at `offset` in the final order.
fn build(nodes: &mut Vec<BvhNode>, items: &mut [Item], offset: u32, depth: u32) {
    let mut bounds = Bounds::EMPTY;
    items.iter().for_each(|i| bounds.grow(i.bounds));
    let index = nodes.len();
    nodes.push(BvhNode { bounds, first: offset, count: items.len() as u32 });
    if items.len() <= LEAF {
        return;
    }
    let middle = split(items, depth);
    let (left, right) = items.split_at_mut(middle);
    build(nodes, left, offset, depth + 1);
    nodes[index].first = nodes.len() as u32;
    nodes[index].count = 0;
    build(nodes, right, offset + middle as u32, depth + 1);
}

/// Reorders `items` in two non empty halves and returns the length of the first: binned surface area heuristic.
fn split(items: &mut [Item], depth: u32) -> usize {
    let mut centers = Bounds::EMPTY;
    items.iter().for_each(|i| centers.grow(Bounds { min: i.center, max: i.center }));
    let size = centers.max - centers.min;
    let axis = size.max_position();
    let scale = BINS as f32 / size[axis];
    let half = items.len() / 2;
    if depth >= SAH_DEPTH || !scale.is_finite() {
        items.select_nth_unstable_by(half, |a, b| a.center[axis].total_cmp(&b.center[axis]));
        return half;
    }
    let bin = |i: &Item| (((i.center[axis] - centers.min[axis]) * scale) as usize).min(BINS - 1);
    let mut bins = [(Bounds::EMPTY, 0_usize); BINS];
    for item in items.iter() {
        let slot = &mut bins[bin(item)];
        slot.0.grow(item.bounds);
        slot.1 += 1;
    }
    let mut right = [0.0_f32; BINS];
    let (mut bounds, mut count) = (Bounds::EMPTY, 0);
    for i in (1..BINS).rev() {
        bounds.grow(bins[i].0);
        count += bins[i].1;
        right[i] = bounds.area() * count as f32;
    }
    let (mut bounds, mut count) = (Bounds::EMPTY, 0);
    let (mut cut, mut cost) = (1, f32::INFINITY);
    for i in 1..BINS {
        bounds.grow(bins[i - 1].0);
        count += bins[i - 1].1;
        let total = bounds.area() * count as f32 + right[i];
        if count > 0 && count < items.len() && total < cost {
            (cut, cost) = (i, total);
        }
    }
    let mut middle = 0;
    for i in 0..items.len() {
        if bin(&items[i]) < cut {
            items.swap(i, middle);
            middle += 1;
        }
    }
    if middle == 0 || middle == items.len() {
        // Only with areas that overflow `f32`.
        return half;
    }
    middle
}
