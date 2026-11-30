//! Parsers and sniffers for Outlook for Mac (`.olk14Message` / `.olk15Message`),
//! Linux/BSD Maildir (`cur/`, `new/`), and extensionless RFC822 / MBOX / SQLite files.

use std::fs;
use std::io::Read;
use std::path::Path;
use chrono::{TimeZone, Utc};

use crate::db::generate_id;
use crate::parser::RawEmail;

/// Check whether a file begins with the 16-byte SQLite 3 header.
pub fn is_sqlite_file(path: &Path) -> bool {
    let Ok(mut f) = fs::File::open(path) else { return false };
    let mut head = [0u8; 16];
    if f.read(&mut head).unwrap_or(0) < 16 {
        return false;
    }
    &head == b"SQLite format 3\0"
}

/// Inspect an extensionless file (Maildir `cur`/`new`, Thunderbird MBOX, Claws Mail, `/var/mail`)
/// and return `Some("mbox")`, `Some("eml")`, or `Some("sqlite_mail")` if recognized.
pub fn sniff_extensionless_mail_file(path: &Path) -> Option<&'static str> {
    let Ok(meta) = path.metadata() else { return None };
    if !meta.is_file() || meta.len() < 32 {
        return None;
    }
    let Ok(mut f) = fs::File::open(path) else { return None };
    let mut buf = [0u8; 384];
    let n = f.read(&mut buf).unwrap_or(0);
    if n >= 16 && &buf[..16] == b"SQLite format 3\0" {
        return Some("sqlite_mail");
    }
    let sample = String::from_utf8_lossy(&buf[..n]);
    if sample.starts_with("From ") {
        return Some("mbox");
    }
    let lower = sample.to_ascii_lowercase();
    let header_hits = [
        "return-path:",
        "received:",
        "from:",
        "message-id:",
        "subject:",
        "mime-version:",
        "date:",
        "delivered-to:",
    ]
    .iter()
    .filter(|h| lower.contains(**h))
    .count();

    if header_hits >= 2 {
        Some("eml")
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn empty_raw_email(
    message_id: String,
    from_addr: String,
    from_display: Option<String>,
    to_addrs: Vec<String>,
    cc_addrs: Vec<String>,
    subject: Option<String>,
    date_sent: Option<chrono::DateTime<Utc>>,
    body_text: Option<String>,
    body_html: Option<String>,
    folder_name: &str,
    is_deleted: bool,
    raw_size: u64,
) -> RawEmail {
    let (cat, rec) = if is_deleted {
        ("soft_deleted".to_string(), "soft_deleted".to_string())
    } else {
        super::classify_folder(folder_name)
    };
    RawEmail {
        message_id,
        from_addr,
        from_display,
        to_addrs,
        to_display_names: vec![],
        cc_addrs,
        cc_display_names: vec![],
        bcc_addrs: vec![],
        folder_name: Some(folder_name.to_string()),
        folder_category: cat,
        recovery_status: rec,
        subject: subject.clone(),
        subject_raw: subject,
        date_sent,
        headers_raw: String::new(),
        headers_json: "{}".to_string(),
        body_text,
        body_html,
        raw_size,
        raw_offset: 0,
        attachments: vec![],
        warnings: vec![],
        received_chain: vec![],
        return_path: None,
        reply_to: None,
        x_mailer: None,
        x_originating_ip: None,
        importance: None,
        in_reply_to: None,
        references: vec![],
        x_to_header: None,
        x_cc_header: None,
    }
}

/// Parse Outlook for Mac `.olk14Message` / `.olk15Message` files.
pub fn parse_olk_message(path: &Path) -> Result<Vec<RawEmail>, String> {
    let bytes = fs::read(path).map_err(|e| format!("Failed to read OLK message: {}", e))?;
    if bytes.is_empty() {
        return Err("Empty OLK message".to_string());
    }

    let lossy = String::from_utf8_lossy(&bytes);
    if lossy.contains("\nFrom:") && (lossy.contains("\nSubject:") || lossy.contains("\nDate:")) {
        if let Some(pos) = lossy.find("Received:").or_else(|| lossy.find("From:")) {
            if let Ok(mut em) = crate::parser::eml::parse_rfc5322(&lossy[pos..], 0, bytes.len() as u64) {
                em.folder_name = Some("Outlook for Mac".to_string());
                return Ok(vec![em]);
            }
        }
    }

    let lower = lossy.to_ascii_lowercase();
    let html_body = if let Some(hstart) = lower.find("<html").or_else(|| lower.find("<div")).or_else(|| lower.find("<body")) {
        let hend = lower[hstart..]
            .rfind("</html>")
            .map(|i| hstart + i + 7)
            .or_else(|| lower[hstart..].rfind("</body>").map(|i| hstart + i + 7))
            .unwrap_or_else(|| lossy.len().min(hstart + 65_536));
        Some(lossy[hstart..hend].to_string())
    } else {
        None
    };

    let mut utf16_runs: Vec<String> = Vec::new();
    let mut cur = Vec::new();
    let mut i = 0;
    while i + 1 < bytes.len() {
        let u = u16::from_le_bytes([bytes[i], bytes[i + 1]]);
        if (0x20..=0x7E).contains(&u) || (0xA0..=0x024F).contains(&u) {
            cur.push(u);
        } else {
            if cur.len() >= 4 {
                if let Ok(s) = String::from_utf16(&cur) {
                    utf16_runs.push(s.trim().to_string());
                }
            }
            cur.clear();
        }
        i += 2;
    }

    let mut emails_found: Vec<String> = Vec::new();
    for run in &utf16_runs {
        for token in run.split(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | ';' | ',')) {
            if token.contains('@') && token.contains('.') && token.len() >= 5 && !emails_found.contains(&token.to_lowercase()) {
                emails_found.push(token.to_lowercase());
            }
        }
    }

    let from_addr = emails_found.first().cloned().unwrap_or_else(|| "outlook-mac@local".to_string());
    let to_addrs = if emails_found.len() > 1 { emails_found[1..].to_vec() } else { vec![] };
    let subject = utf16_runs
        .iter()
        .find(|s| !s.contains('@') && !s.contains("http") && !s.contains("com.microsoft") && s.len() >= 5 && s.len() <= 160)
        .cloned()
        .or_else(|| path.file_stem().and_then(|s| s.to_str()).map(|s| format!("OLK Message {}", s)));

    let text_fallback = if html_body.is_none() {
        let joined = utf16_runs.join("\n");
        if joined.trim().is_empty() { None } else { Some(joined) }
    } else {
        None
    };

    let mtime = path
        .metadata()
        .ok()
        .and_then(|m| m.modified().ok())
        .map(chrono::DateTime::<Utc>::from);

    Ok(vec![empty_raw_email(
        format!("olk_{}", generate_id()),
        from_addr,
        None,
        to_addrs,
        vec![],
        subject,
        mtime,
        text_fallback,
        html_body,
        "Outlook for Mac",
        false,
        bytes.len() as u64,
    )])
}

pub(crate) fn parse_epoch_flexible(val: i64) -> Option<chrono::DateTime<Utc>> {
    if val <= 0 {
        return None;
    }
    if (400_000_000..900_000_000).contains(&val) {
        return Utc.timestamp_opt(val + 978_307_200, 0).single();
    }
    if (900_000_001..4_102_444_800).contains(&val) {
        return Utc.timestamp_opt(val, 0).single();
    }
    if (900_000_000_000..4_102_444_800_000).contains(&val) {
        return Utc.timestamp_millis_opt(val).single();
    }
    if val >= 900_000_000_000_000 {
        return Utc.timestamp_opt(val / 1_000_000, 0).single();
    }
    None
}

pub(crate) fn split_addr_list(raw: &str) -> Vec<String> {
    raw.split([',', ';', '\n'])
        .map(|s| crate::parser::headers::extract_email(s.trim()))
        .filter(|s| !s.is_empty())
        .collect()
}
