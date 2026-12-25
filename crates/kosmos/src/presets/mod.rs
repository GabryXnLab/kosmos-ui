//! Temi pronti. Ogni app ha la sua identità; i componenti sono gli stessi.

mod athena;
mod high_contrast;
mod iris;
mod mono;
mod respiro;

pub use athena::athena;
pub use iris::iris;
pub use mono::riftgate_mono;
pub use respiro::respiro;

#[cfg(test)]
mod tests;
