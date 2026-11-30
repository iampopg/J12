//! Read-only forensic extraction of emails from Mobile (Android / iOS) and Desktop SQLite stores.

use std::path::Path;
use rusqlite::{Connection, OpenFlags};

use crate::db::generate_id;
use crate::parser::headers::parse_date;
use crate::parser::RawEmail;
use super::client_formats::{empty_raw_email, is_sqlite_file, parse_epoch_flexible, split_addr_list};

pub fn parse_sqlite_mail_store(path: &Path) -> Result<Vec<RawEmail>, String> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| format!("Cannot open SQLite store (may be encrypted): {}", e))?;

    let tables: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type='table'")
        .map_err(|e| format!("Encrypted or unreadable SQLite database: {}", e))?
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();

    let lower_tables: Vec<String> = tables.iter().map(|t| t.to_lowercase()).collect();

    // 1. iOS Finder/iTunes Unencrypted Backup `Manifest.db`
    if lower_tables.contains(&"files".to_string())
        && path.file_name().and_then(|n| n.to_str()).unwrap_or("").eq_ignore_ascii_case("Manifest.db")
    {
        return extract_ios_manifest_backup(&conn, path);
    }

    // 2. Android Gmail (`mailstore.<account>.db` -> `messages` table with `fromAddress`)
    if lower_tables.contains(&"messages".to_string()) {
        if let Ok(mut stmt) = conn.prepare(
            "SELECT COALESCE(_id, 0), COALESCE(fromAddress, ''), COALESCE(toAddresses, ''), COALESCE(ccAddresses, ''), COALESCE(subject, ''), COALESCE(dateSentMs, 0), COALESCE(body, ''), COALESCE(snippet, '') FROM messages LIMIT 25000",
        ) {
            let mut out = Vec::new();
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, String>(7)?,
                ))
            }) {
                for row in rows.flatten() {
                    let (id, from_raw, to_raw, cc_raw, subj, date_ms, body, snippet) = row;
                    let from_addr = crate::parser::headers::extract_email(&from_raw);
                    let is_html = body.contains('<') && body.contains('>');
                    out.push(empty_raw_email(
                        format!("gmail_android_{}_{}", id, generate_id()),
                        if from_addr.is_empty() { "unknown@gmail.android".to_string() } else { from_addr },
                        crate::parser::headers::extract_display_name(&from_raw),
                        split_addr_list(&to_raw),
                        split_addr_list(&cc_raw),
                        Some(subj),
                        parse_epoch_flexible(date_ms),
                        if is_html { Some(snippet) } else { Some(body.clone()) },
                        if is_html { Some(body) } else { None },
                        "Android Gmail",
                        false,
                        0,
                    ));
                }
            }
            if !out.is_empty() {
                return Ok(out);
            }
        }
    }

    // 3. Android AOSP / Samsung Email (`EmailProvider.db` + optional `EmailProviderBody.db`)
    if lower_tables.contains(&"message".to_string()) {
        if let Some(parent) = path.parent() {
            let body_db = parent.join("EmailProviderBody.db");
            if body_db.exists() {
                let _ = conn.execute("ATTACH DATABASE ?1 AS bodydb", [body_db.to_string_lossy().as_ref()]);
            }
        }
        let body_sql = "SELECT COALESCE(m._id,0), COALESCE(m.fromList,''), COALESCE(m.toList,''), COALESCE(m.ccList,''), COALESCE(m.subject,''), COALESCE(m.timeStamp,0), COALESCE(b.textContent,''), COALESCE(b.htmlContent,'') FROM Message m LEFT JOIN Body b ON b.messageKey = m._id LIMIT 25000";
        let body_attached_sql = "SELECT COALESCE(m._id,0), COALESCE(m.fromList,''), COALESCE(m.toList,''), COALESCE(m.ccList,''), COALESCE(m.subject,''), COALESCE(m.timeStamp,0), COALESCE(b.textContent,''), COALESCE(b.htmlContent,'') FROM Message m LEFT JOIN bodydb.Body b ON b.messageKey = m._id LIMIT 25000";
        let fallback_sql = "SELECT COALESCE(_id,0), COALESCE(fromList,''), COALESCE(toList,''), COALESCE(ccList,''), COALESCE(subject,''), COALESCE(timeStamp,0), COALESCE(snippet,''), '' FROM Message LIMIT 25000";

        for q in [body_sql, body_attached_sql, fallback_sql] {
            if let Ok(mut stmt) = conn.prepare(q) {
                if let Ok(rows) = stmt.query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, i64>(5)?,
                        r.get::<_, String>(6)?,
                        r.get::<_, String>(7)?,
                    ))
                }) {
                    let mut out = Vec::new();
                    for row in rows.flatten() {
                        let (id, f_raw, t_raw, c_raw, subj, ts, txt, html) = row;
                        let f_clean = f_raw.replace('\u{1}', " ").replace('\u{2}', " <");
                        let from_addr = crate::parser::headers::extract_email(&f_clean);
                        out.push(empty_raw_email(
                            format!("android_email_{}_{}", id, generate_id()),
                            if from_addr.is_empty() { "unknown@android.local".to_string() } else { from_addr },
                            None,
                            split_addr_list(&t_raw.replace('\u{1}', ",")),
                            split_addr_list(&c_raw.replace('\u{1}', ",")),
                            Some(subj),
                            parse_epoch_flexible(ts),
                            if txt.is_empty() { None } else { Some(txt) },
                            if html.is_empty() { None } else { Some(html) },
                            "Android Email",
                            false,
                            0,
                        ));
                    }
                    if !out.is_empty() {
                        return Ok(out);
                    }
                }
            }
        }
    }

    // 4. Apple Mail / iOS Mail `Envelope Index` (`messages` + `subjects` + `addresses`)
    if lower_tables.contains(&"messages".to_string()) && lower_tables.contains(&"subjects".to_string()) {
        let q = "SELECT m.ROWID, COALESCE(a.address, ''), COALESCE(a.comment, ''), COALESCE(s.subject, ''), COALESCE(m.date_sent, 0), COALESCE(m.deleted, 0)
                 FROM messages m
                 LEFT JOIN subjects s ON m.subject = s.ROWID
                 LEFT JOIN addresses a ON m.sender = a.ROWID
                 LIMIT 50000";
        if let Ok(mut stmt) = conn.prepare(q) {
            let mut out = Vec::new();
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, i64>(5)?,
                ))
            }) {
                for row in rows.flatten() {
                    let (rowid, sender, comment, subj, dsent, deleted) = row;
                    out.push(empty_raw_email(
                        format!("apple_env_{}_{}", rowid, generate_id()),
                        if sender.is_empty() { "unknown@apple.mail".to_string() } else { sender },
                        if comment.is_empty() { None } else { Some(comment) },
                        vec![],
                        vec![],
                        Some(subj),
                        parse_epoch_flexible(dsent),
                        Some("[Metadata extracted from Apple Mail / iOS Envelope Index]".to_string()),
                        None,
                        "Apple / iOS Mail Index",
                        deleted != 0,
                        0,
                    ));
                }
            }
            if !out.is_empty() {
                return Ok(out);
            }
        }
    }

    // 5. Generic Desktop / Mobile SQLite Mail Fallback
    extract_generic_sqlite_mail(&conn, &tables)
}

