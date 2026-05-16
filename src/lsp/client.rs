use std::collections::HashMap;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use futures::channel::oneshot;
use serde_json::{Value, json};

pub const DOC_URI: &str = "file:///puffin/console.sql";

pub enum LspNotification {
    Diagnostics(Vec<lsp_types::Diagnostic>),
}

pub struct LspClient {
    stdin: Arc<Mutex<BufWriter<ChildStdin>>>,
    next_id: Arc<AtomicU64>,
    pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Value>>>>,
    _notification_tx: UnboundedSender<LspNotification>,
    _process: Arc<Mutex<Child>>,
}

impl LspClient {
    pub fn start(
        db_url: &str,
    ) -> Result<(Self, UnboundedReceiver<LspNotification>), String> {
        let binary = find_lsp_binary()?;

        let mut process = Command::new(&binary)
            .arg("lsp-proxy")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn '{}': {}", binary, e))?;

        let stdin = process.stdin.take().ok_or("No stdin")?;
        let stdout = process.stdout.take().ok_or("No stdout")?;

        let stdin = Arc::new(Mutex::new(BufWriter::new(stdin)));
        let next_id = Arc::new(AtomicU64::new(1));
        let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Value>>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let (notification_tx, notification_rx) = futures::channel::mpsc::unbounded();

        // Spawn reader thread
        {
            let pending_clone = Arc::clone(&pending);
            let stdin_clone = Arc::clone(&stdin);
            let notification_tx_clone = notification_tx.clone();

            std::thread::spawn(move || {
                let mut reader = BufReader::new(stdout);
                loop {
                    let content_length = match read_content_length(&mut reader) {
                        Ok(n) => n,
                        Err(_) => break,
                    };

                    let mut body = vec![0u8; content_length];
                    if reader.read_exact(&mut body).is_err() {
                        break;
                    }

                    let msg: Value = match serde_json::from_slice(&body) {
                        Ok(v) => v,
                        Err(_) => continue,
                    };

                    let id = msg.get("id").and_then(|v| v.as_u64());
                    let method = msg
                        .get("method")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_owned());

                    if let Some(id) = id {
                        // Detect initialize response by presence of "capabilities" in result
                        if msg
                            .get("result")
                            .and_then(|r| r.get("capabilities"))
                            .is_some()
                        {
                            let notif = json!({
                                "jsonrpc": "2.0",
                                "method": "initialized",
                                "params": {}
                            });
                            write_raw_message(&stdin_clone, &notif).ok();
                        }

                        if let Some(tx) = pending_clone.lock().unwrap().remove(&id) {
                            tx.send(msg).ok();
                        }
                    } else if let Some(method) = method {
                        if method == "textDocument/publishDiagnostics" {
                            if let Some(diags) = parse_diagnostics_notification(&msg) {
                                notification_tx_clone
                                    .unbounded_send(LspNotification::Diagnostics(diags))
                                    .ok();
                            }
                        }
                    }
                }
            });
        }

        let client = Self {
            stdin: Arc::clone(&stdin),
            next_id,
            pending,
            _notification_tx: notification_tx,
            _process: Arc::new(Mutex::new(process)),
        };

        client.send_initialize(db_url)?;

        Ok((client, notification_rx))
    }

    fn send_initialize(&self, db_url: &str) -> Result<(), String> {
        // Use a throwaway id — the reader handles the response by detecting "capabilities"
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let msg = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "initialize",
            "params": {
                "processId": std::process::id(),
                "capabilities": {
                    "textDocument": {
                        "completion": {
                            "completionItem": { "snippetSupport": false }
                        },
                        "hover": {
                            "contentFormat": ["plaintext", "markdown"]
                        },
                        "publishDiagnostics": {}
                    }
                },
                "initializationOptions": {
                    "databaseUrl": db_url
                }
            }
        });
        write_raw_message(&self.stdin, &msg)
    }

    pub fn did_open(&self, text: &str) {
        let msg = json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": DOC_URI,
                    "languageId": "sql",
                    "version": 1,
                    "text": text
                }
            }
        });
        write_raw_message(&self.stdin, &msg).ok();
    }

    pub fn did_change(&self, version: u64, text: &str) {
        let msg = json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didChange",
            "params": {
                "textDocument": {
                    "uri": DOC_URI,
                    "version": version
                },
                "contentChanges": [{"text": text}]
            }
        });
        write_raw_message(&self.stdin, &msg).ok();
    }

    pub async fn formatting(&self) -> Vec<lsp_types::TextEdit> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let (tx, rx) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, tx);

        let msg = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "textDocument/formatting",
            "params": {
                "textDocument": {"uri": DOC_URI},
                "options": {
                    "tabSize": 4,
                    "insertSpaces": true
                }
            }
        });

        if write_raw_message(&self.stdin, &msg).is_err() {
            self.pending.lock().unwrap().remove(&id);
            return vec![];
        }

        match rx.await {
            Ok(response) => parse_text_edits(&response),
            Err(_) => vec![],
        }
    }

    pub async fn hover(&self, line: u32, character: u32) -> Option<lsp_types::Hover> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let (tx, rx) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, tx);

        let msg = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "textDocument/hover",
            "params": {
                "textDocument": {"uri": DOC_URI},
                "position": {"line": line, "character": character}
            }
        });

        if write_raw_message(&self.stdin, &msg).is_err() {
            self.pending.lock().unwrap().remove(&id);
            return None;
        }

        match rx.await {
            Ok(response) => parse_hover_response(&response),
            Err(_) => None,
        }
    }

    pub fn shutdown(&self) {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let msg = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "shutdown",
            "params": null
        });
        write_raw_message(&self.stdin, &msg).ok();

        let exit = json!({ "jsonrpc": "2.0", "method": "exit", "params": null });
        write_raw_message(&self.stdin, &exit).ok();
    }
}

