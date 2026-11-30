use super::types::RawAttachment;

/// Parse multipart MIME body into text, html, and attachments
pub fn parse_multipart(body: &str, boundary: &str) -> (Option<String>, Option<String>, Vec<RawAttachment>) {
    let mut text_parts = Vec::new();
    let mut html_parts = Vec::new();
    let mut attachments = Vec::new();
    
    let delimiter = format!("--{}", boundary);
    let parts: Vec<&str> = body.split(&delimiter).collect();
    
    // Skip index 0 (MIME preamble before the first --boundary)
    for part in parts.iter().skip(1) {
        let part = part.trim_start_matches("\r\n").trim_start_matches("\n");
        if part.is_empty() || part.starts_with("--") {
            continue;
        }
        
        let (header_section, body_content) = if let Some(idx) = part.find("\r\n\r\n") {
            (&part[..idx], &part[idx+4..])
        } else if let Some(idx) = part.find("\n\n") {
            (&part[..idx], &part[idx+2..])
        } else {
            continue;
        };

        // Unfold folded header lines
        let mut unfolded: Vec<String> = Vec::new();
        for line in header_section.lines() {
            if (line.starts_with(' ') || line.starts_with('\t')) && !unfolded.is_empty() {
                let last = unfolded.last_mut().unwrap();
                last.push(' ');
                last.push_str(line.trim());
            } else if !line.trim().is_empty() {
                unfolded.push(line.trim().to_string());
            }
        }
        
        let mut part_content_type = String::new();
        let mut raw_content_type = String::new();
        let mut part_encoding = String::new();
        let mut part_filename = None;
        let mut part_name = None;
        let mut is_inline = false;
        let mut is_explicit_attachment = false;
        
        for line in &unfolded {
            if let Some((key, value)) = line.split_once(':') {
                let key = key.trim().to_lowercase();
                let value = value.trim();
                match key.as_str() {
                    "content-type" => {
                        raw_content_type = value.to_string();
                        part_content_type = value.split(';').next().unwrap_or(value).trim().to_lowercase();
                        if let Some(n) = extract_param_value(value, "name").or_else(|| extract_param_value(value, "name*")) {
                            part_name = Some(decode_mime_word(&clean_rfc2231_param(&n)));
                        }
                    }
                    "content-transfer-encoding" => part_encoding = value.to_lowercase(),
                    "content-disposition" => {
                        let disp_lower = value.to_lowercase();
                        if disp_lower.contains("inline") {
                            is_inline = true;
                        }
                        if disp_lower.contains("attachment") {
                            is_explicit_attachment = true;
                        }
                        if let Some(f) = extract_param_value(value, "filename").or_else(|| extract_param_value(value, "filename*")) {
                            part_filename = Some(decode_mime_word(&clean_rfc2231_param(&f)));
                        }
                    }
                    _ => {}
                }
            }
        }
        
        let decoded = if part_encoding.contains("base64") {
            base64_decode(body_content.trim())
        } else if part_encoding.contains("quoted-printable") {
            qp_decode(body_content)
        } else {
            body_content.as_bytes().to_vec()
        };

        let has_explicit_name = part_filename.is_some() || part_name.is_some();
        
        if part_content_type.starts_with("multipart/") {
            let inner_boundary = extract_boundary(&raw_content_type)
                .or_else(|| extract_boundary(&part_content_type));
            if let Some(inner) = inner_boundary {
                let (t, h, a) = parse_multipart(body_content, &inner);
                if let Some(t) = t { text_parts.push(t); }
                if let Some(h) = h { html_parts.push(h); }
                attachments.extend(a);
            }
        } else if (part_content_type.is_empty() || part_content_type.starts_with("text/plain") || part_content_type == "text/enriched")
            && !has_explicit_name
            && !is_explicit_attachment
        {
            let txt = String::from_utf8_lossy(&decoded).to_string();
            if !txt.trim().is_empty() {
                text_parts.push(txt);
            }
        } else if (part_content_type.starts_with("text/html") || part_content_type == "text/watch-html")
            && !has_explicit_name
            && !is_explicit_attachment
        {
            let html = String::from_utf8_lossy(&decoded).to_string();
            if !html.trim().is_empty() {
                html_parts.push(html);
            }
        } else if part_content_type == "text/x-amp-html" && !has_explicit_name && !is_explicit_attachment {
            // Skip duplicate Gmail AMP alternative body part so it is never saved as attachment.bin
            continue;
        } else if part_content_type.starts_with("image/") || part_content_type.starts_with("application/") 
               || part_content_type.starts_with("audio/") || part_content_type.starts_with("video/")
               || part_content_type.starts_with("message/") || part_content_type == "text/calendar"
               || has_explicit_name || is_explicit_attachment {
            if decoded.is_empty() && !has_explicit_name {
                continue;
            }
            let filename = part_filename.or(part_name).or_else(|| {
                let ext = infer_extension(&part_content_type, &decoded);
                let prefix = if is_inline && part_content_type.starts_with("image/") {
                    "inline_image"
                } else if part_content_type == "text/calendar" {
                    "invite"
                } else if part_content_type == "message/rfc822" {
                    "forwarded_message"
                } else {
                    "attachment"
                };
                Some(format!("{}_{}.{}", prefix, attachments.len() + 1, ext))
            });
            
            attachments.push(RawAttachment {
                filename,
                content_type: part_content_type,
                data: decoded,
                is_inline,
            });
        }
    }
    
    (
        if text_parts.is_empty() { None } else { Some(text_parts.join("\n")) },
        if html_parts.is_empty() { None } else { Some(html_parts.join("\n")) },
        attachments,
    )
}

