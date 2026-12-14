//! Temi pronti. Ogni app ha la sua identità; i componenti sono gli stessi.

mod athena;
mod high_contrast;
mod mono;

pub use athena::athena;
pub use mono::riftgate_mono;

#[cfg(test)]
mod tests;
