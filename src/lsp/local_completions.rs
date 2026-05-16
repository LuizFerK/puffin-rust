use std::sync::{Arc, RwLock};

use gpui::{Task, Window};
use gpui_component::input::{CompletionProvider, InputState, RopeExt as _};
use lsp_types::{
    CompletionContext, CompletionItem, CompletionItemKind, CompletionResponse, CompletionTextEdit,
    Position, TextEdit,
};
use postgres::NoTls;
use ropey::Rope;

use crate::models::Connection;

// ── Schema cache ──────────────────────────────────────────────────────────────

#[derive(Default, Clone)]
pub struct SchemaCache {
    pub tables: Vec<TableEntry>,
}

#[derive(Clone)]
pub struct TableEntry {
    pub schema: String,
    pub name: String,
    pub columns: Vec<String>,
}

impl SchemaCache {
    pub fn fetch(conn: &Connection) -> Result<Self, String> {
        let mut client = postgres::Client::connect(&conn.conn_str(), NoTls)
            .map_err(|e| e.to_string())?;

        let rows = client
            .query(
                "SELECT t.table_schema, t.table_name, c.column_name
                 FROM information_schema.tables t
                 JOIN information_schema.columns c
                   ON c.table_schema = t.table_schema
                  AND c.table_name = t.table_name
                 WHERE t.table_type IN ('BASE TABLE', 'VIEW')
                   AND t.table_schema NOT IN ('pg_catalog', 'information_schema')
                 ORDER BY t.table_schema, t.table_name, c.ordinal_position
                 LIMIT 10000",
                &[],
            )
            .map_err(|e| e.to_string())?;

        let mut map: std::collections::BTreeMap<(String, String), Vec<String>> =
            Default::default();
        for row in &rows {
            let schema: String = row.get(0);
            let table: String = row.get(1);
            let col: String = row.get(2);
            map.entry((schema, table)).or_default().push(col);
        }

        let tables = map
            .into_iter()
            .map(|((schema, name), columns)| TableEntry { schema, name, columns })
            .collect();

        Ok(SchemaCache { tables })
    }
}

// ── Provider ──────────────────────────────────────────────────────────────────

pub struct LocalCompletionProvider {
    cache: Arc<RwLock<SchemaCache>>,
}

impl LocalCompletionProvider {
    pub fn new(cache: Arc<RwLock<SchemaCache>>) -> Self {
        Self { cache }
    }
}

impl CompletionProvider for LocalCompletionProvider {
    fn completions(
        &self,
        rope: &Rope,
        offset: usize,
        _trigger: CompletionContext,
        _window: &mut Window,
        _cx: &mut gpui::Context<InputState>,
    ) -> Task<anyhow::Result<CompletionResponse>> {
        let text = rope.to_string();
        let cursor_pos = rope.offset_to_position(offset);

        let prefix = prefix_before_cursor(rope, offset);
        let prefix_chars = prefix.chars().count() as u32;
        let word_start_pos = Position {
            line: cursor_pos.line,
            character: cursor_pos.character.saturating_sub(prefix_chars),
        };

        // All work is in-memory — compute synchronously so the popover positions
        // immediately without waiting for an async scheduling cycle.
        let items =
            build_items(&text, cursor_pos, word_start_pos, &prefix, &self.cache.read().unwrap());
        Task::ready(Ok(CompletionResponse::Array(items)))
    }

