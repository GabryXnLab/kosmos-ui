//! What a file may make the loader hold.
//!
//! JSON read once costs what its bytes cost. Everything else is paid here before it is allocated: what accessors
//! decode to, what is copied to more than one place, and the pixels of the images.

use crate::SceneError;

use super::invalid;

/// Bytes held for each byte of the file, on top of [`FLOOR`].
const PER_BYTE: usize = 16;
const FLOOR: usize = 4 << 20;
/// Over all the images: compression has no useful ratio to the file, so they have a fixed limit (512 MiB of RGBA).
const PIXELS: u64 = 1 << 27;

pub(super) struct Budget {
    bytes: usize,
    pixels: u64,
}

impl Budget {
    pub fn new(file_bytes: usize) -> Self {
        Self { bytes: file_bytes.saturating_mul(PER_BYTE).saturating_add(FLOOR), pixels: PIXELS }
    }

    pub fn spend(&mut self, bytes: usize) -> Result<(), SceneError> {
        self.bytes = self
            .bytes
            .checked_sub(bytes)
            .ok_or_else(|| invalid("the file asks for more data than its size can justify"))?;
        Ok(())
    }

    /// A paid copy.
    pub fn copy<T: Clone>(&mut self, items: &[T]) -> Result<Vec<T>, SceneError> {
        self.spend(size_of_val(items))?;
        Ok(items.to_vec())
    }

    pub fn pixels(&mut self, (width, height): (u32, u32)) -> Result<(), SceneError> {
        self.pixels = self
            .pixels
            .checked_sub(u64::from(width) * u64::from(height))
            .ok_or_else(|| invalid("the images have too many pixels"))?;
        Ok(())
    }
}
