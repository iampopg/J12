use serde::{Deserialize, Serialize};
use std::time::Instant;
use tauri::State;

use crate::AppState;
use super::super::helpers::{boolv, u8v};

#[derive(Debug, Deserialize)]
pub struct FtsSearchInput {
    pub case_id: String,
    pub query: String,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub evidence_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct FtsSearchResultItem {
    pub id: String,
    pub evidence_id: String,
    pub case_id: String,
    pub message_id: Option<String>,
    pub from_addr: String,
    pub from_display: Option<String>,
    pub to_addrs: String,
    pub cc_addrs: String,
    pub subject: Option<String>,
    pub date_sent: Option<String>,
    pub date_sent_utc: Option<String>,
    pub folder_category: String,
    pub is_deleted: bool,
    pub deleted_recovered: bool,
    pub risk_score: u8,
    pub flags: Option<String>,
    pub snippet: Option<String>,
    pub match_rank: f64,
}

#[derive(Debug, Serialize)]
pub struct FtsSearchResponse {
    pub total_hits: usize,
    pub execution_ms: f64,
    pub query_parsed: String,
    pub items: Vec<FtsSearchResultItem>,
}

#[derive(Default)]
struct ParsedDfirQuery {
    fts_text: String,
    sql_clauses: Vec<String>,
    like_params: Vec<String>,
}

fn parse_dfir_query(raw: &str) -> ParsedDfirQuery {
    let mut out = ParsedDfirQuery::default();
    let mut free_tokens: Vec<&str> = Vec::new();

    for tok in raw.split_whitespace() {
        let lower = tok.to_lowercase();
        if lower == "risk:critical" {
            out.sql_clauses.push("emails.risk_score >= 75".to_string());
        } else if lower == "risk:high" {
            out.sql_clauses.push("emails.risk_score >= 40".to_string());
        } else if lower == "risk:medium" {
            out.sql_clauses.push("emails.risk_score >= 20".to_string());
        } else if lower == "is:deleted" || lower == "is:trash" {
            out.sql_clauses.push(
                "(emails.is_deleted = 1 OR emails.deleted_recovered = 1 OR emails.folder_category IN ('soft_deleted','trash','deleted'))"
                    .to_string(),
            );
        } else if lower == "is:sent" {
            out.sql_clauses.push("emails.folder_category = 'sent'".to_string());
        } else if lower == "is:inbox" {
            out.sql_clauses.push("emails.folder_category = 'inbox'".to_string());
        } else if lower == "is:spam" {
            out.sql_clauses.push("emails.folder_category = 'spam'".to_string());
        } else if lower == "has:attachment" || lower == "has:attachments" {
            out.sql_clauses.push(
                "EXISTS (SELECT 1 FROM attachments a WHERE a.email_id = emails.id)".to_string(),
            );
        } else if let Some(val) = lower.strip_prefix("from:") {
            let v = val.trim_matches('"');
            if !v.is_empty() {
                out.like_params.push(format!("%{}%", v));
                out.sql_clauses.push(
                    "(LOWER(emails.from_addr) LIKE ? OR LOWER(COALESCE(emails.from_display,'')) LIKE ?)"
                        .to_string(),
                );
                out.like_params.push(format!("%{}%", v));
            }
        } else if let Some(val) = lower.strip_prefix("to:") {
            let v = val.trim_matches('"');
            if !v.is_empty() {
                out.like_params.push(format!("%{}%", v));
                out.sql_clauses.push(
                    "(LOWER(emails.to_addrs) LIKE ? OR LOWER(COALESCE(emails.cc_addrs,'')) LIKE ?)"
                        .to_string(),
                );
                out.like_params.push(format!("%{}%", v));
            }
        } else if let Some(val) = lower.strip_prefix("subject:") {
            let v = val.trim_matches('"');
            if !v.is_empty() {
                out.like_params.push(format!("%{}%", v));
                out.sql_clauses
                    .push("LOWER(COALESCE(emails.subject,'')) LIKE ?".to_string());
            }
        } else {
            free_tokens.push(tok);
        }
    }

    let joined_free = free_tokens.join(" ");
    out.fts_text = sanitize_fts5_query(&joined_free);
    out
}

pub fn sanitize_fts5_query(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return "".to_string();
    }

    let has_boolean = trimmed.contains(" AND ")
        || trimmed.contains(" OR ")
        || trimmed.contains(" NOT ")
        || trimmed.starts_with("NEAR(")
        || trimmed.contains('(');
    let has_quotes = trimmed.contains('"');

    if has_boolean || has_quotes {
        let quote_count = trimmed.chars().filter(|&c| c == '"').count();
        if quote_count % 2 != 0 {
            format!("{}\"", trimmed)
        } else {
            trimmed.to_string()
        }
    } else {
        let words: Vec<&str> = trimmed.split_whitespace().collect();
        let formatted: Vec<String> = words
            .iter()
            .map(|w| {
                let clean: String = w
                    .chars()
                    .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '@' || *c == '.' || *c == '-')
                    .collect();
                if clean.is_empty() {
                    "".to_string()
                } else if clean.ends_with('*') {
                    clean
                } else {
                    format!("\"{}\"*", clean)
                }
            })
            .filter(|s| !s.is_empty())
            .collect();

        formatted.join(" ")
    }
}

