//! Strumenti di livello MATLAB, generici: ispettore di parametri e console comandi.

mod console;
mod history;
mod inspector;
mod numeric;
mod param;
mod spec;
mod transport;
mod value_row;

pub use console::{Console, ConsoleEvent, DEFAULT_MAX_LINES, Line};
pub use history::History;
pub use inspector::ParamInspector;
pub use numeric::{Scale, format_param, from_slider, parse_number, snap, to_slider};
pub use param::{Param, ParamEvent, ParamRow};
pub use spec::{ParamSpec, ParamValue};
pub use transport::{SPEEDS, Transport, fraction_time, format_time, speed_index, speed_label, time_fraction};
pub use value_row::ValueRow;
