//! Pagina «Albero» della vetrina (V-31): `TreeView` con circa 1000 voci in tre sezioni, filtro, apertura per id,
//! rinomina in linea (F2), trascinamento, tastiera e menu contestuale. La logica è qui, nella pagina: il
//! componente emette solo `TreeEvent`.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

const SUBJECTS: [(&str, Tone); 3] = [("Fisica 1", Tone::Accent), ("Analisi 1", Tone::Info), ("Geometria", Tone::Ok)];

/// ~1000 voci: 3 materie × 6 cartelle × ~55 note, più una radice con le fonti.
fn sample() -> Vec<TreeItem> {
    let mut v = Vec::new();
    for (si, (name, tone)) in SUBJECTS.iter().enumerate() {
        v.push(TreeItem::new(format!("m{si}"), *name).icon(IconName::Folder).tone(*tone).droppable(true).expandable(true));
        for f in 0..6 {
            let fid = format!("m{si}-f{f}");
            v.push(TreeItem::new(fid.clone(), format!("Capitolo {}", f + 1)).parent(format!("m{si}")).icon(IconName::Folder).droppable(true).badge("55"));
            for n in 0..55 {
                let t = if n % 7 == 0 { IconName::Sigma } else { IconName::FileText };
                v.push(TreeItem::new(format!("{fid}-n{n}"), format!("Nota {} · {name}", n + 1)).parent(fid.clone()).icon(t).tone(*tone));
            }
        }
    }
    v.push(TreeItem::new("fonti", "Fonti").icon(IconName::BookOpen).droppable(true).expandable(true));
    v.push(TreeItem::new("fonti-1", "Dispense del corso").parent("fonti").icon(IconName::FileText).hint("Un nome molto lungo che il tooltip mostra intero quando l'etichetta viene troncata"));
    v
}

fn sections() -> Vec<TreeSection> {
    SUBJECTS.iter().enumerate().map(|(i, (n, t))| TreeSection::new(format!("s{i}"), *n, format!("m{i}")).tone(*t).count("330")).collect::<Vec<_>>()
}

pub struct AlberoPage {
    tree: Entity<TreeView>,
    search: Entity<InputState>,
    log: SharedString,
    items: Vec<TreeItem>,
    _subs: Vec<Subscription>,
}

impl AlberoPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let items = sample();
        let tree = cx.new(|_| TreeView::new("vetrina-albero").items(items.clone()).expanded(["m0".into(), "m0-f0".into()]).selected(["m0-f0-n3".into()]).sections(sections()));
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Filtra 1000 voci…"));
        let subs = vec![
            cx.subscribe(&tree, |this, tree, ev: &TreeEvent, cx| {
                this.log = format!("{ev:?}").into();
                match ev {
                    TreeEvent::Rename { id, name } => {
                        if let Some(it) = this.items.iter_mut().find(|i| &i.id == id) {
                            it.label = name.clone();
                        }
                        tree.update(cx, |t, cx| t.set_items(this.items.clone(), cx));
                    }
                    TreeEvent::Move { ids, into, before } => {
                        move_items(&mut this.items, ids, into.as_ref(), before.as_ref());
                        tree.update(cx, |t, cx| t.set_items(this.items.clone(), cx));
                    }
                    _ => {}
                }
                cx.notify();
            }),
            cx.subscribe_in(&search, window, |this, s, ev: &gpui_kit::component::input::InputEvent, _, cx| {
                if matches!(ev, gpui_kit::component::input::InputEvent::Change) {
                    let text = s.read(cx).value();
                    this.tree.update(cx, |t, cx| t.set_filter(&text, cx));
                }
            }),
        ];
        Self { tree, search, log: "Nessun evento ancora: clic, frecce, F2, trascinamento, tasto destro.".into(), items, _subs: subs }
    }
}

/// Sposta `ids` (con i discendenti, che li seguono per genitore) sotto `into`, o prima di `before`, o in coda alle radici.
fn move_items(items: &mut Vec<TreeItem>, ids: &[SharedString], into: Option<&SharedString>, before: Option<&SharedString>) {
    let parent = match (into, before) {
        (Some(p), _) => Some(p.clone()),
        (None, Some(b)) => items.iter().find(|i| &i.id == b).and_then(|i| i.parent.clone()),
        (None, None) => None,
    };
    let mut moved = Vec::new();
    for id in ids {
        if let Some(at) = items.iter().position(|i| &i.id == id) {
            let mut it = items.remove(at);
            it.parent = parent.clone();
            moved.push(it);
        }
    }
    let at = before.and_then(|b| items.iter().position(|i| &i.id == b)).unwrap_or(items.len());
    items.splice(at..at, moved);
}

impl Render for AlberoPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let note = |t: &str| div().text_note(cx).child(t.to_string());
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Card::new()
                    .fill()
                    .child(SectionHeader::new("TreeView: albero del Quaderno").action(Pill::new("1 000 voci")))
                    .child(div().mt_3().child(Field::new(&self.search).label("Cerca nell'albero").icon(IconName::Search)))
                    .child(div().mt_3().h(px(460.)).w(px(300.)).rounded(px(8.)).overflow_hidden().child(self.tree.clone()))
                    .child(div().mt_2().child(note("Frecce, Home/Fine, ←/→ chiudono e aprono, Invio apre, F2 rinomina, Canc chiede il menu, digitare cerca per nome."))),
            )
            .child(Card::new().fill().child(SectionHeader::new("Ultimo evento")).child(div().mt_2().child(note(&self.log))))
    }
}
