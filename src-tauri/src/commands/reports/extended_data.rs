//! Extended forensic datasets for Belkasoft-grade comprehensive investigation reports:
//! - Temporal date range (`date_from`, `date_to`)
//! - Correspondent & Entity Intelligence Matrix (live fallback from `emails` if `entities` is empty)
//! - Extracted Forensic Artifacts (IPs, Domains, URLs, Financials, Credentials, Contacts)
//! - Investigator Case Notes
//! - Tagged & Bookmarked Evidentiary Emails
//! - Complete Communications Ledger fallback

use rusqlite::Connection;
use serde_json::{json, Value};

pub struct ExtendedReportBundle {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub entities: Vec<Value>,
    pub artifacts: Vec<Value>,
    pub case_notes: Vec<Value>,
    pub tagged_emails: Vec<Value>,
    pub fallback_messages: Vec<Value>,
}

pub fn collect_extended_dossier_data(
    conn: &Connection,
    case_id: &str,
    evidence_id: Option<&str>,
) -> ExtendedReportBundle {
    // 1. Date span
    let (date_from, date_to): (Option<String>, Option<String>) = if let Some(ev_id) = evidence_id {
        conn.query_row(
            "SELECT MIN(COALESCE(date_sent_utc, date_sent)), MAX(COALESCE(date_sent_utc, date_sent))
             FROM emails WHERE case_id = ?1 AND evidence_id = ?2",
            rusqlite::params![case_id, ev_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap_or((None, None))
    } else {
        conn.query_row(
            "SELECT MIN(COALESCE(date_sent_utc, date_sent)), MAX(COALESCE(date_sent_utc, date_sent))
             FROM emails WHERE case_id = ?1",
            [case_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap_or((None, None))
    };

    // 2. Entities & Top Correspondents (prefer `entities` table; fallback to live aggregation from `emails`)
    let mut entities: Vec<Value> = Vec::new();
    if evidence_id.is_none() {
        if let Ok(mut stmt) = conn.prepare(
            "SELECT email_address, display_name, sent_count, received_count, first_seen, last_seen, role
             FROM entities WHERE case_id = ?1
             ORDER BY (sent_count + received_count) DESC LIMIT 40",
        ) {
            if let Ok(rows) = stmt.query_map([case_id], |r| {
                Ok(json!({
                    "email_address": r.get::<_, String>(0)?,
                    "display_name": r.get::<_, Option<String>>(1)?,
                    "sent_count": r.get::<_, i64>(2).unwrap_or(0),
                    "received_count": r.get::<_, i64>(3).unwrap_or(0),
                    "first_seen": r.get::<_, Option<String>>(4)?,
                    "last_seen": r.get::<_, Option<String>>(5)?,
                    "role": r.get::<_, Option<String>>(6)?.unwrap_or_else(|| "correspondent".to_string()),
                }))
            }) {
                entities = rows.flatten().collect();
            }
        }
    }
    if entities.is_empty() {
        let sql = if evidence_id.is_some() {
            "SELECT from_addr, MAX(from_display), COUNT(*), MIN(date_sent_utc), MAX(date_sent_utc)
             FROM emails WHERE case_id = ?1 AND evidence_id = ?2 AND from_addr != ''
             GROUP BY from_addr ORDER BY COUNT(*) DESC LIMIT 40"
        } else {
            "SELECT from_addr, MAX(from_display), COUNT(*), MIN(date_sent_utc), MAX(date_sent_utc)
             FROM emails WHERE case_id = ?1 AND from_addr != ''
             GROUP BY from_addr ORDER BY COUNT(*) DESC LIMIT 40"
        };
        if let Ok(mut stmt) = conn.prepare(sql) {
            let mapped = if let Some(ev_id) = evidence_id {
                stmt.query_map(rusqlite::params![case_id, ev_id], map_sender_entity)
                    .ok()
                    .map(|r| r.flatten().collect::<Vec<_>>())
            } else {
                stmt.query_map([case_id], map_sender_entity)
                    .ok()
                    .map(|r| r.flatten().collect::<Vec<_>>())
            };
            entities = mapped.unwrap_or_default();
        }
    }

    // 3. Extracted Forensic Artifacts (`forensic_artifacts` + `artifacts_cache`)
    let mut artifacts: Vec<Value> = Vec::new();
    let art_sql = if evidence_id.is_some() {
        "SELECT fa.domain_id, fa.subcategory_id, fa.title, fa.primary_value, fa.severity, fa.email_subject, fa.email_from
         FROM forensic_artifacts fa
         JOIN emails e ON fa.email_id = e.id
         WHERE fa.case_id = ?1 AND e.evidence_id = ?2
         ORDER BY CASE fa.severity WHEN 'critical' THEN 1 WHEN 'high' THEN 2 WHEN 'medium' THEN 3 ELSE 4 END
         LIMIT 80"
    } else {
        "SELECT domain_id, subcategory_id, title, primary_value, severity, email_subject, email_from
         FROM forensic_artifacts
         WHERE case_id = ?1
         ORDER BY CASE severity WHEN 'critical' THEN 1 WHEN 'high' THEN 2 WHEN 'medium' THEN 3 ELSE 4 END
         LIMIT 80"
    };
    if let Ok(mut stmt) = conn.prepare(art_sql) {
        let mapped = if let Some(ev_id) = evidence_id {
            stmt.query_map(rusqlite::params![case_id, ev_id], map_artifact_row)
                .ok()
                .map(|r| r.flatten().collect::<Vec<_>>())
        } else {
            stmt.query_map([case_id], map_artifact_row)
                .ok()
                .map(|r| r.flatten().collect::<Vec<_>>())
        };
        artifacts = mapped.unwrap_or_default();
    }

    // 4. Investigator Case Notes
    let mut case_notes: Vec<Value> = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT title, category, author, COALESCE(content, note, ''), pinned, created_at
         FROM case_notes WHERE case_id = ?1
         ORDER BY pinned DESC, created_at DESC",
    ) {
        if let Ok(rows) = stmt.query_map([case_id], |r| {
            Ok(json!({
                "title": r.get::<_, Option<String>>(0)?.unwrap_or_else(|| "Note".to_string()),
                "category": r.get::<_, Option<String>>(1)?.unwrap_or_else(|| "general".to_string()),
                "author": r.get::<_, Option<String>>(2)?.unwrap_or_else(|| "Investigator".to_string()),
                "content": r.get::<_, String>(3)?,
                "pinned": r.get::<_, i64>(4).unwrap_or(0) != 0,
                "created_at": r.get::<_, Option<String>>(5)?.unwrap_or_default(),
            }))
        }) {
            case_notes = rows.flatten().collect();
        }
    }

    // 5. Tagged Evidentiary Messages (`email_tags`)
    let mut tagged_emails: Vec<Value> = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT t.tag, t.color, e.id, e.subject, e.from_addr, e.date_sent_utc, e.risk_score
         FROM email_tags t
         JOIN emails e ON t.email_id = e.id
         WHERE e.case_id = ?1
         ORDER BY t.created_at DESC LIMIT 60",
    ) {
        if let Ok(rows) = stmt.query_map([case_id], |r| {
            Ok(json!({
                "tag": r.get::<_, String>(0)?,
                "color": r.get::<_, Option<String>>(1)?.unwrap_or_else(|| "#3b82f6".to_string()),
                "email_id": r.get::<_, String>(2)?,
                "subject": r.get::<_, Option<String>>(3)?.unwrap_or_else(|| "(No Subject)".to_string()),
                "from_addr": r.get::<_, String>(4)?,
                "date_sent_utc": r.get::<_, Option<String>>(5)?,
                "risk_score": r.get::<_, i64>(6).unwrap_or(0),
            }))
        }) {
            tagged_emails = rows.flatten().collect();
        }
    }

    // 6. Fallback Communication Sample (used when 0 high-risk/deleted messages exist so report ledger still shows real emails)
    let mut fallback_messages: Vec<Value> = Vec::new();
    let msg_sql = if evidence_id.is_some() {
        "SELECT id, from_addr, from_display, to_addrs, subject, date_sent_utc, risk_score, folder_category, is_deleted, deleted_recovered
         FROM emails WHERE case_id = ?1 AND evidence_id = ?2
         ORDER BY risk_score DESC, date_sent_utc DESC LIMIT 50"
    } else {
        "SELECT id, from_addr, from_display, to_addrs, subject, date_sent_utc, risk_score, folder_category, is_deleted, deleted_recovered
         FROM emails WHERE case_id = ?1
         ORDER BY risk_score DESC, date_sent_utc DESC LIMIT 50"
    };
    if let Ok(mut stmt) = conn.prepare(msg_sql) {
        let mapped = if let Some(ev_id) = evidence_id {
            stmt.query_map(rusqlite::params![case_id, ev_id], map_ledger_row)
                .ok()
                .map(|r| r.flatten().collect::<Vec<_>>())
        } else {
            stmt.query_map([case_id], map_ledger_row)
                .ok()
                .map(|r| r.flatten().collect::<Vec<_>>())
        };
        fallback_messages = mapped.unwrap_or_default();
    }

    ExtendedReportBundle {
        date_from,
        date_to,
        entities,
        artifacts,
        case_notes,
        tagged_emails,
        fallback_messages,
    }
}

fn map_sender_entity(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "email_address": r.get::<_, String>(0)?,
        "display_name": r.get::<_, Option<String>>(1)?,
        "sent_count": r.get::<_, i64>(2).unwrap_or(0),
        "received_count": 0,
        "first_seen": r.get::<_, Option<String>>(3)?,
        "last_seen": r.get::<_, Option<String>>(4)?,
        "role": "sender",
    }))
}

fn map_artifact_row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "domain_id": r.get::<_, String>(0)?,
        "subcategory_id": r.get::<_, String>(1)?,
        "title": r.get::<_, String>(2)?,
        "primary_value": r.get::<_, String>(3)?,
        "severity": r.get::<_, String>(4)?,
        "email_subject": r.get::<_, Option<String>>(5)?,
        "email_from": r.get::<_, String>(6)?,
    }))
}

fn map_ledger_row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "from_addr": r.get::<_, String>(1)?,
        "from_display": r.get::<_, Option<String>>(2)?,
        "to_addrs": r.get::<_, String>(3)?,
        "subject": r.get::<_, Option<String>>(4)?.unwrap_or_else(|| "(No Subject)".to_string()),
        "date_sent_utc": r.get::<_, Option<String>>(5)?,
        "risk_score": r.get::<_, i64>(6).unwrap_or(0),
        "folder_category": r.get::<_, Option<String>>(7)?.unwrap_or_else(|| "inbox".to_string()),
        "is_deleted": r.get::<_, Option<bool>>(8)?.unwrap_or(false),
        "deleted_recovered": r.get::<_, Option<bool>>(9)?.unwrap_or(false),
    }))
}
