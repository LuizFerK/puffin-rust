use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

/// Embeds all files under assets/ (logo.png, icons, etc.)
#[derive(rust_embed::RustEmbed)]
#[folder = "assets"]
struct PuffinRawAssets;

/// Combined asset source: our assets first, then gpui-component's built-in icons.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(file) = PuffinRawAssets::get(path) {
            return Ok(Some(file.data));
        }
        gpui_component_assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths: Vec<SharedString> = PuffinRawAssets::iter()
            .filter_map(|p| p.starts_with(path).then_some(p.into()))
            .collect();
        paths.extend(gpui_component_assets::Assets.list(path)?);
        Ok(paths)
    }
}
