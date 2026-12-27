use anyhow::{Result, anyhow};
use lsp_types::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Child;
use tokio::sync::{Mutex, RwLock};
use url::Url;

// LSP Protocol types
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct LspRequest {
    jsonrpc: String,
    id: i64,
    method: String,
    params: Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct LspNotification {
    jsonrpc: String,
    method: String,
    params: Value,
}

// Analysis state for tracking workspace information
#[derive(Debug, Clone)]
pub struct AnalysisState {
    pub last_update: Option<Instant>,
    pub file_versions: HashMap<PathBuf, u64>,
    pub diagnostics: HashMap<PathBuf, DiagEntry>,
    /// Counts every stored publication, so a waiter can tell a new one apart.
    pub diag_seq: u64,
    pub workspace_root: Option<PathBuf>,
    /// rust-analyzer finished loading/indexing (experimental/serverStatus).
    pub quiescent: bool,
    /// Progress tokens of the `cargo check` runs now in flight.
    pub flycheck_running: HashSet<String>,
    /// At least one `cargo check` run has finished.
    pub flycheck_done: bool,
}

/// One `publishDiagnostics` as stored: the document version rust-analyzer says
/// it analysed (absent if it did not say) and when we stored it.
#[derive(Debug, Clone)]
pub struct DiagEntry {
    pub version: Option<u64>,
    pub seq: u64,
    pub items: Vec<Diagnostic>,
}

// LSP Client for communicating with rust-analyzer
pub struct LspClient {
    pub(crate) stdin: Arc<Mutex<tokio::process::ChildStdin>>,
    pub(crate) request_id: Arc<Mutex<i64>>,
    pub(crate) pending_requests: PendingRequests,
    /// Held while a document's version is allocated and its notification is
    /// sent, and across a close/reopen, so versions reach rust-analyzer in the
    /// order they were allocated.
    pub(crate) doc_sync: Mutex<()>,
    pub(crate) _child: Child,
}

pub(crate) type PendingRequests =
    Arc<RwLock<HashMap<i64, tokio::sync::oneshot::Sender<std::result::Result<Value, String>>>>>;

pub(crate) fn path_to_uri(path: &Path) -> Result<Url> {
    let abs = std::path::absolute(path)?;
    Url::from_file_path(&abs).map_err(|_| anyhow!("Cannot convert {} to a file URI", abs.display()))
}

/// Key for the diagnostics map. rust-analyzer may report `c:/x` for a file we
/// opened as `C:/x`, so compare Windows paths case-insensitively.
pub(crate) fn diag_key(path: &Path) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(path.to_string_lossy().to_lowercase())
    } else {
        path.to_path_buf()
    }
}

/// Read LSP messages from rust-analyzer's stdout until it closes.
/// Responses resolve pending requests, `publishDiagnostics` is stored in the
/// analysis state, and server-to-client requests get a null reply.
pub(crate) async fn lsp_reader(
    stdout: tokio::process::ChildStdout,
    stdin: Arc<Mutex<tokio::process::ChildStdin>>,
    pending: PendingRequests,
    state: Arc<RwLock<AnalysisState>>,
) {
    let mut reader = BufReader::new(stdout);
    while let Some(msg) = read_message(&mut reader).await {
        handle_message(&msg, &stdin, &pending, &state).await;
    }
}

/// Read one framed LSP message. `None` means the stream closed; a malformed
/// message yields `Value::Null`, which `handle_message` ignores.
async fn read_message(reader: &mut BufReader<tokio::process::ChildStdout>) -> Option<Value> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut header = String::new();
        match reader.read_line(&mut header).await {
            Ok(0) | Err(_) => return None,
            Ok(_) => {}
        }
        let header = header.trim();
        if header.is_empty() {
            break;
        }
        if let Some(v) = header.strip_prefix("Content-Length:") {
            content_length = v.trim().parse().ok();
        }
    }
    let Some(len) = content_length else {
        return Some(Value::Null);
    };
    let mut body = vec![0u8; len];
    tokio::io::AsyncReadExt::read_exact(reader, &mut body)
        .await
        .ok()?;
    Some(serde_json::from_slice(&body).unwrap_or(Value::Null))
}

async fn handle_message(
    msg: &Value,
    stdin: &Arc<Mutex<tokio::process::ChildStdin>>,
    pending: &PendingRequests,
    state: &Arc<RwLock<AnalysisState>>,
) {
    match (msg.get("id"), msg.get("method").and_then(Value::as_str)) {
        // Server-to-client request (progress create, configuration, ...).
        (Some(id), Some(_)) => reply_null(stdin, id).await,
        (Some(id), None) => resolve_pending(pending, id, msg).await,
        (None, Some("textDocument/publishDiagnostics")) => store_diagnostics(state, msg).await,
        (None, Some("experimental/serverStatus")) => {
            let quiescent = msg["params"]["quiescent"].as_bool().unwrap_or(false);
            state.write().await.quiescent = quiescent;
        }
        (None, Some("$/progress")) => store_progress(state, msg).await,
        _ => {}
    }
}