    fn is_completion_trigger(
        &self,
        _offset: usize,
        new_text: &str,
        _cx: &mut gpui::Context<InputState>,
    ) -> bool {
        !new_text.is_empty()
            && new_text.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.')
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Extract the word prefix before the cursor by walking backward through the
/// rope using its native char indexing. `offset` is a char-index cursor position
/// (i.e. it points *after* the last typed char, so char(offset-1) is the latest).
fn prefix_before_cursor(rope: &Rope, offset: usize) -> String {
    let end = offset;
    let mut start = end;
    while start > 0 {
        let ch = rope.char(start - 1);
        if ch.is_alphanumeric() || ch == '_' {
            start -= 1;
        } else {
            break;
        }
    }
    rope.slice(start..end).to_string().to_lowercase()
}

// ── Completion building ───────────────────────────────────────────────────────

fn text_before_cursor(text: &str, cursor_pos: lsp_types::Position) -> String {
    let mut result = String::new();
    for (line_idx, line) in text.lines().enumerate() {
        let lnum = line_idx as u32;
        if lnum < cursor_pos.line {
            result.push_str(line);
            result.push('\n');
        } else if lnum == cursor_pos.line {
            let chars: Vec<char> = line.chars().collect();
            let take = (cursor_pos.character as usize).min(chars.len());
            result.extend(chars[..take].iter());
            break;
        } else {
            break;
        }
    }
    result
}

fn build_items(
    text: &str,
    cursor_pos: lsp_types::Position,
    word_start_pos: lsp_types::Position,
    prefix: &str,
    cache: &SchemaCache,
) -> Vec<CompletionItem> {
    let before = text_before_cursor(text, cursor_pos);
    let edit_range = lsp_types::Range { start: word_start_pos, end: cursor_pos };

    // Detect context from text before cursor
    let ctx = detect_context(&before);

    let mut items: Vec<CompletionItem> = Vec::new();

    match ctx {
        Context::AfterTable => {
            // After FROM/JOIN/UPDATE/INTO: suggest table names
            add_table_items(&mut items, cache, &prefix, edit_range);
            // Also add keywords as fallback
            add_keyword_items(&mut items, &prefix, edit_range);
        }
        Context::Column { table_hint } => {
            // After `table.`: suggest columns of that table
            add_column_items(&mut items, cache, &table_hint, &prefix, edit_range);
        }
        Context::General => {
            add_keyword_items(&mut items, &prefix, edit_range);
            add_table_items(&mut items, cache, &prefix, edit_range);
        }
    }

    // Limit and sort: exact-prefix matches first, then alphabetical
    items.sort_by(|a, b| {
        let a_exact = a.label.to_lowercase().starts_with(&prefix);
        let b_exact = b.label.to_lowercase().starts_with(&prefix);
        match (a_exact, b_exact) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.label.cmp(&b.label),
        }
    });
    items.truncate(50);
    items
}

#[derive(Debug)]
enum Context {
    AfterTable,
    Column { table_hint: String },
    General,
}

fn detect_context(before: &str) -> Context {
    let trimmed = before.trim_end();

    // Check for `table.` pattern — user is after a dot
    if trimmed.ends_with('.') {
        let table_part = &trimmed[..trimmed.len() - 1];
        let table_name: String = table_part
            .chars()
            .rev()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '"')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        return Context::Column { table_hint: table_name };
    }

    // Extract the last significant word before the current token
    let before_prefix = trimmed
        .trim_end_matches(|c: char| c.is_alphanumeric() || c == '_')
        .trim_end();

    let last_keyword: String = before_prefix
        .chars()
        .rev()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>()
        .to_uppercase();

    if matches!(
        last_keyword.as_str(),
        "FROM" | "JOIN" | "INNER" | "LEFT" | "RIGHT" | "CROSS" | "OUTER"
            | "UPDATE" | "INTO" | "TABLE" | "EXISTS"
    ) {
        return Context::AfterTable;
    }

    Context::General
}

fn add_keyword_items(
    items: &mut Vec<CompletionItem>,
    prefix: &str,
    edit_range: lsp_types::Range,
) {
    for kw in SQL_KEYWORDS {
        if prefix.is_empty() || kw.to_lowercase().starts_with(prefix) {
            items.push(completion_item(
                kw.to_string(),
                CompletionItemKind::KEYWORD,
                edit_range,
            ));
        }
    }
}

fn add_table_items(
    items: &mut Vec<CompletionItem>,
    cache: &SchemaCache,
    prefix: &str,
    edit_range: lsp_types::Range,
) {
    for table in &cache.tables {
        // Unqualified name
        if prefix.is_empty() || table.name.to_lowercase().starts_with(prefix) {
            items.push(completion_item(
                table.name.clone(),
                CompletionItemKind::CLASS,
                edit_range,
            ));
        }
        // Qualified name (schema.table) — only when prefix contains a dot
        if prefix.contains('.') {
            let qualified = format!("{}.{}", table.schema, table.name);
            if qualified.to_lowercase().starts_with(prefix) {
                items.push(completion_item(
                    qualified,
                    CompletionItemKind::CLASS,
                    edit_range,
                ));
            }
        }
    }
}

