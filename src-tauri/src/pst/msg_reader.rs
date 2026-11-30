//! Pure-Rust Microsoft Outlook `.msg` (OLE Compound File Binary) parser.

use std::path::Path;
use chrono::{DateTime, NaiveDateTime, Utc};
use msg_parser::Outlook;

use crate::db::generate_id;
use crate::parser::types::{RawAttachment, RawEmail};

fn parse_msg_timestamp(raw: &str) -> Option<DateTime<Utc>> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Utc));
    }
    if let Ok(dt) = DateTime::parse_from_rfc2822(s) {
        return Some(dt.with_timezone(&Utc));
    }
    for fmt in [
        "%Y-%m-%d %H:%M:%S%.f UTC",
        "%Y-%m-%d %H:%M:%S UTC",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
    ] {
        if let Ok(ndt) = NaiveDateTime::parse_from_str(s, fmt) {
            return Some(ndt.and_utc());
        }
    }
    None
}

fn convert_outlook_msg(outlook: &Outlook, raw_size: u64, out: &mut Vec<RawEmail>) {
    let transport_raw = outlook.headers.raw.clone();

    // If transport headers exist, leverage RFC 5322 header parser for hop chain & spoofing telemetry
    let parsed_hdr = if !transport_raw.trim().is_empty() {
        crate::parser::eml::parse_rfc5322(&format!("{}\r\n\r\n", transport_raw), 0, raw_size).ok()
    } else {
        None
    };

    let from_addr = if !outlook.sender.email.is_empty() {
        outlook.sender.email.clone()
    } else {
        parsed_hdr
            .as_ref()
            .map(|h| h.from_addr.clone())
            .unwrap_or_default()
    };

    let from_display = if !outlook.sender.name.is_empty() {
        Some(outlook.sender.name.clone())
    } else {
        parsed_hdr.as_ref().and_then(|h| h.from_display.clone())
    };

    let to_addrs: Vec<String> = outlook
        .to
        .iter()
        .filter_map(|p| {
            if !p.email.is_empty() {
                Some(p.email.clone())
            } else if !p.name.is_empty() {
                Some(p.name.clone())
            } else {
                None
            }
        })
        .collect();
    let to_display_names: Vec<String> = outlook
        .to
        .iter()
        .filter(|p| !p.name.is_empty())
        .map(|p| p.name.clone())
        .collect();

    let cc_addrs: Vec<String> = outlook
        .cc
        .iter()
        .filter_map(|p| (!p.email.is_empty()).then(|| p.email.clone()))
        .collect();
    let cc_display_names: Vec<String> = outlook
        .cc
        .iter()
        .filter(|p| !p.name.is_empty())
        .map(|p| p.name.clone())
        .collect();

    let bcc_addrs: Vec<String> = outlook
        .bcc
        .iter()
        .filter_map(|p| (!p.email.is_empty()).then(|| p.email.clone()))
        .collect();

    let message_id = if !outlook.headers.message_id.trim().is_empty() {
        outlook
            .headers
            .message_id
            .trim_matches(|c| c == '<' || c == '>' || c == ' ')
            .to_string()
    } else if let Some(ref h) = parsed_hdr {
        h.message_id.clone()
    } else {
        format!("msg_{}", generate_id())
    };

    let date_sent = parse_msg_timestamp(&outlook.client_submit_time)
        .or_else(|| parse_msg_timestamp(&outlook.message_delivery_time))
        .or_else(|| parse_msg_timestamp(&outlook.headers.date))
        .or_else(|| parse_msg_timestamp(&outlook.creation_time))
        .or_else(|| parsed_hdr.as_ref().and_then(|h| h.date_sent));

    let raw_html = if !outlook.html.trim().is_empty() {
        Some(outlook.html.clone())
    } else {
        outlook.html_from_rtf()
    };
    let body_html = raw_html.map(|h| outlook.resolve_cid_references(&h));

    let body_text = if !outlook.body.trim().is_empty() {
        Some(outlook.body.clone())
    } else {
        None
    };

    let mut attachments = Vec::new();
    for att in &outlook.attachments {
        if att.is_embedded_message() {
            if let Some(Ok(nested)) = att.as_message() {
                convert_outlook_msg(&nested, 0, out);
            }
            continue;
        }
        let fname = if !att.long_file_name.trim().is_empty() {
            Some(att.long_file_name.clone())
        } else if !att.file_name.trim().is_empty() {
            Some(att.file_name.clone())
        } else if !att.display_name.trim().is_empty() {
            Some(att.display_name.clone())
        } else {
            None
        };
        let content_type = if !att.mime_tag.trim().is_empty() {
            att.mime_tag.clone()
        } else {
            "application/octet-stream".to_string()
        };
        let bytes = if !att.payload_bytes.is_empty() {
            att.payload_bytes.clone()
        } else {
            Vec::new()
        };
        if !bytes.is_empty() || fname.is_some() {
            attachments.push(RawAttachment {
                filename: fname,
                content_type,
                data: bytes,
                is_inline: !att.content_id.trim().is_empty(),
            });
        }
    }

    let subject = if !outlook.subject.trim().is_empty() {
        Some(outlook.subject.clone())
    } else {
        None
    };

    let headers_raw = if !transport_raw.trim().is_empty() {
        transport_raw
    } else {
        format!(
            "Message-ID: <{}>\r\nFrom: {}\r\nTo: {}\r\nSubject: {}\r\nMessage-Class: {}\r\n",
            message_id,
            from_addr,
            to_addrs.join(", "),
            outlook.subject,
            outlook.message_class
        )
    };

    let importance = match outlook.importance {
        2 => Some("High".to_string()),
        0 => Some("Low".to_string()),
        _ => None,
    };

    out.push(RawEmail {
        message_id,
        from_addr,
        from_display,
        to_addrs,
        to_display_names,
        cc_addrs,
        cc_display_names,
        bcc_addrs,
        subject: subject.clone(),
        subject_raw: subject,
        date_sent,
        headers_raw,
        headers_json: parsed_hdr
            .as_ref()
            .map(|h| h.headers_json.clone())
            .unwrap_or_else(|| "{}".to_string()),
        body_text,
        body_html,
        raw_size,
        raw_offset: 0,
        folder_name: Some("Outlook MSG".to_string()),
        folder_category: "inbox".to_string(),
        recovery_status: "normal".to_string(),
        attachments,
        warnings: Vec::new(),
        received_chain: parsed_hdr
            .as_ref()
            .map(|h| h.received_chain.clone())
            .unwrap_or_default(),
        return_path: parsed_hdr.as_ref().and_then(|h| h.return_path.clone()),
        reply_to: if !outlook.headers.reply_to.is_empty() {
            Some(outlook.headers.reply_to.clone())
        } else {
            parsed_hdr.as_ref().and_then(|h| h.reply_to.clone())
        },
        x_mailer: parsed_hdr.as_ref().and_then(|h| h.x_mailer.clone()),
        x_originating_ip: parsed_hdr.as_ref().and_then(|h| h.x_originating_ip.clone()),
        importance,
        in_reply_to: parsed_hdr.as_ref().and_then(|h| h.in_reply_to.clone()),
        references: parsed_hdr
            .as_ref()
            .map(|h| h.references.clone())
            .unwrap_or_default(),
        x_to_header: None,
        x_cc_header: None,
    });
}

/// Parse an Outlook `.msg` Compound File Binary item into one or more `RawEmail` records.
pub fn parse_msg(path: &Path) -> Result<Vec<RawEmail>, String> {
    let raw_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let outlook = Outlook::from_path(path)
        .map_err(|e| format!("Failed to parse Outlook MSG file: {:?}", e))?;
    let mut emails = Vec::new();
    convert_outlook_msg(&outlook, raw_size, &mut emails);
    Ok(emails)
}
