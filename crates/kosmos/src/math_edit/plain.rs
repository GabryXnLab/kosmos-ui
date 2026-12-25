//! Sintassi minima: la formula è testo, senza sagome né parole automatiche. È quella di un `ParamSpec::math` quando
//! l'ispettore non ha ricevuto una sintassi con `math_syntax`.

use super::edit::{AutoCommand, MathSyntax};
use super::model::{Node, Row, ShapeKind};

pub struct PlainSyntax;

impl MathSyntax for PlainSyntax {
    fn to_text(&self, row: &Row) -> String {
        row.0.iter().filter_map(|n| if let Node::Char(c) = n { Some(*c) } else { None }).collect()
    }

    fn from_text(&self, text: &str) -> Row {
        // Un testo incollato può avere a capo: il disegno della formula è una riga sola.
        Row(text.chars().filter(|c| !c.is_control()).map(Node::Char).collect())
    }

    fn auto_commands(&self) -> &[AutoCommand] {
        &[]
    }

    fn allows(&self, _: &ShapeKind) -> bool {
        false
    }
}