fn add_column_items(
    items: &mut Vec<CompletionItem>,
    cache: &SchemaCache,
    table_hint: &str,
    prefix: &str,
    edit_range: lsp_types::Range,
) {
    let hint_lower = table_hint.to_lowercase();
    for table in &cache.tables {
        if table.name.to_lowercase() == hint_lower
            || format!("{}.{}", table.schema, table.name).to_lowercase() == hint_lower
        {
            for col in &table.columns {
                if prefix.is_empty() || col.to_lowercase().starts_with(prefix) {
                    items.push(completion_item(
                        col.clone(),
                        CompletionItemKind::FIELD,
                        edit_range,
                    ));
                }
            }
            break;
        }
    }
}

fn completion_item(
    label: String,
    kind: CompletionItemKind,
    edit_range: lsp_types::Range,
) -> CompletionItem {
    CompletionItem {
        label: label.clone(),
        kind: Some(kind),
        text_edit: Some(CompletionTextEdit::Edit(TextEdit {
            range: edit_range,
            new_text: label,
        })),
        ..Default::default()
    }
}

// ── SQL keywords ──────────────────────────────────────────────────────────────

const SQL_KEYWORDS: &[&str] = &[
    // DML
    "SELECT",
    "INSERT",
    "UPDATE",
    "DELETE",
    "MERGE",
    // Clauses
    "FROM",
    "WHERE",
    "JOIN",
    "LEFT JOIN",
    "RIGHT JOIN",
    "INNER JOIN",
    "FULL OUTER JOIN",
    "CROSS JOIN",
    "LATERAL",
    "ON",
    "GROUP BY",
    "ORDER BY",
    "HAVING",
    "LIMIT",
    "OFFSET",
    "FETCH NEXT",
    // Set ops
    "UNION",
    "UNION ALL",
    "INTERSECT",
    "EXCEPT",
    // Subquery / CTEs
    "WITH",
    "AS",
    "RECURSIVE",
    "EXISTS",
    // INSERT / UPSERT
    "INTO",
    "VALUES",
    "ON CONFLICT",
    "DO NOTHING",
    "DO UPDATE",
    "RETURNING",
    // UPDATE
    "SET",
    // DDL
    "CREATE TABLE",
    "CREATE INDEX",
    "CREATE VIEW",
    "ALTER TABLE",
    "DROP TABLE",
    "DROP INDEX",
    "TRUNCATE",
    // Predicates
    "AND",
    "OR",
    "NOT",
    "IN",
    "NOT IN",
    "LIKE",
    "ILIKE",
    "SIMILAR TO",
    "BETWEEN",
    "IS NULL",
    "IS NOT NULL",
    "IS DISTINCT FROM",
    "IS NOT DISTINCT FROM",
    "ANY",
    "ALL",
    "SOME",
    // CASE
    "CASE",
    "WHEN",
    "THEN",
    "ELSE",
    "END",
    // Modifiers
    "DISTINCT",
    "ALL",
    "FILTER",
    "OVER",
    "PARTITION BY",
    "WITHIN GROUP",
    "NULLS FIRST",
    "NULLS LAST",
    "ASC",
    "DESC",
    // Functions
    "COUNT",
    "SUM",
    "AVG",
    "MIN",
    "MAX",
    "COALESCE",
    "NULLIF",
    "GREATEST",
    "LEAST",
    "CAST",
    "ROW_NUMBER",
    "RANK",
    "DENSE_RANK",
    "LEAD",
    "LAG",
    "FIRST_VALUE",
    "LAST_VALUE",
    "GENERATE_SERIES",
    "NOW",
    "CURRENT_TIMESTAMP",
    "CURRENT_DATE",
    "EXTRACT",
    "DATE_TRUNC",
    "TO_CHAR",
    "TO_DATE",
    "TO_TIMESTAMP",
    "ARRAY_AGG",
    "STRING_AGG",
    "JSONB_AGG",
    "JSON_AGG",
    "JSONB_BUILD_OBJECT",
    "JSON_BUILD_OBJECT",
    // Transactions
    "BEGIN",
    "COMMIT",
    "ROLLBACK",
    "SAVEPOINT",
    // Misc
    "EXPLAIN",
    "EXPLAIN ANALYZE",
    "VACUUM",
    "ANALYZE",
    "LOCK TABLE",
];