fn map_result_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<FtsSearchResultItem> {
    Ok(FtsSearchResultItem {
        id: row.get(0)?,
        evidence_id: row.get(1)?,
        case_id: row.get(2)?,
        message_id: row.get(3)?,
        from_addr: row.get(4)?,
        from_display: row.get(5)?,
        to_addrs: row.get(6)?,
        cc_addrs: row.get(7)?,
        subject: row.get(8)?,
        date_sent: row.get(9)?,
        date_sent_utc: row.get(10)?,
        folder_category: row.get(11)?,
        is_deleted: boolv(row, 12),
        deleted_recovered: boolv(row, 13),
        risk_score: u8v(row, 14),
        flags: row.get(15)?,
        snippet: row.get(16)?,
        match_rank: row.get(17)?,
    })
}

#[tauri::command]
pub async fn fts_search(
    state: State<'_, AppState>,
    input: FtsSearchInput,
) -> Result<FtsSearchResponse, String> {
    let start_time = Instant::now();
    let db = state.db.lock().await;

    let parsed = parse_dfir_query(&input.query);
    if parsed.fts_text.is_empty() && parsed.sql_clauses.is_empty() {
        return Ok(FtsSearchResponse {
            total_hits: 0,
            execution_ms: 0.0,
            query_parsed: "".to_string(),
            items: vec![],
        });
    }

    let limit = input.limit.unwrap_or(200) as i64;
    let offset = input.offset.unwrap_or(0) as i64;

    let mut params: Vec<String> = vec![input.case_id.clone()];
    let mut where_parts: Vec<String> = Vec::new();

    let use_fts = !parsed.fts_text.is_empty();
    if use_fts {
        where_parts.push("emails_fts.case_id = ?".to_string());
        where_parts.push("emails_fts MATCH ?".to_string());
        params.push(parsed.fts_text.clone());
    } else {
        where_parts.push("emails.case_id = ?".to_string());
    }

    if let Some(ev_id) = input
        .evidence_id
        .as_ref()
        .filter(|s| !s.is_empty() && *s != "all")
    {
        where_parts.push("emails.evidence_id = ?".to_string());
        params.push(ev_id.clone());
    }

    for clause in &parsed.sql_clauses {
        where_parts.push(clause.clone());
    }
    params.extend(parsed.like_params.iter().cloned());

    let where_sql = where_parts.join(" AND ");
    let from_sql = if use_fts {
        "FROM emails_fts JOIN emails ON emails.id = emails_fts.email_id"
    } else {
        "FROM emails"
    };

    let count_sql = format!("SELECT count(*) {} WHERE {}", from_sql, where_sql);
    let total_hits: usize = db
        .conn
        .query_row(
            &count_sql,
            rusqlite::params_from_iter(params.iter()),
            |r| r.get(0),
        )
        .unwrap_or(0);

    let select_sql = if use_fts {
        format!(
            "SELECT emails.id, emails.evidence_id, emails.case_id, emails.message_id,
                    emails.from_addr, emails.from_display, emails.to_addrs, emails.cc_addrs,
                    emails.subject, emails.date_sent, emails.date_sent_utc, emails.folder_category,
                    emails.is_deleted, emails.deleted_recovered, emails.risk_score, emails.flags,
                    snippet(emails_fts, 5, '<mark class=\"fts-hit\">', '</mark>', '...', 28) as hit_snippet,
                    bm25(emails_fts) as rank_score
             {} WHERE {} ORDER BY rank_score LIMIT {} OFFSET {}",
            from_sql, where_sql, limit, offset
        )
    } else {
        format!(
            "SELECT emails.id, emails.evidence_id, emails.case_id, emails.message_id,
                    emails.from_addr, emails.from_display, emails.to_addrs, emails.cc_addrs,
                    emails.subject, emails.date_sent, emails.date_sent_utc, emails.folder_category,
                    emails.is_deleted, emails.deleted_recovered, emails.risk_score, emails.flags,
                    SUBSTR(COALESCE(emails.body_text,''), 1, 180) as hit_snippet,
                    CAST(-emails.risk_score AS REAL) as rank_score
             {} WHERE {} ORDER BY emails.risk_score DESC, emails.date_sent_utc DESC LIMIT {} OFFSET {}",
            from_sql, where_sql, limit, offset
        )
    };

    let mut stmt = db
        .conn
        .prepare(&select_sql)
        .map_err(|e| format!("Search query syntax error: {}", e))?;
    let items: Vec<FtsSearchResultItem> = stmt
        .query_map(rusqlite::params_from_iter(params.iter()), map_result_row)
        .map_err(|e| format!("Search execution error: {}", e))?
        .filter_map(|r| r.ok())
        .collect();

    let elapsed = start_time.elapsed().as_secs_f64() * 1000.0;
    let parsed_summary = if use_fts {
        parsed.fts_text
    } else {
        parsed.sql_clauses.join(" AND ")
    };

    crate::audit_logger::log_forensic_event(
        &input.case_id,
        "FTS_SEARCH",
        "INDEX_QUERY_EXECUTED",
        "Examiner",
        input.evidence_id.as_deref(),
        None,
        &format!(
            "Executed DFIR search [\"{}\"] -> {} hits in {:.2}ms",
            input.query, total_hits, elapsed
        ),
    );

    Ok(FtsSearchResponse {
        total_hits,
        execution_ms: elapsed,
        query_parsed: parsed_summary,
        items,
    })
}
