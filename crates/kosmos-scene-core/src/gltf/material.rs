//! Materials and their base color texture.

use std::{collections::HashSet, io::Cursor};

use ::gltf::json::{self, material::AlphaMode, validation::Checked};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

use crate::{Image, ImageId, Material, MaterialId, SceneError, Tint};

use super::{Loader, invalid, item};

/// Linear to sRGB on the color, alpha as it is.
pub(super) fn srgb([r, g, b, a]: [f32; 4]) -> [u8; 4] {
    let encode = |v: f32| {
        let v = v.clamp(0.0, 1.0);
        if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
    };
    [encode(r), encode(g), encode(b), a.clamp(0.0, 1.0)].map(|v| (v * 255.0).round() as u8)
}

impl<'a> Loader<'a> {
    pub(super) fn material(&mut self, index: usize) -> Result<MaterialId, SceneError> {
        if let Some(&id) = self.materials.get(&index) {
            return Ok(id);
        }
        let source = item(&self.root.materials, index, "material")?;
        let pbr = &source.pbr_metallic_roughness;
        let mut base = srgb(pbr.base_color_factor.0);
        if source.alpha_mode == Checked::Valid(AlphaMode::Opaque) {
            base[3] = 255;
        }
        let texture = pbr.base_color_texture.as_ref().map(|t| self.texture(t.index.value())).transpose()?;
        let extensions = source.extensions.as_ref();
        let specular = extensions.and_then(|e| e.specular.as_ref()).map_or([1.0; 3], |s| {
            s.specular_color_factor.0.map(|c| c * s.specular_factor.0)
        });
        let material = Material {
            base: Tint::Srgb(base),
            texture,
            roughness: pbr.roughness_factor.0,
            metallic: pbr.metallic_factor.0,
            emissive: source.emissive_factor.0,
            ior: extensions.and_then(|e| e.ior.as_ref()).map_or(Material::default().ior, |i| i.ior.0),
            specular,
            double_sided: source.double_sided,
        };
        let finite = [material.roughness, material.metallic, material.ior];
        if !finite.iter().chain(&material.emissive).chain(&material.specular).all(|v| v.is_finite()) {
            return Err(SceneError::NotFinite("material"));
        }
        let id = self.scene.add_material(material)?;
        self.materials.insert(index, id);
        Ok(id)
    }

    /// The pixels of every image a primitive may show, from the headers: a file over the limit decodes none. An image
    /// that cannot be read is left to the load itself, which says why if it gets there.
    pub(super) fn pay_images(&mut self) -> Result<(), SceneError> {
        let root = self.root;
        let mut seen = HashSet::new();
        for primitive in root.meshes.iter().flat_map(|m| &m.primitives) {
            let Some(material) = primitive.material.and_then(|m| root.materials.get(m.value())) else { continue };
            let Some(texture) = &material.pbr_metallic_roughness.base_color_texture else { continue };
            let Some(texture) = root.textures.get(texture.index.value()) else { continue };
            let index = texture.source.value();
            if seen.insert(index)
                && let Ok(decoder) = self.decoder(index)
            {
                self.buffer.budget.pixels(decoder.dimensions())?;
            }
        }
        Ok(())
    }

    /// The header of an image read; no pixel yet. Its bytes are paid: many images may share them.
    fn decoder(&mut self, index: usize) -> Result<impl ImageDecoder + 'a, SceneError> {
        let source: &json::Image = item(&self.root.images, index, "image")?;
        let view = source.buffer_view.ok_or_else(|| invalid("external images are not supported"))?;
        let format = match source.mime_type.as_ref().map(|m| m.0.as_str()) {
            Some("image/png") => ImageFormat::Png,
            Some("image/jpeg") => ImageFormat::Jpeg,
            _ => return Err(invalid("only PNG and JPEG images are supported")),
        };
        let bytes = self.buffer.view(view.value())?;
        self.buffer.budget.spend(bytes.len())?;
        let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
        let mut limits = Limits::default();
        limits.max_image_width = Some(8192);
        limits.max_image_height = Some(8192);
        reader.limits(limits);
        reader.into_decoder().map_err(|e| invalid(format!("image {index}: {e}")))
    }

    fn texture(&mut self, index: usize) -> Result<ImageId, SceneError> {
        let index = item(&self.root.textures, index, "texture")?.source.value();
        if let Some(&id) = self.images.get(&index) {
            return Ok(id);
        }
        let decoder = self.decoder(index)?;
        let pixels = DynamicImage::from_decoder(decoder).map_err(|e| invalid(format!("image {index}: {e}")))?;
        let pixels = pixels.into_rgba8();
        let id = self.scene.add_image(Image::new([pixels.width(), pixels.height()], pixels.into_raw())?);
        self.images.insert(index, id);
        Ok(id)
    }
}
