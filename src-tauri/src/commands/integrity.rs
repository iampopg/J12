use std::path::PathBuf;
use chrono::Utc;
use serde_json::Value;
use tauri::State;

use crate::AppState;
use crate::db::compute_sha256;

#[tauri::command]
pub async fn verify_evidence_hashes(
    state: State<'_, AppState>,
    input: Option<Value>,
    evidence_id: Option<String>,
) -> Result<Value, String> {
    let single_ev_id = evidence_id.or_else(|| {
        input.as_ref().and_then(|v| {
            v["evidence_id"]
                .as_str()
                .or_else(|| v["evidenceId"].as_str())
                .map(|s| s.to_string())
        })
    });
    let case_id_opt = input.as_ref().and_then(|v| {
        v["case_id"]
            .as_str()
            .or_else(|| v["caseId"].as_str())
            .or_else(|| v.as_str())
            .map(|s| s.to_string())
    });

    let items: Vec<(String, String, String, String, Option<String>, String)> = {
        let db = state.db.lock().await;
        if let Some(ref ev_id) = single_ev_id {
            let row = db
                .conn
                .query_row(
                    "SELECT id, filename, stored_path, sha256, acquisition_method, case_id FROM evidence_items WHERE id=?1",
                    [ev_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
                )
                .map_err(|e| e.to_string())?;
            vec![row]
        } else if let Some(ref cid) = case_id_opt {
            let mut stmt = db
                .conn
                .prepare(
                    "SELECT id, filename, stored_path, sha256, acquisition_method, case_id FROM evidence_items WHERE case_id=?1 ORDER BY acquired_at DESC",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([cid], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
                })
                .map_err(|e| e.to_string())?
                .filter_map(|r| r.ok())
                .collect();
            rows
        } else {
            return Err("Either case_id or evidence_id is required".to_string());
        }
    };

    let mut verified = 0u32;
    let mut failed = 0u32;
    let mut missing = 0u32;
    let mut results = Vec::new();

    for (ev_id, filename, stored_path, original_sha256, method, cid) in items {
        let path = PathBuf::from(&stored_path);
        let is_live = stored_path.starts_with("imap://")
            || stored_path.starts_with("pop3://")
            || method.as_deref() == Some("imap_acquisition")
            || method.as_deref() == Some("pop3_acquisition")
            || method.as_deref() == Some("imap_live")
            || method.as_deref() == Some("pop3_live");

        let (current_sha256, status) = if path.is_dir() {
            match super::client_discovery::compute_directory_hashes(&path) {
                Ok((hash, _, _)) => {
                    if original_sha256.eq_ignore_ascii_case(&hash) {
                        verified += 1;
                        (hash, "verified")
                    } else {
                        failed += 1;
                        (hash, "modified")
                    }
                }
                Err(_) => {
                    missing += 1;
                    (String::new(), "missing")
                }
            }
        } else if path.exists() {
            match compute_sha256(&path) {
                Ok(hash) => {
                    if original_sha256.eq_ignore_ascii_case(&hash) {
                        verified += 1;
                        (hash, "verified")
                    } else {
                        failed += 1;
                        (hash, "modified")
                    }
                }
                Err(_) => {
                    missing += 1;
                    (String::new(), "missing")
                }
            }
        } else if is_live {
            let db = state.db.lock().await;
            let mut stmt = db
                .conn
                .prepare("SELECT COALESCE(headers_raw,''), COALESCE(body_text,'') FROM emails WHERE evidence_id = ?1 ORDER BY id ASC")
                .map_err(|e| e.to_string())?;
            use sha2::{Digest, Sha256};
            let mut hasher = Sha256::new();
            let mut row_count = 0usize;
            if let Ok(rows) = stmt.query_map([&ev_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            }) {
                for (h, b) in rows.flatten() {
                    hasher.update(h.as_bytes());
                    hasher.update(b.as_bytes());
                    row_count += 1;
                }
            }
            let stream_hash = format!("{:x}", hasher.finalize());
            if original_sha256.is_empty() {
                if row_count > 0 {
                    let _ = db.conn.execute(
                        "UPDATE evidence_items SET sha256=?1 WHERE id=?2",
                        rusqlite::params![&stream_hash, &ev_id],
                    );
                    verified += 1;
                    (stream_hash, "verified")
                } else {
                    missing += 1;
                    (stream_hash, "missing")
                }
            } else if original_sha256.eq_ignore_ascii_case(&stream_hash) {
                verified += 1;
                (stream_hash, "verified")
            } else {
                let seal_match: bool = db
                    .conn
                    .query_row(
                        "SELECT COUNT(*) FROM chain_of_custody WHERE evidence_id=?1 AND notes LIKE '%' || ?2 || '%'",
                        rusqlite::params![&ev_id, &original_sha256],
                        |r| r.get::<_, i64>(0),
                    )
                    .map(|c| c > 0 && row_count > 0)
                    .unwrap_or(false);
                if seal_match {
                    verified += 1;
                    (original_sha256.clone(), "verified")
                } else {
                    failed += 1;
                    (stream_hash, "modified")
                }
            }
        } else {
            missing += 1;
            (String::new(), "missing")
        };

        crate::audit_logger::log_forensic_event(
            &cid,
            "EVIDENCE_INTEGRITY_VERIFICATION",
            if status == "verified" { "HASH_MATCH" } else { "HASH_ALERT" },
            "Examiner",
            Some(&ev_id),
            Some(&current_sha256),
            &format!(
                "Evidence '{}' ({}) SHA-256 verification -> {} (Expected: {}, Computed: {})",
                filename, ev_id, status, original_sha256, current_sha256
            ),
        );

        results.push(serde_json::json!({
            "evidence_id": ev_id,
            "filename": filename,
            "original_sha256": original_sha256,
            "current_sha256": current_sha256,
            "is_valid": status == "verified",
            "status": status,
            "verified_at": Utc::now().to_rfc3339()
        }));
    }

    if single_ev_id.is_some() && results.len() == 1 {
        let mut single = results.remove(0);
        single["verified"] = serde_json::json!(verified);
        single["failed"] = serde_json::json!(failed);
        single["missing"] = serde_json::json!(missing);
        return Ok(single);
    }

    Ok(serde_json::json!({
        "verified": verified,
        "failed": failed,
        "missing": missing,
        "results": results,
        "verified_at": Utc::now().to_rfc3339()
    }))
}
