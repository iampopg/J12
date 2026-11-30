//! Cross-platform pure-Rust Outlook PST, OST, MSG, and Apple Mail EMLX parsers.

use std::fs;
use std::path::Path;

use crate::parser::RawEmail;

pub mod client_formats;
pub mod msg_reader;
pub mod pst_props;
pub mod pst_reader;
pub mod sqlite_mail;

pub use client_formats::parse_olk_message;
pub use msg_reader::parse_msg;
pub use sqlite_mail::parse_sqlite_mail_store;

/// PST/OST parser supporting both Unicode (Outlook 2003–2024+) and ANSI (Outlook 97–2002) stores.
pub struct PstParser;

impl PstParser {
    /// Parse a PST or OST container and return all discovered emails across all folders.
    pub fn parse(path: &Path) -> Result<Vec<RawEmail>, String> {
        pst_reader::parse_pst_or_ost(path)
    }
}

/// Map a folder path or name to J12's normalized forensic folder taxonomy and recovery status.
pub fn classify_folder(folder_path: &str) -> (String, String) {
    let lower = folder_path.to_lowercase();
    if lower.contains("deleted")
        || lower.contains("trash")
        || lower.contains("wastebasket")
        || lower.contains("recoverable")
        || lower.contains("deletions")
        || lower.contains("purges")
        || lower.contains("bin")
    {
        ("soft_deleted".to_string(), "soft_deleted".to_string())
    } else if lower.contains("sent") || lower.contains("outbox") {
        ("sent".to_string(), "normal".to_string())
    } else if lower.contains("draft") {
        ("drafts".to_string(), "normal".to_string())
    } else if lower.contains("junk") || lower.contains("spam") || lower.contains("bulk") {
        ("spam".to_string(), "normal".to_string())
    } else if lower.contains("inbox") {
        ("inbox".to_string(), "normal".to_string())
    } else if lower.contains("important") || lower.contains("starred") {
        ("important".to_string(), "normal".to_string())
    } else {
        ("other".to_string(), "normal".to_string())
    }
}

/// Parse Apple Mail `.emlx` file (byte-count header + RFC 5322 message + trailing Apple plist).
pub fn parse_emlx(path: &Path) -> Result<Vec<RawEmail>, String> {
    let data = fs::read(path).map_err(|e| format!("Failed to read EMLX file: {}", e))?;
    let text = String::from_utf8_lossy(&data);

    // Standard .emlx begins with a decimal byte length on the first line
    let rfc_slice: &str = if let Some(newline_pos) = text.find('\n') {
        let first_line = text[..newline_pos].trim();
        if let Ok(byte_len) = first_line.parse::<usize>() {
            let start = newline_pos + 1;
            let rest = &text[start..];
            let end = rest
                .find("<?xml")
                .or_else(|| rest.find("<!DOCTYPE plist"))
                .unwrap_or_else(|| rest.len().min(byte_len));
            &rest[..end.min(rest.len())]
        } else {
            text.as_ref()
        }
    } else {
        text.as_ref()
    };

    let mut email =
        crate::parser::eml::parse_rfc5322(rfc_slice, 0, data.len() as u64)?;

    // Check trailing plist for Apple Mail deleted flag if present
    if text.contains("<key>flags</key>") {
        if let Some(fpos) = text.find("<key>flags</key>") {
            let snippet = &text[fpos..text.len().min(fpos + 120)];
            if let Some(istart) = snippet.find("<integer>") {
                if let Some(iend) = snippet[istart + 9..].find("</integer>") {
                    if let Ok(flags_val) = snippet[istart + 9..istart + 9 + iend].trim().parse::<u64>() {
                        // Bit 1 (value 2) in Apple Mail .emlx flags indicates deleted
                        if (flags_val & 2) != 0 {
                            email.folder_category = "soft_deleted".to_string();
                            email.recovery_status = "soft_deleted".to_string();
                        }
                    }
                }
            }
        }
    }

    if email.folder_name.is_none() {
        email.folder_name = Some("Apple Mail".to_string());
    }

    Ok(vec![email])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_folder_taxonomy() {
        assert_eq!(
            classify_folder("Top of Personal Folders/Deleted Items"),
            ("soft_deleted".to_string(), "soft_deleted".to_string())
        );
        assert_eq!(
            classify_folder("Recoverable Items/Deletions"),
            ("soft_deleted".to_string(), "soft_deleted".to_string())
        );
        assert_eq!(
            classify_folder("Sent Items"),
            ("sent".to_string(), "normal".to_string())
        );
        assert_eq!(
            classify_folder("Inbox"),
            ("inbox".to_string(), "normal".to_string())
        );
    }
}
