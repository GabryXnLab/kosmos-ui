//! Pagina «Elementi» della vetrina: i componenti nati dalle lacune trovate portando le schermate di Athena.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct ElementiPage {
    clicks: usize,
    row: usize,
    checks: [bool; 2],
    area: Entity<TextareaState>,
    seg: usize,
    level: f32,
    saved: f32,
    chips: Vec<SharedString>,
    ask: Entity<TextareaState>,
    scelta: Entity<SelectState<SearchableVec<SharedString>>>,
    negato: Entity<SelectState<SearchableVec<SharedString>>>,
    cerca: Entity<InputState>,
    passo: usize,
    diff: Vec<SharedString>,
}

impl ElementiPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            clicks: 0,
            row: 0,
            checks: [true, false],
            seg: 1,
            ask: cx.new(|cx| Composer::state("Chiedi ad Athena…", window, cx)),
            level: 0.35,
            saved: 0.35,
            scelta: select_state(["Tutti i tipi", "Immagini", "Documenti", "Audio"], Some(0), window, cx),
            negato: select_state(["Tutti i tipi", "Immagini", "Documenti", "Audio"], Some(0), window, cx),
            cerca: cx.new(|cx| InputState::new(window, cx).placeholder("Cerca…").default_value("fisica")),
            passo: 1,
            diff: vec!["d1".into()],
            chips: vec!["Fisica 1".into(), "Chimica".into()],
            area: cx.new(|cx| TextareaState::new(window, cx).placeholder("Scrivi una nota…")),
        }
    }
}

fn group(title: &'static str, body: impl IntoElement) -> Card {
    Card::new().child(SectionHeader::new(title)).child(div().flex().flex_col().gap_3().pt_3().child(body))
}

