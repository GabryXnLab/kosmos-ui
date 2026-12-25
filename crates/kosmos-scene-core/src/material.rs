use std::sync::Arc;

use crate::{ImageId, SceneError};

/// Role of a color. The theme of the app decides its value, so a scene follows light, dark and brand by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum SceneToken {
    /// An object with no meaning of its own.
    #[default]
    Neutral,
    /// Context, behind what matters.
    Muted,
    Accent,
    Ok,
    Warn,
    Danger,
    Info,
    /// A value nobody measured: never a state color.
    Unknown,
    /// Categories; wraps around the length of the palette series.
    Series(u8),
    Selection,
    Ground,
    Grid,
    AxisX,
    AxisY,
    AxisZ,
    Background,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tint {
    Token(SceneToken),
    /// sRGB and straight alpha: only for colors that belong to the data (a texture, a brand), not to the interface.
    Srgb([u8; 4]),
}

impl Tint {
    /// sRGB and straight alpha, with `token` giving the value of each role.
    pub fn resolve(self, token: impl FnOnce(SceneToken) -> [u8; 4]) -> [u8; 4] {
        match self {
            Self::Token(role) => token(role),
            Self::Srgb(color) => color,
        }
    }
}

impl Default for Tint {
    fn default() -> Self {
        Self::Token(SceneToken::default())
    }
}

/// Metallic-roughness surface, with the glTF meaning of each value.
#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    /// Multiplies the texture and the vertex colors.
    pub base: Tint,
    pub texture: Option<ImageId>,
    pub roughness: f32,
    pub metallic: f32,
    /// Linear light added to the surface.
    pub emissive: [f32; 3],
    pub ior: f32,
    /// Linear specular color, may exceed 1.
    pub specular: [f32; 3],
    pub double_sided: bool,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            base: Tint::default(),
            texture: None,
            roughness: 0.7,
            metallic: 0.0,
            emissive: [0.0; 3],
            ior: 1.5,
            specular: [1.0; 3],
            double_sided: false,
        }
    }
}

/// Texture pixels: sRGB, straight alpha, rows from the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub(crate) size: [u32; 2],
    pub(crate) rgba: Arc<[u8]>,
}

impl Image {
    pub fn new(size: [u32; 2], rgba: impl Into<Arc<[u8]>>) -> Result<Self, SceneError> {
        let rgba = rgba.into();
        let expected = size[0] as usize * size[1] as usize * 4;
        if expected == 0 {
            return Err(SceneError::NotPositive("image size"));
        }
        if rgba.len() != expected {
            return Err(SceneError::LengthMismatch { attribute: "image", found: rgba.len(), expected });
        }
        Ok(Self { size, rgba })
    }

    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }
}