// ── helpers ──────────────────────────────────────────────────────────────────

fn write_raw_message(
    stdin: &Arc<Mutex<BufWriter<ChildStdin>>>,
    msg: &Value,
) -> Result<(), String> {
    let body = serde_json::to_string(msg).map_err(|e| e.to_string())?;
    let header = format!("Content-Length: {}\r\n\r\n", body.len());
    let mut guard = stdin.lock().map_err(|_| "stdin mutex poisoned".to_string())?;
    guard.write_all(header.as_bytes()).map_err(|e| e.to_string())?;
    guard.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
    guard.flush().map_err(|e| e.to_string())?;
    Ok(())
}

fn read_content_length(reader: &mut impl BufRead) -> Result<usize, String> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some(n) = trimmed.strip_prefix("Content-Length: ") {
            content_length = n.trim().parse().ok();
        }
    }
    content_length.ok_or_else(|| "no Content-Length header".to_string())
}

fn parse_diagnostics_notification(msg: &Value) -> Option<Vec<lsp_types::Diagnostic>> {
    let params = msg.get("params")?;
    let diags = params.get("diagnostics")?.as_array()?;
    serde_json::from_value(Value::Array(diags.clone())).ok()
}

fn parse_text_edits(response: &Value) -> Vec<lsp_types::TextEdit> {
    let result = match response.get("result") {
        Some(r) if !r.is_null() => r,
        _ => return vec![],
    };
    serde_json::from_value(result.clone()).unwrap_or_default()
}

fn parse_hover_response(response: &Value) -> Option<lsp_types::Hover> {
    let result = response.get("result")?;
    if result.is_null() {
        return None;
    }
    serde_json::from_value(result.clone()).ok()
}

pub fn find_lsp_binary() -> Result<String, String> {
    let path_var = std::env::var("PATH").unwrap_or_default();
    for dir in path_var.split(':') {
        for name in &["postgrestools", "postgres-language-server", "postgres_lsp"] {
            let full = std::path::Path::new(dir).join(name);
            if full.exists() {
                return Ok(name.to_string());
            }
        }
    }
    Err(
        "PostgreSQL LSP binary not found. \
         Add postgres-language-server to your flake.nix buildInputs \
         (https://github.com/supabase/postgres-language-server)."
            .to_string(),
    )
}

/// Apply a list of LSP text edits to a source string.
/// Edits are applied in reverse document order to preserve byte offsets.
pub fn apply_text_edits(text: &str, edits: &[lsp_types::TextEdit]) -> String {
    if edits.is_empty() {
        return text.to_string();
    }

    let mut sorted: Vec<&lsp_types::TextEdit> = edits.iter().collect();
    // Sort bottom-to-top so earlier edits don't invalidate later offsets
    sorted.sort_by(|a, b| {
        let line_cmp = b.range.start.line.cmp(&a.range.start.line);
        if line_cmp != std::cmp::Ordering::Equal {
            return line_cmp;
        }
        b.range.start.character.cmp(&a.range.start.character)
    });

    let mut result = text.to_string();
    for edit in sorted {
        let start = lsp_pos_to_byte_offset(&result, edit.range.start);
        let end = lsp_pos_to_byte_offset(&result, edit.range.end);
        if start <= end && end <= result.len() {
            result.replace_range(start..end, &edit.new_text);
        }
    }
    result
}

/// Convert an LSP Position (line/character in UTF-16 code units) to a byte offset.
/// For ASCII SQL this is equivalent to char offset.
fn lsp_pos_to_byte_offset(text: &str, pos: lsp_types::Position) -> usize {
    let mut cur_line = 0u32;
    let mut cur_char = 0u32;

    for (byte_offset, ch) in text.char_indices() {
        if cur_line == pos.line && cur_char == pos.character {
            return byte_offset;
        }
        if ch == '\n' {
            cur_line += 1;
            cur_char = 0;
        } else {
            cur_char += 1;
        }
    }

    text.len()
}
