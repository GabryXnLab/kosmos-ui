//! `NetGraph`: grafo a rete con disposizione a forze stabile. Geometria pura (V-32: `layout`, `quad`, `seed`), scena e stato puri (`scene`, `state`, `camera`, `lod`), vista GPUI
//! (`view`, `paint`, `legend`; V-33). I modi Radiale/Livelli/Tempo (`modes`) e i gruppi collassabili (`group`) sono V-34.

pub mod camera;
pub mod group;
mod label_place;
pub mod minimap;
pub mod layout;
pub mod legend;
pub mod lod;
pub mod model;
pub mod modes;
mod obstacles;
mod paint;
mod paint_extra;
mod paint_flow;
mod quad;
pub mod scene;
mod seed;
pub mod state;
pub mod tiers;
pub mod view;

pub use layout::{EdgeSpec, ForceLayout, GOLDEN_ANGLE, NodeSpec, Params};
pub use model::{LegendItem, NetBadge, NetEdge, NetEvent, NetLegend, NetMode, NetNode, NetWheel};
pub use seed::{group_center, id_hash};
pub use view::NetGraph;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tree_tests;
#[cfg(test)]
mod view_tests;
#[cfg(test)]
mod mode_tests;
#[cfg(test)]
mod fixed_tests;
