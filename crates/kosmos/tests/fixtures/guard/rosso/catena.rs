use kosmos::prelude::*;
fn v() {
    // div() in un commento non conta
    div()
        .flex()
        .child(h_flex().child(v_flex()));
    let adiv = mydiv();
    div().id("a(b")
}
#[cfg(test)]
mod tests {
    fn t() { div().flex(); }
}