impl Render for ElementiPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks;
        let margini = div()
            .flex()
            .flex_wrap()
            .gap_y_3()
            .items_center()
            .child(Pill::new(format!("Clic: {clicks}")).id("el-pill").tone(Tone::Accent).on_click(cx.listener(|t, _, _, cx| {
                t.clicks += 1;
                cx.notify();
            })))
            .child(Pill::new("Con margine").ml_4())
            .child(Button::new("el-btn", "Bottone con margine").ml_4())
            .child(Card::new().id("el-card").padding(px(12.)).ml_4().flex_none().on_click(cx.listener(|t, _, _, cx| {
                t.clicks += 1;
                cx.notify();
            })).child("Card cliccabile"))
            .child(Card::new().radius(RadiusStep::Md).elevation(Elevation::Flat).padding(px(12.)).ml_4().flex_none().child("Card r_md piatta"))
            .child(
                Card::new()
                    .id("el-card-swap")
                    .padding(px(12.))
                    .ml_4()
                    .flex_none()
                    .w(px(220.))
                    .child("Passa il mouse sul piede")
                    .footer_swap(
                        div().flex().flex_wrap().gap_1().child(Pill::new("Algebra")).child(Pill::new("Esame")),
                        div().flex().gap_2().child(Button::new("el-sw-1", "Apri").primary()).child(Button::new("el-sw-2", "Modifica").ghost()),
                    ),
            );
        let tile = div().flex().items_center().gap_3().children(
            [IconName::BookOpen, IconName::Calculator, IconName::Atom, IconName::FlaskConical, IconName::Globe, IconName::Languages]
                .into_iter()
                .enumerate()
                .map(|(i, n)| IconTile::new(n).series(i).into_any_element())
                .chain([
                    IconTile::new(IconName::Check).tone(Tone::Ok).into_any_element(),
                    IconTile::new(IconName::Bell).tone(Tone::Warn).size(TileSize::Lg).into_any_element(),
                ]),
        );
        let rows = div().flex().flex_col().gap_1().children([("Analisi 1", "12 fonti", "82%", Tone::Ok), ("Fisica 1", "7 fonti", "54%", Tone::Warn), ("Algebra lineare", "3 fonti", "—", Tone::Unknown)].into_iter().enumerate().map(|(i, (t, d, pct, tone))| {
            ListRow::new(("el-row", i), t)
                .detail(d)
                .leading(IconTile::new(IconName::BookOpen).series(i))
                .trailing(Pill::new(pct).tone(tone))
                .selected(self.row == i)
                .on_click(cx.listener(move |t, _, _, cx| {
                    t.row = i;
                    cx.notify();
                }))
        }))
        .child(ListRow::new("el-job", "Lettura OCR · Dispense Fisica 1").date_tile("12", "nov").below(ProgressBar::new(Some(0.64)).color(Kosmos::get(cx).palette().series(1))).meta("pagina 23 di 36", "circa 2 min").read_only())
        .child(ListRow::new("el-job-err", "Verifica sul web · de l'Hôpital").date_tile("13", "nov").below(ProgressBar::new(Some(0.3)).color(Kosmos::get(cx).palette().err)).meta("fonte 1 di 3", "non raggiungibile").meta_tone(Tone::Err).read_only());
        let group_rows = Group::new("Impostazioni").child(ListRow::new("g-1", "Tema").icon(IconName::Palette).value("Scuro").chevron(true).on_click(|_, _, _| {}))
            .child(ListRow::new("g-2", "Sincronizzazione").icon(IconName::Cloud).detail("Ultima: oggi").detail_error().chevron(true))
            .child(ListRow::new("g-3", "Esporta").icon(IconName::Download).disabled("Serve un progetto aperto"))
            .child(ListRow::new("g-4", "Versione").icon(IconName::Info).value("0.17").read_only())
            .child(ListRow::new("g-5", "Elimina dati").icon(IconName::Delete).danger().on_click(|_, _, _| {}));
        let checks = div().flex().flex_col().gap_3().children(["Ricordamelo domani", "Includi le fonti non verificate"].into_iter().enumerate().map(|(i, l)| {
            Checkbox::new(("el-check", i), self.checks[i], l).on_click(cx.listener(move |t, _, _, cx| {
                t.checks[i] = !t.checks[i];
                cx.notify();
            }))
        })).child(Checkbox::new("el-check-dis", true, "Disabilitata").enabled(false)).child(TextArea::new(&self.area).label("Note"));
        let fill_demo = div().h(px(320.)).rounded(Kosmos::get(cx).theme.shape.r_xl).overflow_hidden().child(
            Page::new("Fonti").eyebrow("Page::fill").subtitle("Intestazione ferma, colonne con scorrimento proprio").fill().child(
                div().flex().flex_1().min_h_0().gap_4().children(["Elenco", "Testo"].map(|t| {
                    Card::new().fill().child(SectionHeader::new(t)).child(
                        div().id(t).flex_1().min_h_0().overflow_y_scroll().pt_3().children((1..=30).map(move |i| div().py_1().child(format!("{t}: riga {i}")))),
                    )
                })),
            ),
        );
        let seg = Segmented::new("el-seg", ["Fisica 1", "Analisi 1", "Algebra", "Chimica", "Geometria", "Statistica", "Informatica"], self.seg)
            .wrap(true)
            .on_select({
                let this = cx.entity();
                move |i, _, cx| this.update(cx, |t, cx| {
                    t.seg = i;
                    cx.notify();
                })
            });
        let this = cx.entity();
        let slider = div().flex().flex_col().gap_1().child(div().flex().justify_between().child("Livello (salvato al rilascio)").child(format!("{:.0}% · salvato {:.0}%", self.level * 100., self.saved * 100.))).child(
            ControlledSlider::new("el-slider", self.level).label("Livello").on_release({
                let this = cx.entity();
                move |v, _, cx| this.update(cx, |t, cx| {
                    t.saved = v;
                    cx.notify();
                })
            }).on_change(move |v, _, cx| this.update(cx, |t, cx| {
                t.level = v;
                cx.notify();
            })),
        );
        let this = cx.entity();
        let diff = DiffView::new(
            "el-diff",
            [
                DiffHunk::new("d1", 12, ["La derivata è il limite del rapporto."], ["La derivata è il limite del rapporto incrementale.", "Si indica con f'(x)."]).context(["## Derivata"]),
                DiffHunk::new("d2", 30, ["Esempio: x^2 → 2x"], ["Esempio: f(x) = x^2, f'(x) = 2x"]),
            ],
        )
        .chosen(self.diff.clone())
        .on_toggle(move |id, _, cx| {
            this.update(cx, |t, cx| {
                match t.diff.iter().position(|d| d == id) {
                    Some(i) => drop(t.diff.remove(i)),
                    None => t.diff.push(id.clone()),
                }
                cx.notify();
            })
        });
        let callouts = div().flex().flex_col().gap_2().children([
            Callout::info("Le formule sono calcolate dal motore, non dal modello.").into_any_element(),
            Callout::success("Giusto: la secante ha pendenza 2.").title("Verificato").into_any_element(),
            Callout::warning("Il risultato non è ancora stato verificato numericamente.").title("Attenzione").action(Button::new("el-co-b", "Verifica")).into_any_element(),
            Callout::error("Non riesco a leggere la fonte.").title("Errore").child(Pill::new("OCR").tone(Tone::Err)).into_any_element(),
        ]);
        let this = cx.entity();
        let figure = FigureCard::new("y = livello · x")
            .note("sposta il cursore")
            .action(IconButton::new("el-fig-open", IconName::Maximize2, "Apri"))
            .body_height(px(90.))
            .control(FigureControl::new("Livello", format!("{:.2}", self.level), ControlledSlider::new("el-fig-slider", self.level).label("Livello").on_change(move |v, _, cx| this.update(cx, |t, cx| {
                t.level = v;
                cx.notify();
            }))))
            .footer(Pill::new("Calcolato dal motore").tone(Tone::Ok).icon(IconName::BadgeCheck))
            .child(div().flex_1().flex().items_center().justify_center().text_color(Kosmos::get(cx).palette().fg3).child("corpo: un Plot o un canvas"));
        let chat = div().flex().flex_col().gap_3().child(ChatMessage::user("el-m1").child("Perché serve la continuità su [a, b]?")).child(
            ChatMessage::assistant("el-m2")
                .child("Perché la secante usa i valori negli estremi.")
                .child(Pill::new("Bramanti, p. 212").tone(Tone::Highlight).icon(IconName::BookOpen).id("el-fonte"))
                .action(IconButton::new("el-m2-copy", IconName::Copy, "Copia"))
                .action(IconButton::new("el-m2-up", IconName::ThumbsUp, "Utile")),
        ).child(ChatMessage::assistant("el-m3").typing(true));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(SectionHeader::new("Elementi").eyebrow("Kosmos K-lacune"))
            .child(group("Attesa: Spinner, Button.loading, Skeleton", div().flex().flex_col().gap_3()
                .child(div().flex().flex_wrap().items_center().gap_3()
                    .child(Spinner::new("el-spin"))
                    .child(Button::new("el-ld-1", "Salva").primary().loading(true))
                    .child(Button::new("el-ld-2", "Invia").icon(IconName::Check).loading(true))
                    .child(Button::new("el-ld-3", "Annulla").ghost().loading(true))
                    .child(Button::new("el-ld-4", "Elimina").danger().loading(true))
                    .child(Button::new("el-ld-5", "Salva").size(ButtonSize::Sm).loading(true)))
                .child(div().w(px(360.)).flex().flex_col().gap_2().child(Skeleton::new("el-sk-1").h(px(12.))).child(Skeleton::new("el-sk-2").w(px(220.)).h(px(12.))))))
            .child(group("Card, Pill e Button con id, clic e margini", margini))
            .child(group("IconTile", tile))
            .child(group("ListRow (selezione e hover)", rows))
            .child(group("Group + ListRow (value, chevron, danger, disabled, read_only)", div().w(px(360.)).child(group_rows)))
            .child(group("SkeletonRows", div().w(px(360.)).child(SkeletonRows::new(3))))
            .child(group("MetricTile con barra", div().flex().gap_3().child(MetricTile::new("CPU", Some(42.), "%").bar(Some(42))).child(MetricTile::new("Memoria", Some(91.), "%").bar(Some(91))).child(MetricTile::new("Disco", None, "%").bar(None))))
            .child(group("Button.wrap e disabled_reason", div().w(px(300.)).flex().flex_col().gap_2()
                .child(Button::new("el-wrap-1", "Etichetta molto lunga che deve andare a capo dentro il bottone senza essere tagliata").wrap(true))
                .child(Button::new("el-wrap-2", "Opzione negata, passa il mouse").wrap(true).primary().disabled_reason("Serve un progetto aperto"))))
            .child(group("DialogCard in linea", kosmos::overlays::DialogCard::new("Eliminare la sessione?").icon(IconName::TriangleAlert, Tone::Warn).body("Le note collegate restano.").actions([Button::new("el-dc-1", "Annulla").ghost(), Button::new("el-dc-2", "Elimina").danger()])))
            .child(group("Checkbox e TextArea", checks))
            .child(group("Segmented che va a capo (.wrap)", div().w(px(360.)).child(seg)))
            .child(group("ChipGroup (selezione multipla, a capo)", div().w(px(360.)).child(
                ChipGroup::new("el-chips", ["Fisica 1", "Analisi 1", "Algebra", "Chimica", "Geometria", "Statistica", "Informatica"]).selected(self.chips.clone()).on_toggle({
                    let this = cx.entity();
                    move |k, _, cx| this.update(cx, |t, cx| {
                        match t.chips.iter().position(|c| c == k) {
                            Some(i) => {
                                t.chips.remove(i);
                            }
                            None => t.chips.push(k.clone()),
                        }
                        cx.notify();
                    })
                }),
            )))
            .child(group("Select (tendina con ricerca) e Field::clearable", div().flex().items_center().gap_3()
                .child(div().w(px(200.)).child(select(&self.scelta, "Tutti i tipi", true)))
                .child(div().w(px(200.)).child(select(&self.negato, "Negato", false)))
                .child(Field::new(&self.cerca).label("Cerca").icon(IconName::Search).clearable(true).width(px(240.)))))
            .child(group("EmptyState::hint (capacità assente)", div().h(px(200.)).flex().child(
                EmptyState::new("Non disponibile su questo host").icon(IconName::Lock).detail("Manca il permesso di leggere i file.").hint("Concedilo da Impostazioni › Permessi."),
            )))
            .child(group("TourCard (guida a passi)", div().flex().gap_4().flex_wrap()
                .child(TourCard::new("el-tour", "Guida all'inizio", "Cerca", "Scrivi nel campo per filtrare l'elenco.").step(self.passo, 3).highlight(IconName::Search, "Campo di ricerca").intro("Per chi usa l'app la prima volta.")
                    .on_back({ let this = cx.entity(); move |_, _, cx| this.update(cx, |t, cx| { t.passo = t.passo.saturating_sub(1).max(1); cx.notify(); }) })
                    .on_next({ let this = cx.entity(); move |_, _, cx| this.update(cx, |t, cx| { t.passo = (t.passo + 1).min(3); cx.notify(); }) }))
                .child(div().w(px(520.)).child(TourCard::new("el-tour2", "Guida", "Ultimo passo", "Sopra un velo.").step(3, 3).notice("Il passo successivo non esiste.").overlay(true)))))
            .child(group("QrCode (moduli scuri su bianco in ogni tema)", QrCode::new(qr_demo()).module(px(5.))))
            .child(group("Subhead, TextTone, MarkedText, RegionHighlight", div().max_w(px(420.)).flex().flex_col().gap_2()
                .child(Subhead::new("Sottotitolo di sezione che si tronca quando la riga non basta più"))
                .child(div().text_dim(cx).child("Testo secondario (text_dim, fg2)"))
                .child(div().text_faint(cx).child("Testo terziario (text_faint, fg3)"))
                .child(div().text_note(cx).child("Nota in corpo piccolo (text_note)"))
                .child(div().text_faint(cx).child(MarkedText::new("La derivata di una funzione composta si calcola con la regola della catena", &[(3, 12), (53, 59)])))
                .child(div().relative().w(px(200.)).h(px(70.)).rounded(Kosmos::get(cx).theme.shape.r_md).bg(Kosmos::get(cx).palette().surface).child(RegionHighlight::new(0.1, 0.2, 0.6, 0.7)))))
            .child(group("ControlledSlider (valore nella vista)", slider))
            .child(group("ChatMessage (utente, assistente, sta scrivendo)", chat))
            .child(group("Composer (Enter invia, Shift+Enter a capo)", div().max_w(px(640.)).child(
                Composer::new(&self.ask).above(Pill::new("Collega a Rolle").id("el-sugg")).leading(IconButton::new("el-att", IconName::Paperclip, "Allega")),
            )))
            .child(group("Callout", callouts))
            .child(group("DiffView (blocchi con scelta: stato del chiamante)", div().max_w(px(640.)).child(diff)))
            .child(group("FigureCard", div().max_w(px(560.)).child(figure)))
            .child(group("Page::fill", fill_demo))
    }
}

/// Disegno a scacchiera 21×21 con i tre riquadri di posizione: mostra il fondo bianco, non è un QR leggibile.
fn qr_demo() -> Vec<Vec<bool>> {
    (0..21).map(|y| (0..21).map(|x| {
        let finder = |ox: usize, oy: usize| x >= ox && x < ox + 7 && y >= oy && y < oy + 7 && (x == ox || x == ox + 6 || y == oy || y == oy + 6 || (x >= ox + 2 && x <= ox + 4 && y >= oy + 2 && y <= oy + 4));
        finder(0, 0) || finder(14, 0) || finder(0, 14) || ((x * 7 + y * 3) % 5 == 0 && x > 8 && y > 8)
    }).collect()).collect()
}
