use gpui_kit::prelude::*;
use gpui_kit::*;

/// `Assets` (set di base) o `AllAssets` (catalogo Lucide completo): l'app ne registra uno con `with_assets`.
pub use gpui_kit::assets::{AllAssets, Assets, IconName};

use crate::Kosmos;

/// Da dove viene un'icona: un `IconName` di gpui-kit-assets o un file svg dell'app (percorso nel suo `AssetSource`).
/// Ogni componente con un'icona prende `impl Into<IconSource>`: si passa un `IconName` come prima, oppure
/// `IconSource::lucide("search")` (= `icons/search.svg`) o un `&'static str`/`SharedString` col percorso intero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IconSource {
    Name(IconName),
    Path(SharedString),
}

impl IconSource {
    /// Icona Lucide copiata in `assets/icons/<name>.svg` dell'app.
    pub fn lucide(name: &str) -> Self {
        IconSource::Path(format!("icons/{name}.svg").into())
    }

    pub fn path(&self) -> SharedString {
        match self {
            IconSource::Name(n) => n.path(),
            IconSource::Path(p) => p.clone(),
        }
    }
}

impl From<IconName> for IconSource {
    fn from(n: IconName) -> Self {
        IconSource::Name(n)
    }
}

impl From<&'static str> for IconSource {
    fn from(p: &'static str) -> Self {
        IconSource::Path(p.into())
    }
}

impl From<SharedString> for IconSource {
    fn from(p: SharedString) -> Self {
        IconSource::Path(p)
    }
}

/// Icona Lucide; senza misura e colore usa `shape.icon` e `fg2`.
#[derive(IntoElement)]
pub struct Icon {
    name: IconSource,
    size: Option<Pixels>,
    color: Option<Hsla>,
}

pub fn icon(name: impl Into<IconSource>) -> Icon {
    Icon { name: name.into(), size: None, color: None }
}

impl Icon {
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = Some(size);
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = Kosmos::get(cx);
        svg()
            .path(self.name.path())
            .flex_none()
            .size(self.size.unwrap_or(k.theme.shape.icon))
            .text_color(self.color.unwrap_or(k.palette().fg2))
    }
}

#[cfg(test)]
mod tests {
    use super::{IconName, IconSource};

    #[test]
    fn sources_resolve_to_asset_paths() {
        assert_eq!(IconSource::from(IconName::Search).path(), IconName::Search.path());
        assert_eq!(IconSource::lucide("search").path().as_ref(), "icons/search.svg");
        assert_eq!(IconSource::from("icons/mio.svg").path().as_ref(), "icons/mio.svg");
    }
}
