fn riga(riga: Riga) {
    Button::new("a", "A").primary().on_click(apri);
    riga.probe(|| Probe::new(Role::ListItem)).on_click(apri);
    // tocco: area di trascinamento, il nodo lo dichiara il genitore
    riga.on_mouse_down(MouseButton::Left, premi);
}
