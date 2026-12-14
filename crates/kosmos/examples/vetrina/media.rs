//! Pagina «Media» (P-13d): `Picture` caricata, in attesa e mancante; `DropZone` a riposo, con file trascinati sopra
//! (forzato per id, `interact::force_for`) e con l'alternativa da tastiera (a riposo e con il focus forzato). I rilasci veri si contano nella pagina.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use image::{Frame, ImageBuffer};
use kosmos::interact::{ForcedState, force_for};
use kosmos::*;
use kosmos::Text;

pub struct MediaPage {
    gradiente: Arc<RenderImage>,
    ultimo: Option<String>,
}

/// Gradiente diagonale calcolato, per non dipendere da un file: BGRA come lo carica gpui nell'atlante.
fn gradiente() -> Arc<RenderImage> {
    let (w, h) = (320u32, 180u32);
    let mut raw = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let t = (x + y) as f32 / (w + h) as f32;
            raw.extend_from_slice(&[(200. - 120. * t) as u8, (110. + 60. * t) as u8, (60. + 150. * t) as u8, 255]);
        }
    }
    let buffer = ImageBuffer::from_raw(w, h, raw).expect("dimensioni coerenti col buffer");
    Arc::new(RenderImage::new(vec![Frame::new(buffer)]))
}

impl MediaPage {
    pub fn new() -> Self {
        force_for("md-sopra", Some(ForcedState::Drop));
        force_for("md-focus", Some(ForcedState::Focus));
        Self { gradiente: gradiente(), ultimo: None }
    }
}

fn group(title: &'static str, body: impl IntoElement) -> Card {
    Card::new().fill().child(SectionHeader::new(title)).child(div().flex().flex_col().gap_3().pt_3().child(body))
}

fn colonna(nota: &'static str, body: impl IntoElement) -> Div {
    div().flex().flex_col().gap_2().flex_1().min_w(px(180.)).child(body).child(Text::caption(nota).ink(Ink::Fg3))
}

impl Render for MediaPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let img = self.gradiente.clone();
        let img2 = self.gradiente.clone();
        let attesa = |_: &mut Window, _: &mut App| None;
        let rilascio = move |p: &[std::path::PathBuf], _: &mut Window, cx: &mut App| {
            let nomi = p.iter().filter_map(|f| f.file_name()).map(|n| n.to_string_lossy().into_owned()).collect::<Vec<_>>().join(", ");
            this.update(cx, |t, cx| { t.ultimo = Some(nomi); cx.notify(); });
        };
        let r2 = rilascio.clone();
        let ultimo = self.ultimo.clone().unwrap_or_else(|| "—".into());
        div().flex().flex_col().gap_4()
            .child(group("Picture: caricata, in attesa, mancante", div().flex().gap_4()
                .child(colonna("Caricata", Picture::new("md-ok", move |_: &mut Window, _: &mut App| Some(Ok(img.clone())), "Gradiente di prova").h(px(150.))))
                .child(colonna("In attesa: segnaposto con Spinner", Picture::new("md-attesa", attesa, "Immagine in arrivo").h(px(150.))))
                .child(colonna("Mancante: stato d'errore con etichetta", Picture::new("md-manca", "/non/esiste/copertina.png", "Copertina").h(px(150.))))))
            .child(group("Picture: aspect_ratio 2:1 con overlay, e fill nel contenitore", div().flex().gap_4()
                .child(colonna("aspect_ratio(2.0) + overlay: il riquadro evidenziato segue l'immagine", Picture::new("md-ratio", move |_: &mut Window, _: &mut App| Some(Ok(img2.clone())), "Gradiente 2:1").w(px(320.)).aspect_ratio(2.0)
                    .overlay(div().absolute().top(px(8.)).left(px(8.)).child(Pill::new("Riquadro").tone(Tone::Accent)))))
                .child(colonna("fill: riempie il contenitore da 150 px, fallback proprio", div().h(px(150.)).child(Picture::new("md-fill", "/non/esiste/fill.png", "Riempimento").fill().fallback(|_, _| div().size_full().flex().items_center().justify_center().child(Text::caption("Nessuna anteprima")).into_any_element()))))))
            .child(group("DropZone: a riposo e con file trascinati sopra", div().flex().gap_4()
                .child(colonna("A riposo, solo trascinamento", DropZone::new("md-riposo").on_drop(rilascio)))
                .child(colonna("File sopra (stato forzato)", DropZone::new("md-sopra").on_drop(r2)))))
            .child(group("DropZone con alternativa da tastiera (Invio o clic)", div().flex().flex_col().gap_3()
                .child(div().flex().gap_4()
                    .child(colonna("A riposo", DropZone::new("md-sfoglia").on_browse(|_, _| {})))
                    .child(colonna("Con il focus da tastiera (stato forzato)", DropZone::new("md-focus").on_browse(|_, _| {}))))
                .child(Text::caption(format!("Ultimo rilascio: {ultimo}")).ink(Ink::Fg3))))
    }
}
