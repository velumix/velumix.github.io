//! Compile-time embedded portfolio artwork and brand assets layered behind `ely_core::Assets`.
use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

#[derive(Clone, Copy)]
pub struct PortfolioAssets;

const ASSETS: &[(&str, &[u8])] = &[
    ("assets/logo-128.webp", include_bytes!("../assets/logo-128.webp")),
    ("assets/velum.svg", include_bytes!("../assets/velum.svg")),
    ("assets/aquatica.webp", include_bytes!("../assets/aquatica.webp")),
    ("assets/samurai.webp", include_bytes!("../assets/samurai.webp")),
    ("assets/ranger.webp", include_bytes!("../assets/ranger.webp")),
    ("assets/paint.webp", include_bytes!("../assets/paint.webp")),
    ("assets/garden.webp", include_bytes!("../assets/garden.webp")),
    (
        "assets/projectvite-preview.jpg",
        include_bytes!("../assets/projectvite-preview.jpg"),
    ),
];

impl AssetSource for PortfolioAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(ASSETS
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(ASSETS
            .iter()
            .filter(|(p, _)| p.starts_with(path))
            .map(|(p, _)| (*p).into())
            .collect())
    }
}
