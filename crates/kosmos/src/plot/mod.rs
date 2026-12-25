//! Grafici 2D di livello professionale (assi, zoom, pan, cursore, decimazione, SVG), sparkline e tile metrica.

pub mod chart;
mod decimate;
mod heatmap;
mod metric;
mod number_line;
pub mod paint;
mod render;
mod series;
mod spark_cells;
mod sparkline;
mod state_timeline;
mod state;
mod svg;
mod ticks;

pub use chart::band::{Band, BandChart};
pub use chart::bars::{BarChart, Bars};
pub use chart::graph::{GraphEdge, GraphMap, GraphMapEvent, GraphNode};
pub use chart::heat::CalendarHeatmap;
pub use chart::net::{LegendItem, LinkDiagram, LinkEnd, LinkLook, LinkRate, PipelineEnd, PipelineFlow, PipelineStage, NetBadge, NetEdge, NetEvent, NetGraph, NetLegend, NetMode, NetNode, NetWheel};
pub use chart::radar::{Radar, RadarChart};
pub use chart::rounds::{Donut, Gauge, RadialBar, Ring, Slice};
pub use chart::{AreaChart, Chart, LineChart};
pub use heatmap::{HeatRow, Heatmap, heat_cells};
pub use decimate::{Nearest, decimate_minmax, fit_ranges, nearest_point, pan_range, zoom_range};
pub use metric::{MetricTile, metric_text};
pub use number_line::{Interval, LineMark, LineRun, NumberLine, NumberLineLayout, number_line_layout};
pub use render::Plot;
pub use series::{Range, Series, SeriesStyle};
pub use spark_cells::{SparkBars, SparkStrip};
pub use sparkline::Sparkline;
pub use state::PlotState;
pub use state_timeline::{StateKind, StateRow, StateTimeline, hatch_lines, state_spans};
pub use svg::to_svg;
pub use ticks::{format_tick, format_tick_in, localize, nice_ticks};