async fn reply_null(stdin: &Arc<Mutex<tokio::process::ChildStdin>>, id: &Value) {
    let reply = json!({"jsonrpc": "2.0", "id": id, "result": null}).to_string();
    let framed = format!("Content-Length: {}\r\n\r\n{}", reply.len(), reply);
    let mut stdin = stdin.lock().await;
    let _ = stdin.write_all(framed.as_bytes()).await;
    let _ = stdin.flush().await;
}

async fn resolve_pending(pending: &PendingRequests, id: &Value, msg: &Value) {
    let tx = match id.as_i64() {
        Some(id) => pending.write().await.remove(&id),
        None => None,
    };
    if let Some(tx) = tx {
        let outcome = match msg.get("error") {
            Some(err) => Err(err.to_string()),
            None => Ok(msg.get("result").cloned().unwrap_or(Value::Null)),
        };
        let _ = tx.send(outcome);
    }
}

/// Track `cargo check` (rust-analyzer's "flycheck") through its progress reports.
async fn store_progress(state: &Arc<RwLock<AnalysisState>>, msg: &Value) {
    let params = &msg["params"];
    let Some(token) = params["token"].as_str().filter(|t| t.contains("flycheck")) else {
        return;
    };
    match params["value"]["kind"].as_str() {
        Some("begin") => {
            state
                .write()
                .await
                .flycheck_running
                .insert(token.to_string());
        }
        Some("end") => {
            let mut state = state.write().await;
            state.flycheck_running.remove(token);
            state.flycheck_done = true;
        }
        _ => {}
    }
}

async fn store_diagnostics(state: &Arc<RwLock<AnalysisState>>, msg: &Value) {
    let params = msg
        .get("params")
        .and_then(|p| serde_json::from_value::<PublishDiagnosticsParams>(p.clone()).ok());
    let path = params
        .as_ref()
        .and_then(|p| Url::parse(p.uri.as_str()).ok())
        .and_then(|u| u.to_file_path().ok());
    if let Some(path) = path {
        let version = params
            .as_ref()
            .and_then(|p| p.version)
            .and_then(|v| u64::try_from(v).ok());
        let items = params.map(|p| p.diagnostics).unwrap_or_default();
        let mut state = state.write().await;
        state.diag_seq += 1;
        let seq = state.diag_seq;
        state.diagnostics.insert(
            diag_key(&path),
            DiagEntry {
                version,
                seq,
                items,
            },
        );
    }
}

impl LspClient {
    pub(crate) async fn send_request(&self, method: &str, params: Value) -> Result<Value> {
        let id = {
            let mut req_id = self.request_id.lock().await;
            let id = *req_id;
            *req_id += 1;
            id
        };

        let request = LspRequest {
            jsonrpc: "2.0".to_string(),
            id,
            method: method.to_string(),
            params,
        };

        let request_json = serde_json::to_string(&request)?;
        let message = format!(
            "Content-Length: {}\r\n\r\n{}",
            request_json.len(),
            request_json
        );

        // Create a channel for the response
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.pending_requests.write().await.insert(id, tx);

        {
            let mut stdin = self.stdin.lock().await;
            stdin.write_all(message.as_bytes()).await?;
            stdin.flush().await?;
        }

        // Wait for response with timeout
        match tokio::time::timeout(Duration::from_secs(30), rx).await {
            Ok(Ok(Ok(value))) => Ok(value),
            Ok(Ok(Err(e))) => Err(anyhow!("rust-analyzer error: {e}")),
            Ok(Err(_)) => Err(anyhow!("rust-analyzer exited before answering {method}")),
            Err(_) => {
                self.pending_requests.write().await.remove(&id);
                Err(anyhow!(
                    "Timed out waiting for rust-analyzer to answer {method}"
                ))
            }
        }
    }

    pub(crate) async fn send_notification(&self, method: &str, params: Value) -> Result<()> {
        let notification = LspNotification {
            jsonrpc: "2.0".to_string(),
            method: method.to_string(),
            params,
        };

        let notification_json = serde_json::to_string(&notification)?;
        let message = format!(
            "Content-Length: {}\r\n\r\n{}",
            notification_json.len(),
            notification_json
        );

        let mut stdin = self.stdin.lock().await;
        stdin.write_all(message.as_bytes()).await?;
        stdin.flush().await?;

        Ok(())
    }
}
