use std::sync::Arc;

use gpui::{App, Task, Window};
use gpui_component::input::{HoverProvider, RopeExt as _};
use ropey::Rope;

use super::client::LspClient;

// ── Hover ─────────────────────────────────────────────────────────────────────

pub struct PostgresLspHoverProvider {
    pub client: Arc<LspClient>,
}

impl HoverProvider for PostgresLspHoverProvider {
    fn hover(
        &self,
        rope: &Rope,
        offset: usize,
        _window: &mut Window,
        cx: &mut App,
    ) -> Task<anyhow::Result<Option<lsp_types::Hover>>> {
        let pos = rope.offset_to_position(offset);
        let client = Arc::clone(&self.client);
        cx.background_executor().spawn(async move {
            Ok(client.hover(pos.line, pos.character).await)
        })
    }
}
