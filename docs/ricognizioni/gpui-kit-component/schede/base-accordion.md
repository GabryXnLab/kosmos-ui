# Scheda: base/accordion (gpui-kit-component, crates/base/src/accordion.rs)

Licenza Apache-2.0, classe `copiabile`. Fonte analizzata a 370ff11; 550 righe, di cui ~360 di codice e ~185 di test.

## Cosa fa
Cinque parti senza stile, componibili dall'app: `Accordion` (radice, gruppo) :17-65, `AccordionItem` (lega intestazione e
pannello, propaga `open` e `disabled`) :69-134, `AccordionHeader` (titolo di sezione che contiene il trigger) :138-204,
`AccordionTrigger` (bottone) :278-361, `AccordionPanel` (corpo) :208-271. Il componente non ha titolo, icona, layout né
animazione: sono dell'app (doc :273-276). Lo stato aperto è sempre controllato: il trigger chiede il valore opposto
(:346, :354) e non muta nulla.

## Stati
`open` e `disabled` sull'item (:91-99) scendono a header e trigger (:128-130, :165-173) e al pannello (:130).
Trigger disabilitato: il clic non è collegato (:351-356). Pannello chiuso: `Empty` (:257-259) salvo `keep_mounted` (:232).
Non c'è stato hover, premuto o focus: li dà l'app via `Styled`/`InteractiveElement`.

## API pubblica
- `Accordion::new(id)`, più `Styled`, `ParentElement`, `InteractiveElement` (anche `track_focus`).
- `AccordionItem::new()`: `open`, `disabled`, `header`, `panel`, figli liberi.
- `AccordionHeader::new(trigger)`: `level` (default 3, :151), `id`, figli liberi accanto al trigger.
- `AccordionTrigger::new(id)`: `open`, `disabled`, `on_change(bool, &ClickEvent, window, cx)`.
- `AccordionPanel::new()`: `open`, `keep_mounted`, `id`.

## Focus, tastiera, accessibilità
- Radice `Role::Group` (:61). Header `Role::Heading` con `aria_level` (:198-199), solo se ha un `id` (:194-202). Trigger
  `Role::Button` con `aria_expanded(open)` (:349-350) e `a11y_disabled` (:359). Pannello `Role::Region` solo con `id` (:266).
- Nessun collegamento `aria-controls`/`labelledby` fra trigger e pannello, nessuna freccia su/giù fra trigger, nessun Home/End.
- Tasti Invio e Spazio: non gestiti qui; la fonte si affida al `on_click` del `div` (:354), da verificare se GPUI li
  converte in clic. Kosmos li gestisce già via `Control`.

## Prestazioni
Nessuna allocazione per fotogramma oltre agli `SmallVec` inline (:20, :76). Pannello chiuso e non `keep_mounted`: nessun
nodo (:257), quindi niente layout né fermate di Tab. Kosmos fa lo stesso (`collapse.rs:75`). Nessuna virtualizzazione.

## Test
Quattro test `gpui::test` (:363-549): il trigger scrive nel nodo accesskit ruolo `Button` ed `expanded` e non emette
senza clic (:373-418); un clic simulato chiede `[true]` da chiuso e niente da disabilitato (:455-464); header e pannello
proiettano `Heading` e `Region` (:466-507); `disabled` marca il nodo (:535-549). Metodo utile: disegnare l'elemento in un
`canvas` e leggere `write_a11y_info` su un nodo accesskit, senza finestra visibile.

## Metodologia
Pattern "parti senza stile + stato controllato" (stile Base UI/Radix): la radice non conosce le sezioni, ogni parte è un
`RenderOnce` con `Styled`, e le proprietà di stato scendono dall'item (`open`/`disabled` privati su header e trigger,
:165-173). Accessibilità testata sul nodo, non sul pixel. Il ruolo `Heading`/`Region` dipende dalla presenza di un `id`.

## Come starebbe in Kosmos
Kosmos ha `Accordion`/`AccordionItem` (`crates/kosmos/src/components/collapse.rs:86-190`): voce a dati fissi (chiave, titolo,
`open`, contenuto), `on_toggle(chiave, aperta)`, freccia ruotata, altezza animata con `reveal_level` (`Motion::base`,
interrompibile, movimento ridotto), focus e anello da `interact::Control`, hover da `Palette`. La fonte ha **in più**:
1. `disabled` per voce (Kosmos non lo espone sull'item; verificare se `Control` lo supporta).
2. Livello di intestazione (`level`) con ruolo `Heading`: Kosmos dà `Role::Button` e basta, senza struttura a titoli
   navigabile dai lettori di schermo.
3. Ruolo `Region` sul pannello e `Group` sulla radice (Kosmos non li ha nel dump di `inspect`).
4. Parti componibili: titolo non solo testo (icona, badge, azioni accanto al trigger), `keep_mounted` per tenere stato
   interno del pannello chiuso.
La fonte ha **in meno**: animazione, tastiera, anello di focus, stile. Quindi niente da copiare di codice: nessuna riga
sostituisce `collapse.rs`. Proposta minima: `AccordionItem::disabled`, `AccordionItem::level` (titolo), `Role::Region` al
corpo e `Role::Group` alla radice in `kosmos::inspect`, `keep_mounted` come opzione del corpo; se serve la composizione,
`AccordionItem::header(impl IntoElement)` al posto del solo `title: SharedString`. Token: spazi `Space`, raggi `Shape`,
colori `Palette`, durata `Motion::base` come oggi; testi per l'utente solo da `Labels` (nessuno qui). Test: sul dump di
`inspect` (ruolo, stato espanso, disabilitato), come i quattro della fonte.

## Licenza e strada
Copiabile ma non conviene copiare: il valore sta nelle proprietà (disabled, level, ruoli, keep_mounted), poche righe da
riscrivere nello stile di Kosmos. Se si porta qualcosa di letterale (p.es. i test accesskit :373-418, che dipendono da
`A11yDisabledExt`/`TestSupportExt` della fonte), servono: copyright "2024 - 2026 Longbridge" e testo Apache-2.0
(`LICENSE-APACHE` della fonte), riga in `THIRD-PARTY.md`, nota delle modifiche nel file; la fonte non ha `NOTICE`.
Strada: già coperto per l'80%; estensione piccola con attribuzione solo se si copia.