fn extract_ios_manifest_backup(conn: &Connection, manifest_path: &Path) -> Result<Vec<RawEmail>, String> {
    let Some(backup_root) = manifest_path.parent() else {
        return Err("Invalid iOS backup directory".to_string());
    };
    let mut stmt = conn
        .prepare(
            "SELECT fileID, relativePath FROM Files
             WHERE (relativePath LIKE '%Library/Mail/%.emlx' OR relativePath LIKE '%Library/Mail/%Envelope Index%')
               AND flags = 1",
        )
        .map_err(|e| format!("Encrypted or unsupported iOS Manifest.db: {}", e))?;

    let entries: Vec<(String, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();

    let mut out = Vec::new();
    for (file_id, rel_path) in entries {
        if file_id.len() < 2 {
            continue;
        }
        let blob_path = backup_root.join(&file_id[..2]).join(&file_id);
        if !blob_path.exists() {
            continue;
        }
        if rel_path.ends_with(".emlx") {
            if let Ok(mut ems) = super::parse_emlx(&blob_path) {
                for em in &mut ems {
                    em.folder_name = Some("iOS Backup Mail".to_string());
                }
                out.extend(ems);
            }
        } else if is_sqlite_file(&blob_path) {
            if let Ok(ems) = parse_sqlite_mail_store(&blob_path) {
                out.extend(ems);
            }
        }
    }

    if out.is_empty() {
        Err("No unencrypted Apple Mail messages found inside this iOS backup".to_string())
    } else {
        Ok(out)
    }
}

fn extract_generic_sqlite_mail(conn: &Connection, tables: &[String]) -> Result<Vec<RawEmail>, String> {
    for tbl in tables {
        let pragma = format!("PRAGMA table_info(\"{}\")", tbl.replace('"', ""));
        let Ok(mut cstmt) = conn.prepare(&pragma) else { continue };
        let cols: Vec<String> = cstmt
            .query_map([], |r| r.get::<_, String>(1))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        let lower_cols: Vec<String> = cols.iter().map(|c| c.to_lowercase()).collect();

        let find_col = |candidates: &[&str]| -> Option<String> {
            for cand in candidates {
                if let Some(pos) = lower_cols.iter().position(|c| c == cand) {
                    return Some(format!("\"{}\"", cols[pos].replace('"', "")));
                }
            }
            None
        };

        let Some(subj_col) = find_col(&["subject", "c0subject", "msg_subject"]) else { continue };
        let from_col = find_col(&["sender", "from_address", "fromaddress", "from_list", "author", "c3author"])
            .unwrap_or_else(|| "''".to_string());
        let to_col = find_col(&["recipients", "to_address", "toaddresses", "to_list", "c4recipients"])
            .unwrap_or_else(|| "''".to_string());
        let body_col = find_col(&["body", "preview", "snippet", "text_content", "c1body", "content"])
            .unwrap_or_else(|| "''".to_string());
        let date_col = find_col(&["date", "date_sent", "timestamp", "received_at", "sent_at"])
            .unwrap_or_else(|| "0".to_string());

        let sql = format!(
            "SELECT CAST({} AS TEXT), CAST({} AS TEXT), CAST({} AS TEXT), CAST({} AS TEXT), CAST({} AS TEXT) FROM \"{}\" LIMIT 25000",
            subj_col, from_col, to_col, body_col, date_col, tbl.replace('"', "")
        );
        if let Ok(mut qstmt) = conn.prepare(&sql) {
            let mut out = Vec::new();
            if let Ok(rows) = qstmt.query_map([], |r| {
                Ok((
                    r.get::<_, Option<String>>(0)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                ))
            }) {
                for row in rows.flatten() {
                    let (subj, f_raw, t_raw, body, d_raw) = row;
                    if subj.is_empty() && body.is_empty() {
                        continue;
                    }
                    let dt = d_raw.parse::<i64>().ok().and_then(parse_epoch_flexible).or_else(|| parse_date(&d_raw));
                    let from_addr = crate::parser::headers::extract_email(&f_raw);
                    out.push(empty_raw_email(
                        format!("sqlite_{}_{}", tbl, generate_id()),
                        if from_addr.is_empty() { "unknown@sqlite.mail".to_string() } else { from_addr },
                        None,
                        split_addr_list(&t_raw),
                        vec![],
                        Some(subj),
                        dt,
                        if body.is_empty() { None } else { Some(body) },
                        None,
                        &format!("SQLite ({})", tbl),
                        false,
                        0,
                    ));
                }
            }
            if !out.is_empty() {
                return Ok(out);
            }
        }
    }
    Err("No recognized email tables found in SQLite database".to_string())
}
