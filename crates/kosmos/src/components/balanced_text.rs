//! Elemento del titolo bilanciato (P-11): modella la riga intera una volta con `shape_line`, sceglie gli a capo con
//! [`super::balance`] alla larghezza che il layout offre e disegna ogni riga. Se lo stile ereditato chiede una riga sola,
//! il troncamento o `line_clamp`, cede a `StyledText`: quelle regole le applica già GPUI.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::*;

use super::balance::{Word, balance, line_widths, word_ranges};

/// Righe scelte dall'ultima misura, lette da `paint`.
#[derive(Default)]
pub(crate) struct Lines {
    ranges: Vec<Range<usize>>,
    font_size: Pixels,
    line_height: Pixels,
    run: Option<TextRun>,
    align: TextAlign,
}

pub(crate) struct BalancedText {
    text: SharedString,
    plain: StyledText,
}

impl BalancedText {
    pub(crate) fn new(text: SharedString) -> Self {
        Self { plain: StyledText::new(text.clone()), text }
    }
}

/// Gli a capo bilanciati di `text`, già modellato su una riga in `full`, alla larghezza `max`: intervalli di byte delle
/// righe e larghezza della più larga. È ciò che `Text` fa nei titoli; pubblico per i test e le misure.
pub fn balanced_lines(text: &str, full: &ShapedLine, max: Pixels) -> (Vec<Range<usize>>, Pixels) {
    let ranges = word_ranges(text);
    if ranges.is_empty() || full.width <= max {
        return (std::iter::once(0..text.len()).collect(), full.width);
    }
    let words: Vec<Word> = ranges.iter().map(|&(s, e)| Word { start: f32::from(full.x_for_index(s)), end: f32::from(full.x_for_index(e)) }).collect();
    let starts = balance(&words, f32::from(max));
    let widest = line_widths(&words, &starts).into_iter().fold(0., f32::max);
    let lines = starts
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let e = starts.get(i + 1).map_or(ranges.len(), |&n| n);
            ranges[s].0..ranges[e - 1].1
        })
        .collect();
    (lines, px(widest))
}

impl Element for BalancedText {
    /// `None`: cede a `StyledText`.
    type RequestLayoutState = Option<Rc<RefCell<Lines>>>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, id: Option<&GlobalElementId>, iid: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, Self::RequestLayoutState) {
        let style = window.text_style();
        if style.white_space == WhiteSpace::Nowrap || style.line_clamp.is_some() || style.text_overflow.is_some() || self.text.contains('\n') {
            let (layout, ()) = self.plain.request_layout(id, iid, window, cx);
            return (layout, None);
        }
        let rem = window.rem_size();
        let lines = Rc::new(RefCell::new(Lines {
            ranges: Vec::new(),
            font_size: style.font_size.to_pixels(rem),
            line_height: style.line_height_in_pixels(rem),
            run: Some(style.to_run(self.text.len())),
            align: style.text_align,
        }));
        let (text, measured) = (self.text.clone(), lines.clone());
        let layout = window.request_measured_layout(Style::default(), move |known, avail, window, _| {
            let mut l = measured.borrow_mut();
            let Some(run) = l.run.clone() else { return Size::default() };
            let full = window.text_system().shape_line(text.clone(), l.font_size, &[run], None);
            let max = known.width.unwrap_or(match avail.width {
                AvailableSpace::Definite(w) => w,
                AvailableSpace::MinContent => Pixels::ZERO,
                AvailableSpace::MaxContent => full.width,
            });
            let (ranges, width) = balanced_lines(&text, &full, max);
            let h = l.line_height * ranges.len() as f32;
            l.ranges = ranges;
            size(width.ceil(), h)
        });
        (layout, Some(lines))
    }

    fn prepaint(&mut self, id: Option<&GlobalElementId>, iid: Option<&InspectorElementId>, bounds: Bounds<Pixels>, state: &mut Self::RequestLayoutState, window: &mut Window, cx: &mut App) {
        if state.is_some() && crate::inspect::is_active() {
            crate::inspect::record_block(&self.text, bounds, window);
        }
        if state.is_none() {
            self.plain.prepaint(id, iid, bounds, &mut (), window, cx);
            if crate::inspect::is_active() {
                crate::inspect::record_layout(self.plain.layout(), &self.text, window);
            }
        }
    }

    fn paint(&mut self, id: Option<&GlobalElementId>, iid: Option<&InspectorElementId>, bounds: Bounds<Pixels>, state: &mut Self::RequestLayoutState, _: &mut (), window: &mut Window, cx: &mut App) {
        let Some(lines) = state else {
            self.plain.paint(id, iid, bounds, &mut (), &mut (), window, cx);
            return;
        };
        let l = lines.borrow();
        let Some(run) = l.run.clone() else { return };
        for (i, r) in l.ranges.iter().enumerate() {
            let piece: SharedString = self.text[r.clone()].to_string().into();
            let shaped = window.text_system().shape_line(piece, l.font_size, &[TextRun { len: r.len(), ..run.clone() }], None);
            let origin = point(bounds.origin.x, bounds.origin.y + l.line_height * i as f32);
            // Un errore di pittura del testo (glifo mancante) lascia la riga vuota, come fa `StyledText`.
            let _ = shaped.paint(origin, l.line_height, l.align, Some(bounds.size.width), window, cx);
        }
    }
}
