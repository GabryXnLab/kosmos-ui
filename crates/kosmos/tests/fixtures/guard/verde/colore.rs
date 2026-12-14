use kosmos::prelude::*;
fn v(cx: &App) {
    let p = Kosmos::get(cx).palette;
    let a = p.fg2;
    // rgb(1) in un commento non conta
    let d = is_rgb(1);
}
