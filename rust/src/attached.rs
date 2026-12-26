//! REST surface support for operator-attached read-only Parquet buckets.
//!
//! Attached buckets carry no native generations: their rows are served by the
//! bounded DuckDB worker (`parquet_bucket_query.py`) that the MCP tools already
//! use. This module gives the HTTP API the same read path so every surface
//! (Studio, REST clients, MCP) agrees on attached buckets.

use crate::query_api::QueryRequest;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub const ATTACHMENT_MARKER: &str = ".parquet_attachment.json";
const ATTACHMENT_FORMAT: &str = "LHR-ATTACHED-PARQUET/1";
const WORKER: &str = "/usr/local/lib/lhr/parquet_bucket_query.py";
const MAX_REQUEST_BYTES: usize = 256 * 1024;
const MAX_RESPONSE_BYTES: usize = 32 * 1024 * 1024;

static ATTACHED_QUERY_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Summary of an operator-attached read-only Parquet source, mirroring the
/// appliance manifest so every surface reports the same facts.
#[derive(Debug, Clone, Deserialize)]
pub struct AttachedSummary {
    pub format: String,
    pub row_count: u64,
    pub columns: usize,
    pub source_bytes: u64,
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn source_dir(data_root: &Path) -> PathBuf {
    data_root.join("control").join("sandbox").join("apollo-import-source")
}

/// Returns the attachment summary when the bucket folder carries a supported
/// `.parquet_attachment.json` manifest.
pub fn attached_summary(bucket_root: &Path) -> Option<AttachedSummary> {
    let bytes = fs::read(bucket_root.join(ATTACHMENT_MARKER)).ok()?;
    let summary: AttachedSummary = serde_json::from_slice(&bytes).ok()?;
    if summary.format != ATTACHMENT_FORMAT {
        return None;
    }
    Some(summary)
}

/// Column schema of the attached source, in LHR `DatasetSchema` form.
pub fn attached_schema(data_root: &Path) -> io::Result<crate::DatasetSchema> {
    crate::read_schema_file(source_dir(data_root).join("apollo-schema.json"))
}

/// Runs one bounded attached-Parquet query through the DuckDB worker and
/// returns its JSON result.
pub fn attached_query(
    data_root: &Path,
    bucket: &str,
    request: &QueryRequest,
    timeout_ms: u64,
) -> io::Result<Value> {
    let mut value = serde_json::to_value(request)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let object = value
        .as_object_mut()
        .ok_or_else(|| invalid("query request must be a JSON object"))?;
    object.insert("operation".into(), json!("query"));
    object.insert("bucket".into(), json!(bucket));
    object.insert("timeout_ms".into(), json!(timeout_ms));
    run_worker(&value)
}

/// Fills the numeric stats fields the REST `QueryResponse` contract expects;
/// the attached worker reports them as null because it scans Parquet directly.
pub fn normalize_query_result(mut value: Value) -> Value {
    if let Some(stats) = value.get_mut("stats").and_then(Value::as_object_mut) {
        for key in ["hits", "rows_examined", "pages_touched"] {
            if stats.get(key).map_or(true, |item| item.is_null()) {
                stats.insert(key.into(), json!(0));
            }
        }
    }
    value
}

fn run_worker(request: &Value) -> io::Result<Value> {
    let _guard = ATTACHED_QUERY_LOCK
        .lock()
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "attached Parquet query lock poisoned"))?;
    let bytes = serde_json::to_vec(request)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(invalid("attached Parquet query exceeds size limit"));
    }
    let mut process = Command::new("/usr/bin/python3")
        .arg(WORKER)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut input) = process.stdin.take() {
        input.write_all(&bytes)?;
    }
    let output = process.wait_with_output()?;
    if output.stdout.len() > MAX_RESPONSE_BYTES {
        return Err(invalid("attached Parquet query returned too much data"));
    }
    let decoded: Value = serde_json::from_slice(&output.stdout).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "attached Parquet worker returned invalid JSON: {error}; stderr: {}",
                String::from_utf8_lossy(&output.stderr[..output.stderr.len().min(2048)])
            ),
        )
    })?;
    if !output.status.success() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            decoded
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("attached Parquet query failed")
                .to_string(),
        ));
    }
    Ok(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_requires_supported_format() {
        let dir = tempfile::tempdir().unwrap();
        assert!(attached_summary(dir.path()).is_none());
        let stale = json!({
            "format": "LHR-ATTACHED-PARQUET/0",
            "row_count": 1_u64,
            "columns": 1_usize,
            "source_bytes": 1_u64,
            "files": [],
        });
        fs::write(dir.path().join(ATTACHMENT_MARKER), stale.to_string()).unwrap();
        assert!(attached_summary(dir.path()).is_none());
        let valid = json!({
            "format": "LHR-ATTACHED-PARQUET/1",
            "row_count": 50_761_482_u64,
            "columns": 114_usize,
            "source_bytes": 27_400_000_000_u64,
            "files": [],
        });
        fs::write(dir.path().join(ATTACHMENT_MARKER), valid.to_string()).unwrap();
        let summary = attached_summary(dir.path()).unwrap();
        assert_eq!(summary.row_count, 50_761_482);
        assert_eq!(summary.columns, 114);
    }

    #[test]
    fn normalize_fills_numeric_stats_only() {
        let value = normalize_query_result(json!({
            "rows": [], "returned": 0, "next_cursor": null,
            "stats": {"provider": "attached_parquet", "elapsed_micros": 5, "hierarchy_lookups": 0,
                      "optimized_equality_route": false, "rows_examined": null, "hits": null,
                      "pages_touched": null, "note": "scan"}
        }));
        let stats = value.get("stats").unwrap();
        assert_eq!(stats["hits"], json!(0));
        assert_eq!(stats["rows_examined"], json!(0));
        assert_eq!(stats["pages_touched"], json!(0));
        assert_eq!(stats["elapsed_micros"], json!(5));
        assert_eq!(stats["note"], json!("scan"));
    }
}
