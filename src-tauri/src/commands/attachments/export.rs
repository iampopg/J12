use base64::Engine;
use serde_json::Value;
use tauri::State;

use crate::AppState;

/// Attempt to carve base64 payload for an inline/unextracted attachment from the parent email record.
fn recover_attachment_bytes_from_email(
    conn: &rusqlite::Connection,
    email_id: &str,
    filename: &str,
) -> Option<Vec<u8>> {
    let (body_text, body_html, headers_raw): (String, String, String) = conn
        .query_row(
            "SELECT COALESCE(body_text,''), COALESCE(body_html,''), COALESCE(headers_raw,'') FROM emails WHERE id=?1",
            [email_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .ok()?;

    let full_raw = format!("{}\n{}\n{}", headers_raw, body_text, body_html);
    let lower_fname = filename.to_lowercase();
    for term in [filename, lower_fname.as_str()] {
        if term.is_empty() {
            continue;
        }
        if let Some(pos) = full_raw.find(term) {
            let window = &full_raw[pos..full_raw.len().min(pos + 2_000_000)];
            if let Some(b64_start) = window.find("\r\n\r\n").or_else(|| window.find("\n\n")) {
                let candidate = &window[b64_start..];
                let clean_b64: String = candidate
                    .chars()
                    .take_while(|c| {
                        c.is_ascii_alphanumeric()
                            || *c == '+'
                            || *c == '/'
                            || *c == '='
                            || c.is_ascii_whitespace()
                    })
                    .filter(|c| !c.is_ascii_whitespace())
                    .collect();
                if clean_b64.len() > 16 {
                    if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(&clean_b64) {
                        return Some(bytes);
                    }
                }
            }
        }
    }
    None
}

#[tauri::command]
pub async fn export_attachment(
    state: State<'_, AppState>,
    input: Value,
) -> Result<String, String> {
    let attachment_id = input["attachment_id"]
        .as_str()
        .or_else(|| input["attachmentId"].as_str())
        .or_else(|| input["input"]["attachment_id"].as_str())
        .or_else(|| input["input"]["attachmentId"].as_str())
        .or_else(|| input.as_str())
        .unwrap_or("");

    let dest_dir = input["destination_dir"]
        .as_str()
        .or_else(|| input["dest"].as_str())
        .or_else(|| input["destination"].as_str())
        .or_else(|| input["input"]["destination_dir"].as_str())
        .unwrap_or("");

    let db = state.db.lock().await;

    let (filename, stored_path, sha256, email_id, case_id): (
        String,
        Option<String>,
        String,
        String,
        Option<String>,
    ) = db
        .conn
        .query_row(
            "SELECT a.filename, a.stored_path, a.sha256, a.email_id, e.case_id 
             FROM attachments a 
             JOIN emails e ON a.email_id = e.id 
             WHERE a.id=?1",
            [attachment_id],
            |r| {
                Ok((
                    r.get::<_, Option<String>>(0)?
                        .unwrap_or_else(|| "exported_file".to_string()),
                    r.get(1)?,
                    r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    r.get(3)?,
                    r.get(4)?,
                ))
            },
        )
        .map_err(|e| format!("Attachment not found: {}", e))?;

    let target_dir = if dest_dir.trim().is_empty() {
        crate::os_utils::default_downloads_dir()
    } else {
        crate::os_utils::expand_user_path(dest_dir)
    };
    std::fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Failed to create destination folder: {}", e))?;

    let safe_name = crate::os_utils::sanitize_filename(&filename);
    let target_file = target_dir.join(&safe_name);

    if let Some(src_path) = stored_path {
        let src = std::path::PathBuf::from(&src_path);
        if src.exists() {
            std::fs::copy(&src, &target_file)
                .map_err(|e| format!("Failed to copy attachment: {}", e))?;
            if let Some(ref cid) = case_id {
                crate::audit_logger::log_forensic_event(
                    cid,
                    "ATTACHMENT_EXPORT",
                    "FILE_EXPORTED_TO_DISK",
                    "Examiner",
                    None,
                    Some(&sha256),
                    &format!(
                        "Exported attachment \"{}\" (SHA256: {}) to destination \"{}\"",
                        safe_name,
                        sha256,
                        target_file.display()
                    ),
                );
            }
            return Ok(target_file.to_string_lossy().to_string());
        }
    }

    if let Some(recovered) = recover_attachment_bytes_from_email(&db.conn, &email_id, &filename) {
        std::fs::write(&target_file, &recovered)
            .map_err(|e| format!("Failed to write recovered attachment: {}", e))?;
        if let Some(ref cid) = case_id {
            crate::audit_logger::log_forensic_event(
                cid,
                "ATTACHMENT_EXPORT",
                "FILE_CARVED_TO_DISK",
                "Examiner",
                None,
                Some(&sha256),
                &format!(
                    "Carved and exported attachment \"{}\" ({} bytes) to \"{}\"",
                    safe_name,
                    recovered.len(),
                    target_file.display()
                ),
            );
        }
        return Ok(target_file.to_string_lossy().to_string());
    }

    Err(format!(
        "Binary payload for \"{}\" is not available on disk. Re-parse the source container to extract raw bytes.",
        safe_name
    ))
}

#[tauri::command]
pub async fn open_attachment_in_system(
    state: State<'_, AppState>,
    input: Value,
) -> Result<String, String> {
    let attachment_id = input["attachment_id"]
        .as_str()
        .or_else(|| input["attachmentId"].as_str())
        .or_else(|| input["id"].as_str())
        .or_else(|| input["input"]["attachment_id"].as_str())
        .or_else(|| input["input"]["attachmentId"].as_str())
        .or_else(|| input["input"]["id"].as_str())
        .or_else(|| input.as_str())
        .unwrap_or("");

    let db = state.db.lock().await;
    let (filename, stored_path, sha256, case_id): (String, Option<String>, String, Option<String>) =
        db.conn
            .query_row(
                "SELECT a.filename, a.stored_path, a.sha256, e.case_id 
                 FROM attachments a 
                 JOIN emails e ON a.email_id = e.id 
                 WHERE a.id=?1",
                [attachment_id],
                |r| {
                    Ok((
                        r.get::<_, Option<String>>(0)?
                            .unwrap_or_else(|| "attachment".to_string()),
                        r.get(1)?,
                        r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                        r.get(3)?,
                    ))
                },
            )
            .map_err(|e| format!("Attachment not found: {}", e))?;

    if let Some(path_str) = stored_path {
        let path = std::path::Path::new(&path_str);
        if path.exists() {
            crate::os_utils::open_path_in_os(path)?;
            if let Some(ref cid) = case_id {
                crate::audit_logger::log_forensic_event(
                    cid,
                    "ATTACHMENT_ACCESS",
                    "OPEN_IN_OS",
                    "Examiner",
                    None,
                    Some(&sha256),
                    &format!(
                        "Launched external OS viewer for attachment \"{}\" (SHA256: {})",
                        filename, sha256
                    ),
                );
            }
            return Ok(format!("Opened {}", filename));
        }
    }
    Err("Attachment file path not found on disk".to_string())
}

#[tauri::command]
pub async fn reveal_in_finder(
    state: State<'_, AppState>,
    input: Value,
) -> Result<String, String> {
    let attachment_id = input["attachment_id"]
        .as_str()
        .or_else(|| input["attachmentId"].as_str())
        .or_else(|| input["id"].as_str())
        .or_else(|| input["input"]["attachment_id"].as_str())
        .or_else(|| input["input"]["attachmentId"].as_str())
        .or_else(|| input["input"]["id"].as_str())
        .or_else(|| input.as_str())
        .unwrap_or("");

    let db = state.db.lock().await;
    let stored_path: Option<String> = db
        .conn
        .query_row(
            "SELECT stored_path FROM attachments WHERE id=?1",
            [attachment_id],
            |r| r.get(0),
        )
        .map_err(|e| format!("Attachment not found: {}", e))?;

    if let Some(path_str) = stored_path {
        let path = std::path::Path::new(&path_str);
        if path.exists() {
            crate::os_utils::reveal_path_in_file_manager(path)?;
            return Ok("Revealed in file manager".to_string());
        }
    }
    Err("Attachment file path not found on disk".to_string())
}
