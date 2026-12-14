use kosmos::prelude::*;
fn v() {
    let a = rgb(0x112233);
    let b = hsla(0., 0., 0., 1.);
    let c = white();
    // rgb(1) in un commento non conta
    let d = is_rgb(1);
}
