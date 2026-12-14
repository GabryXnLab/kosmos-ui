use kosmos::prelude::*;
fn v() -> impl IntoElement {
    Stack::new().child(Row::new().child(Text::new("ok")))
}
