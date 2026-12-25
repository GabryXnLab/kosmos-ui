//! Motore minimo su wgpu, incluso da L1 (wgpu 30) e L2 (wgpu 31): ombra 2048², MSAA 4×, 202 disegni per passata.
use crate::scena::{self, MESH, Vertice};
use glam::{Mat4, Vec3};
use wgpu::*;

pub struct Motore {
    quadro: Buffer, oggetti: Buffer, ossa: Buffer, vertici: Buffer, indici: Buffer,
    disegni: Vec<(u32, u32, i32)>,
    g0: BindGroup, g1: BindGroup,
    ombra: TextureView, msaa: TextureView, profondita: TextureView,
    p_ombra: [RenderPipeline; 2], p_colore: [RenderPipeline; 2],
    aspetto: f32, campioni: u32,
    pub tempi: Option<QuerySet>,
}

fn tex(d: &Device, w: u32, h: u32, n: u32, f: TextureFormat, u: TextureUsages) -> TextureView {
    crate::tela(d, w, h, n, f, u).create_view(&Default::default())
}

/// Tagli da provare se la GPU non basta: `OMBRA=1024 MSAA=1` (wgpu garantisce solo 1 e 4 campioni).
fn env(nome: &str, se_manca: u32) -> u32 { std::env::var(nome).map_or(se_manca, |v| v.parse().unwrap()) }

