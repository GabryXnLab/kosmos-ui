//! Accessors, read from the BIN chunk with every range checked.

use ::gltf::json::{
    self,
    accessor::{ComponentType, Type},
    validation::{Checked, USize64},
};

use crate::SceneError;

use super::{budget::Budget, invalid, item};

/// The shape an accessor is expected to have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Scalar,
    Vec2,
    Vec3,
    Vec4,
    Mat4,
}

impl Kind {
    fn components(self) -> usize {
        match self {
            Self::Scalar => 1,
            Self::Vec2 => 2,
            Self::Vec3 => 3,
            Self::Vec4 => 4,
            Self::Mat4 => 16,
        }
    }

    fn of(type_: Type) -> Option<Self> {
        match type_ {
            Type::Scalar => Some(Self::Scalar),
            Type::Vec2 => Some(Self::Vec2),
            Type::Vec3 => Some(Self::Vec3),
            Type::Vec4 => Some(Self::Vec4),
            Type::Mat4 => Some(Self::Mat4),
            Type::Mat2 | Type::Mat3 => None,
        }
    }
}

/// The values of an accessor as they are stored.
pub(super) struct Values {
    pub data: Vec<f64>,
    pub component: ComponentType,
    pub normalized: bool,
}

pub(super) struct Buffer<'a> {
    root: &'a json::Root,
    bin: &'a [u8],
    /// Many accessors over the same bytes, or without any, could otherwise ask for any amount of memory.
    pub budget: Budget,
}

/// Indices and values of the elements a sparse accessor replaces.
type Replaced = (Vec<f64>, Vec<f64>);

impl<'a> Buffer<'a> {
    pub fn new(root: &'a json::Root, bin: &'a [u8], file_bytes: usize) -> Result<Self, SceneError> {
        if root.buffers.iter().any(|b| b.uri.is_some()) || root.buffers.len() > 1 {
            return Err(invalid("external buffers are not supported"));
        }
        if root.buffers.iter().any(|b| b.byte_length.0 > bin.len() as u64) {
            return Err(invalid("the buffer is longer than the BIN chunk"));
        }
        Ok(Self { root, bin, budget: Budget::new(file_bytes) })
    }

    /// The bytes of a buffer view.
    pub fn view(&self, index: usize) -> Result<&'a [u8], SceneError> {
        let view = item(&self.root.buffer_views, index, "buffer view")?;
        let start = offset(view.byte_offset);
        let end = start.saturating_add(offset(Some(view.byte_length)));
        item(&self.root.buffers, view.buffer.value(), "buffer")?;
        self.bin.get(start..end).ok_or_else(|| invalid("a buffer view leaves the buffer"))
    }

    pub fn count(&self, index: usize) -> Result<usize, SceneError> {
        Ok(offset(Some(item(&self.root.accessors, index, "accessor")?.count)))
    }

    /// The accessor and its component type, if it has the shape `kind`.
    fn accessor(&self, index: usize, kind: Kind) -> Result<(&'a json::Accessor, ComponentType), SceneError> {
        let accessor = item(&self.root.accessors, index, "accessor")?;
        let Checked::Valid(component) = accessor.component_type else { return Err(invalid("bad component type")) };
        let found = match accessor.type_ {
            Checked::Valid(t) => Kind::of(t),
            Checked::Invalid => None,
        };
        if found != Some(kind) {
            return Err(invalid(format!("accessor {index} is not {kind:?}")));
        }
        Ok((accessor, component.0))
    }

    /// `count × components` values, sparse replacements applied.
    pub fn values(&mut self, index: usize, kind: Kind) -> Result<Values, SceneError> {
        let (accessor, component) = self.accessor(index, kind)?;
        let width = kind.components();
        let count = offset(Some(accessor.count));
        let total = count.saturating_mul(width);
        // Every component ends up in four bytes at most.
        self.budget.spend(total.saturating_mul(4))?;
        let mut data = match accessor.buffer_view {
            Some(view) => {
                let stride = item(&self.root.buffer_views, view.value(), "buffer view")?.byte_stride.map(|s| s.0);
                let bytes = self.view(view.value())?;
                read(bytes, offset(accessor.byte_offset), stride, count, width, component)?
            }
            None => vec![0.0; total],
        };
        if let Some((indices, replaced)) = self.replaced(accessor, width, component)? {
            for (i, element) in indices.iter().zip(replaced.chunks_exact(width)) {
                let i = *i as usize;
                data[i * width..(i + 1) * width].copy_from_slice(element);
            }
        }
        Ok(Values { data, component, normalized: accessor.normalized })
    }

    /// The sparse part of an accessor, with its indices checked.
    fn replaced(
        &self,
        accessor: &json::Accessor,
        width: usize,
        component: ComponentType,
    ) -> Result<Option<Replaced>, SceneError> {
        let Some(sparse) = &accessor.sparse else { return Ok(None) };
        let count = offset(Some(accessor.count));
        let changed = offset(Some(sparse.count));
        if changed > count {
            return Err(invalid("more sparse values than elements"));
        }
        let Checked::Valid(index_type) = sparse.indices.component_type else {
            return Err(invalid("bad sparse index type"));
        };
        if index_type.0 == ComponentType::F32 {
            return Err(invalid("bad sparse index type"));
        }
        let at = self.view(sparse.indices.buffer_view.value())?;
        let indices = read(at, offset(Some(sparse.indices.byte_offset)), None, changed, 1, index_type.0)?;
        let at = self.view(sparse.values.buffer_view.value())?;
        let replaced = read(at, offset(Some(sparse.values.byte_offset)), None, changed, width, component)?;
        let mut after = 0;
        for i in &indices {
            let i = *i as usize;
            if i < after || i >= count {
                return Err(invalid("sparse indices must increase and stay inside the accessor"));
            }
            after = i + 1;
        }
        Ok(Some((indices, replaced)))
    }

    /// The elements of a `VEC3` accessor that are not zero, by increasing index. Without a buffer view only the stored
    /// sparse values are read: the cost does not grow with the count.
    pub fn displacements(&mut self, index: usize) -> Result<Vec<(u32, [f32; 3])>, SceneError> {
        let (accessor, component) = self.accessor(index, Kind::Vec3)?;
        let (indices, values) = if accessor.buffer_view.is_some() {
            (None, self.floats(index, Kind::Vec3)?)
        } else {
            let Some((indices, values)) = self.replaced(accessor, 3, component)? else { return Ok(Vec::new()) };
            self.budget.spend(indices.len().saturating_mul(16))?;
            (Some(indices), to_floats(values, component, accessor.normalized, index)?)
        };
        let at = |i: usize| indices.as_ref().map_or(i as u32, |indices| indices[i] as u32);
        let elements = values.as_chunks::<3>().0.iter().enumerate();
        Ok(elements.filter(|(_, v)| **v != [0.0; 3]).map(|(i, v)| (at(i), *v)).collect())
    }

    /// Floats, or integers normalized to `0..=1` or `-1..=1`.
    pub fn floats(&mut self, index: usize, kind: Kind) -> Result<Vec<f32>, SceneError> {
        let values = self.values(index, kind)?;
        to_floats(values.data, values.component, values.normalized, index)
    }

    /// Fixed-size groups of [`Buffer::floats`].
    pub fn arrays<const N: usize>(&mut self, index: usize, kind: Kind) -> Result<Vec<[f32; N]>, SceneError> {
        Ok(self.floats(index, kind)?.as_chunks::<N>().0.to_vec())
    }

    /// Unsigned integers, as indices and joints are.
    pub fn unsigned(&mut self, index: usize, kind: Kind) -> Result<Vec<u32>, SceneError> {
        let values = self.values(index, kind)?;
        if !matches!(values.component, ComponentType::U8 | ComponentType::U16 | ComponentType::U32) {
            return Err(invalid(format!("accessor {index} is not made of unsigned integers")));
        }
        Ok(values.data.iter().map(|v| *v as u32).collect())
    }
}