pub fn base64_decode(input: &str) -> Vec<u8> {
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    match base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &cleaned) {
        Ok(data) => data,
        Err(_) => cleaned.as_bytes().to_vec(),
    }
}

#[inline]
fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn qp_decode(input: &str) -> Vec<u8> {
    let mut result = Vec::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    let len = bytes.len();

    while i < len {
        if bytes[i] == b'=' {
            if i + 2 < len && bytes[i + 1] == b'\r' && bytes[i + 2] == b'\n' {
                // Soft line break =\r\n
                i += 3;
                continue;
            } else if i + 1 < len && (bytes[i + 1] == b'\n' || bytes[i + 1] == b'\r') {
                // Soft line break =\n or =\r
                i += 2;
                continue;
            } else if i + 2 < len {
                let h1 = bytes[i + 1];
                let h2 = bytes[i + 2];
                if let (Some(d1), Some(d2)) = (hex_val(h1), hex_val(h2)) {
                    result.push((d1 << 4) | d2);
                    i += 3;
                    continue;
                }
            }
            // If not a valid hex or soft line break, keep the '='
            result.push(b'=');
            i += 1;
        } else {
            result.push(bytes[i]);
            i += 1;
        }
    }

    result
}

pub fn qp_decode_str(input: &str) -> String {
    let bytes = qp_decode(input);
    String::from_utf8_lossy(&bytes).to_string()
}

pub fn decode_mime_word(s: &str) -> String {
    let mut result = String::new();
    let mut remaining = s;
    
    while let Some(start) = remaining.find("=?") {
        result.push_str(&remaining[..start]);
        
        if let Some(end) = remaining[start..].find("?=") {
            let encoded = &remaining[start..start + end + 2];
            let decoded = decode_single_mime_word(encoded);
            result.push_str(&decoded);
            remaining = &remaining[start + end + 2..];
        } else {
            break;
        }
    }
    result.push_str(remaining);
    result.trim().to_string()
}

pub fn decode_single_mime_word(s: &str) -> String {
    let s = s.trim_start_matches("=?").trim_end_matches("?=");
    let parts: Vec<&str> = s.split('?').collect();
    if parts.len() != 3 { return s.to_string(); }
    
    let _charset = parts[0];
    let encoding = parts[1].to_uppercase();
    let text = parts[2];
    
    if encoding == "B" {
        let cleaned: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        match base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &cleaned) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).to_string(),
            Err(_) => text.to_string(),
        }
    } else if encoding == "Q" {
        let bytes = qp_decode(text);
        String::from_utf8_lossy(&bytes).to_string()
    } else {
        text.to_string()
    }
}

pub fn extract_param_value(header: &str, param_name: &str) -> Option<String> {
    let lower = header.to_lowercase();
    let needle = format!("{}=", param_name.to_lowercase());
    if let Some(idx) = lower.find(&needle) {
        let rest = &header[idx + needle.len()..];
        let trimmed = rest.trim_start();
        if trimmed.starts_with('"') {
            if let Some(end) = trimmed[1..].find('"') {
                return Some(trimmed[1..=end].to_string());
            }
        } else if trimmed.starts_with('\'') {
            if let Some(end) = trimmed[1..].find('\'') {
                return Some(trimmed[1..=end].to_string());
            }
        } else {
            let val = trimmed.split(|c: char| c == ';' || c == '\r' || c == '\n' || c.is_whitespace()).next().unwrap_or("").trim();
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

pub fn extract_boundary(content_type: &str) -> Option<String> {
    extract_param_value(content_type, "boundary")
}

pub fn clean_rfc2231_param(s: &str) -> String {
    let s = s.trim();
    if let Some(idx) = s.find("''") {
        let encoded = &s[idx + 2..];
        percent_decode_str(encoded)
    } else {
        s.to_string()
    }
}

fn percent_decode_str(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h1), Some(h2)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h1 << 4) | h2);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn infer_extension(mime_type: &str, data: &[u8]) -> &'static str {
    match mime_type {
        "image/jpeg" | "image/jpg" => return "jpg",
        "image/png" => return "png",
        "image/gif" => return "gif",
        "image/webp" => return "webp",
        "image/svg+xml" => return "svg",
        "application/pdf" => return "pdf",
        "application/zip" | "application/x-zip-compressed" => return "zip",
        "application/msword" => return "doc",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => return "docx",
        "application/vnd.ms-excel" => return "xls",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => return "xlsx",
        "application/pgp-signature" => return "asc",
        "application/pkcs7-signature" => return "p7s",
        "text/calendar" => return "ics",
        "message/rfc822" => return "eml",
        "message/delivery-status" => return "txt",
        _ => {}
    }
    if data.starts_with(b"%PDF") {
        "pdf"
    } else if data.starts_with(&[0x89, b'P', b'N', b'G']) {
        "png"
    } else if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "jpg"
    } else if data.starts_with(b"GIF8") {
        "gif"
    } else if data.starts_with(b"PK\x03\x04") {
        "zip"
    } else {
        "bin"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inline_body_parts_are_not_saved_as_attachment_bin() {
        let raw = "This is a MIME preamble\r\n\r\nPreamble text\r\n--BND\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Disposition: inline\r\n\r\nHello plain body\r\n--BND\r\nContent-Type: text/html; charset=utf-8\r\nContent-Disposition: inline\r\n\r\n<p>Hello HTML</p>\r\n--BND\r\nContent-Type: text/x-amp-html; charset=utf-8\r\n\r\n<p>AMP duplicate</p>\r\n--BND--\r\n";
        let (txt, html, atts) = parse_multipart(raw, "BND");
        assert!(txt.unwrap_or_default().contains("Hello plain body"));
        assert!(html.unwrap_or_default().contains("<p>Hello HTML</p>"));
        assert_eq!(atts.len(), 0);
    }
}
