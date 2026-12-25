fn riga(riga: Riga, window: &mut Window) {
    riga.on_click(apri);
    lista(riga.on_mouse_down(MouseButton::Left, premi), Button::new("a", "A"));
    window.on_mouse_event(ascolta);
}