fn to_floats(data: Vec<f64>, component: ComponentType, normalized: bool, index: usize) -> Result<Vec<f32>, SceneError> {
    let scale = match (component, normalized) {
        (ComponentType::F32, _) => 1.0,
        (ComponentType::I8, true) => 127.0,
        (ComponentType::U8, true) => 255.0,
        (ComponentType::I16, true) => 32767.0,
        (ComponentType::U16, true) => 65535.0,
        _ => return Err(invalid(format!("accessor {index} holds integers that are not normalized"))),
    };
    // The smallest signed integer is one step below -1.
    let low = if scale == 1.0 { f64::NEG_INFINITY } else { -1.0 };
    let floats: Vec<f32> = data.iter().map(|v| (v / scale).max(low) as f32).collect();
    if !floats.iter().all(|v| v.is_finite()) {
        return Err(invalid(format!("accessor {index} is not finite")));
    }
    Ok(floats)
}

/// An absent offset is zero; one beyond the address space is beyond any buffer.
fn offset(value: Option<USize64>) -> usize {
    value.map_or(0, |v| usize::try_from(v.0).unwrap_or(usize::MAX))
}

fn read(
    bytes: &[u8],
    start: usize,
    stride: Option<usize>,
    count: usize,
    width: usize,
    component: ComponentType,
) -> Result<Vec<f64>, SceneError> {
    let size = component.size();
    let element = size * width;
    let stride = stride.unwrap_or(element);
    if count == 0 {
        return Ok(Vec::new());
    }
    let end = (count - 1).checked_mul(stride).and_then(|n| n.checked_add(start)).and_then(|n| n.checked_add(element));
    if stride < element || end.is_none_or(|end| end > bytes.len()) {
        return Err(invalid("an accessor leaves its buffer view"));
    }
    let mut out = Vec::with_capacity(count * width);
    for i in 0..count {
        let at = &bytes[start + i * stride..start + i * stride + element];
        out.extend(at.chunks_exact(size).map(|b| match component {
            ComponentType::I8 => f64::from(b[0] as i8),
            ComponentType::U8 => f64::from(b[0]),
            ComponentType::I16 => f64::from(i16::from_le_bytes([b[0], b[1]])),
            ComponentType::U16 => f64::from(u16::from_le_bytes([b[0], b[1]])),
            ComponentType::U32 => f64::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]])),
            ComponentType::F32 => f64::from(f32::from_le_bytes([b[0], b[1], b[2], b[3]])),
        }));
    }
    Ok(out)
}