impl Motore {
    pub fn nuovo(d: &Device, q: &Queue, w: u32, h: u32, formato: TextureFormat) -> Self {
        let (lato, campioni) = (env("OMBRA", 2048), env("MSAA", 4));
        let (mut v, mut i, mut disegni) = (vec![], vec![], vec![]);
        let mut metti = |(a, b): (Vec<Vertice>, Vec<u32>)| {
            disegni.push((i.len() as u32, b.len() as u32, v.len() as i32));
            v.extend(a);
            i.extend(b);
        };
        (0..MESH).for_each(|k| metti(scena::mesh(k)));
        metti(scena::corpo());
        let s = |x, z| Vertice { p: [x, 0., z], n: [0., 1., 0.], giunti: [0; 4], pesi: [0; 4] };
        metti((vec![s(-8., -8.), s(-8., 8.), s(8., -8.), s(8., 8.)], vec![0, 1, 2, 2, 1, 3]));
        let buf = |dim: usize, u| d.create_buffer(&BufferDescriptor { label: None, size: dim as u64, usage: u | BufferUsages::COPY_DST, mapped_at_creation: false });
        let vertici = buf(v.len() * 32, BufferUsages::VERTEX);
        q.write_buffer(&vertici, 0, bytemuck::cast_slice(&v));
        let indici = buf(i.len() * 4, BufferUsages::INDEX);
        q.write_buffer(&indici, 0, bytemuck::cast_slice(&i));
        let quadro = buf(160, BufferUsages::UNIFORM);
        let oggetti = buf((MESH + 2) * 80, BufferUsages::STORAGE);
        let ossa = buf(scena::GIUNTI * 64, BufferUsages::STORAGE);

        let sm = d.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl(include_str!("scena.wgsl").into()) });
        let b = |n, ty| BindGroupLayoutEntry { binding: n, visibility: ShaderStages::VERTEX_FRAGMENT, ty: BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None }, count: None };
        let sola = BufferBindingType::Storage { read_only: true };
        let l0 = d.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[b(0, BufferBindingType::Uniform), b(1, sola), b(2, sola)] });
        let f = |n, ty| BindGroupLayoutEntry { binding: n, visibility: ShaderStages::FRAGMENT, ty, count: None };
        let l1 = d.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[
            f(0, BindingType::Texture { sample_type: TextureSampleType::Depth, view_dimension: TextureViewDimension::D2, multisampled: false }),
            f(1, BindingType::Sampler(SamplerBindingType::Comparison))] });
        let ombra = tex(d, lato, lato, 1, TextureFormat::Depth32Float, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING);
        let confronto = d.create_sampler(&SamplerDescriptor { compare: Some(CompareFunction::LessEqual), mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() });
        let g0 = d.create_bind_group(&BindGroupDescriptor { label: None, layout: &l0, entries: &[
            BindGroupEntry { binding: 0, resource: quadro.as_entire_binding() },
            BindGroupEntry { binding: 1, resource: oggetti.as_entire_binding() },
            BindGroupEntry { binding: 2, resource: ossa.as_entire_binding() }] });
        let g1 = d.create_bind_group(&BindGroupDescriptor { label: None, layout: &l1, entries: &[
            BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&ombra) },
            BindGroupEntry { binding: 1, resource: BindingResource::Sampler(&confronto) }] });
        let bersagli = [Some(formato.into())];
        let pipeline = |vs: &str, colore: bool| {
            let gruppi: &[Option<&BindGroupLayout>] = if colore { &[Some(&l0), Some(&l1)] } else { &[Some(&l0)] };
            let pl = d.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: gruppi, immediate_size: 0 });
            let attr = vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Uint8x4, 3 => Unorm8x4];
            d.create_render_pipeline(&RenderPipelineDescriptor {
                label: None, layout: Some(&pl),
                vertex: VertexState { module: &sm, entry_point: Some(vs), compilation_options: Default::default(),
                    buffers: &[Some(VertexBufferLayout { array_stride: 32, step_mode: VertexStepMode::Vertex, attributes: &attr })] },
                primitive: PrimitiveState { cull_mode: colore.then_some(Face::Back), ..Default::default() },
                depth_stencil: Some(DepthStencilState { format: TextureFormat::Depth32Float, depth_write_enabled: Some(true), depth_compare: Some(CompareFunction::Less), stencil: Default::default(), bias: Default::default() }),
                multisample: MultisampleState { count: if colore { campioni } else { 1 }, ..Default::default() },
                fragment: colore.then(|| FragmentState { module: &sm, entry_point: Some("colore"), compilation_options: Default::default(), targets: &bersagli }),
                multiview_mask: None, cache: None,
            })
        };
        let p_ombra = [pipeline("ombra_rigida", false), pipeline("ombra_pelle", false)];
        let p_colore = [pipeline("rigida", true), pipeline("pelle", true)];
        Motore { quadro, oggetti, ossa, vertici, indici, disegni, g0, g1, ombra, p_ombra, p_colore,
            msaa: tex(d, w, h, campioni, formato, TextureUsages::RENDER_ATTACHMENT),
            profondita: tex(d, w, h, campioni, TextureFormat::Depth32Float, TextureUsages::RENDER_ATTACHMENT),
            aspetto: w as f32 / h as f32, campioni,
            tempi: d.features().contains(Features::TIMESTAMP_QUERY).then(|| d.create_query_set(&QuerySetDescriptor { label: None, ty: QueryType::Timestamp, count: 2 })) }
    }

    /// Le pose al tempo `t`, poi le due passate. Chi chiama invia l'encoder.
    pub fn disegna(&self, q: &Queue, enc: &mut CommandEncoder, bersaglio: &TextureView, t: f32) {
        let vp = Mat4::perspective_rh(scena::FOV, self.aspetto, 0.1, 60.) * Mat4::look_at_rh(scena::OCCHIO, scena::MIRA, Vec3::Y);
        let dir = scena::LUCE.normalize();
        let luce = Mat4::orthographic_rh(-7., 7., -7., 7., 0.1, 24.) * Mat4::look_at_rh(-dir * 12., Vec3::ZERO, Vec3::Y);
        let mut u = [[0f32; 4]; 10];
        u[..4].copy_from_slice(&vp.to_cols_array_2d());
        u[4..8].copy_from_slice(&luce.to_cols_array_2d());
        u[8] = scena::OCCHIO.extend(1.).into();
        u[9] = dir.extend(0.).into();
        q.write_buffer(&self.quadro, 0, bytemuck::cast_slice(&u));
        let mut o = [[[0f32; 4]; 5]; MESH + 2];
        for (k, o) in o.iter_mut().enumerate() {
            let m = if k < MESH { let (p, r) = scena::posa(k, t); Mat4::from_rotation_translation(r, p) } else { Mat4::IDENTITY };
            o[..4].copy_from_slice(&m.to_cols_array_2d());
            o[4] = match k { MESH => [0.75, 0.42, 0.25, 1.], k if k > MESH => [0.5, 0.52, 0.56, 1.], k => scena::colore(k) };
        }
        q.write_buffer(&self.oggetti, 0, bytemuck::cast_slice(&o));
        q.write_buffer(&self.ossa, 0, bytemuck::cast_slice(&scena::palette(t)));

        let prof = |vista| RenderPassDepthStencilAttachment { view: vista, depth_ops: Some(Operations { load: LoadOp::Clear(1.), store: StoreOp::Store }), stencil_ops: None };
        let ts = |a, b| self.tempi.as_ref().map(|query_set| RenderPassTimestampWrites { query_set, beginning_of_pass_write_index: a, end_of_pass_write_index: b });
        {
            let mut p = enc.begin_render_pass(&RenderPassDescriptor { depth_stencil_attachment: Some(prof(&self.ombra)), timestamp_writes: ts(Some(0), None), ..Default::default() });
            p.set_bind_group(0, &self.g0, &[]);
            self.oggetti_in(&mut p, &self.p_ombra);
        }
        let mut z = prof(&self.profondita);
        z.depth_ops = Some(Operations { load: LoadOp::Clear(1.), store: StoreOp::Discard });
        let (vista, risolta) = if self.campioni > 1 { (&self.msaa, Some(bersaglio)) } else { (bersaglio, None) };
        let store = if self.campioni > 1 { StoreOp::Discard } else { StoreOp::Store };
        let mut p = enc.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(RenderPassColorAttachment { view: vista, depth_slice: None, resolve_target: risolta,
                ops: Operations { load: LoadOp::Clear(Color { r: 0.12, g: 0.13, b: 0.16, a: 1. }), store } })],
            depth_stencil_attachment: Some(z), timestamp_writes: ts(None, Some(1)), ..Default::default() });
        p.set_bind_group(0, &self.g0, &[]);
        p.set_bind_group(1, &self.g1, &[]);
        self.oggetti_in(&mut p, &self.p_colore);
    }

    fn oggetti_in(&self, p: &mut RenderPass, pl: &[RenderPipeline; 2]) {
        p.set_vertex_buffer(0, self.vertici.slice(..));
        p.set_index_buffer(self.indici.slice(..), IndexFormat::Uint32);
        p.set_pipeline(&pl[0]);
        for (k, &(da, n, base)) in self.disegni.iter().enumerate() {
            if k == MESH { p.set_pipeline(&pl[1]) } else if k == MESH + 1 { p.set_pipeline(&pl[0]) }
            p.draw_indexed(da..da + n, base, k as u32..k as u32 + 1);
        }
    }
}
