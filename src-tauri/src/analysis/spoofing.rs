use super::lookalike::is_lookalike_domain;
use super::types::{AuthResults, SpoofingFinding};

/// Detect spoofing attempts from email data
pub fn detect_spoofing(
    from_addr: &str,
    from_display: Option<&str>,
    headers_raw: &str,
    auth_results: &AuthResults,
) -> Vec<SpoofingFinding> {
    let mut findings = Vec::new();
    
    let from_domain = extract_domain(from_addr);
    
    // 1. Display name spoofing
    if let Some(display) = from_display {
        let display_trimmed = display.trim();
        // Ignore display names that are JSON arrays or raw message IDs
        let is_raw_id = display_trimmed.starts_with('[') || display_trimmed.starts_with('{') 
            || (display_trimmed.contains('@') && !display_trimmed.contains(' '))
            || display_trimmed.contains("000000000000");

        if !is_raw_id {
            let display_lower = display_trimmed.to_lowercase();
            if let Some(spoofed_email) = extract_email_from_display_name(&display_lower) {
                let spoofed_domain = extract_domain(&spoofed_email);
                if spoofed_domain != from_domain && !from_domain.is_empty() && !spoofed_domain.is_empty() {
                    findings.push(SpoofingFinding {
                        finding_type: "display_name_spoofing".to_string(),
                        severity: "high".to_string(),
                        confidence: "high".to_string(),
                        title: "Display name contains different email domain".to_string(),
                        description: format!(
                            "Display name '{}' contains email '{}' but actual sender is '{}'",
                            display, spoofed_email, from_addr
                        ),
                        indicator: format!("{} vs {}", spoofed_domain, from_domain),
                    });
                }
            }
            
            let brands: [(&str, &[&str]); 10] = [
                ("paypal", &["paypal.com", "paypal.co.uk"]),
                ("apple", &["apple.com", "icloud.com", "me.com", "mac.com"]),
                ("microsoft", &["microsoft.com", "outlook.com", "hotmail.com", "live.com", "msn.com"]),
                ("google", &["google.com", "gmail.com", "googlemail.com"]),
                ("amazon", &["amazon.com", "amazon.co.uk", "amazon.de", "amazonaws.com"]),
                ("netflix", &["netflix.com"]),
                ("wells fargo", &["wellsfargo.com"]),
                ("chase", &["chase.com", "jpmorgan.com", "jpmorganchase.com"]),
                ("bank of america", &["bankofamerica.com", "bofa.com"]),
                ("citibank", &["citi.com", "citibank.com"]),
            ];
            
            for (brand, canonical_domains) in &brands {
                let brand_clean = brand.replace([' ', '-', '_'], "");
                let domain_clean = from_domain.replace(['-', '_'], "");
                
                // Match whole word or bounded brand name in display name
                let has_brand = display_lower.split(|c: char| !c.is_alphanumeric()).any(|w| w == *brand);
                
                if has_brand {
                    let is_legit_brand_domain = canonical_domains.iter().any(|&cd| {
                        from_domain.ends_with(cd) || from_domain == cd || domain_clean.contains(&brand_clean)
                    });

                    if !is_legit_brand_domain && !from_domain.is_empty() {
                        findings.push(SpoofingFinding {
                            finding_type: "brand_impersonation".to_string(),
                            severity: "critical".to_string(),
                            confidence: "high".to_string(),
                            title: format!("Possible {} brand impersonation", brand),
                            description: format!(
                                "Display name '{}' contains brand '{}' but sender domain is '{}'",
                                display, brand, from_domain
                            ),
                            indicator: format!("{} in display name, not in domain {}", brand, from_domain),
                        });
                    }
                }
            }
        }
    }
    
    // 2. From/Return-Path mismatch
    if let Some(return_path_domain) = extract_return_path_domain(headers_raw) {
        if return_path_domain != from_domain {
            findings.push(SpoofingFinding {
                finding_type: "return_path_mismatch".to_string(),
                severity: "medium".to_string(),
                confidence: "high".to_string(),
                title: "Return-Path domain differs from From domain".to_string(),
                description: format!(
                    "From: {} (domain: {}), Return-Path: {}",
                    from_addr, from_domain, return_path_domain
                ),
                indicator: format!("{} vs {}", from_domain, return_path_domain),
            });
        }
    }
    
    // 3. Reply-To mismatch
    if let Some(reply_to_domain) = extract_reply_to_domain(headers_raw) {
        if reply_to_domain != from_domain {
            findings.push(SpoofingFinding {
                finding_type: "reply_to_mismatch".to_string(),
                severity: "medium".to_string(),
                confidence: "high".to_string(),
                title: "Reply-To domain differs from From domain".to_string(),
                description: format!(
                    "From: {} (domain: {}), Reply-To: {}",
                    from_addr, from_domain, reply_to_domain
                ),
                indicator: format!("{} vs {}", from_domain, reply_to_domain),
            });
        }
    }
    
    // 4. Message-ID domain anomaly
    if let Some(msg_id_domain) = extract_message_id_domain(headers_raw) {
        if msg_id_domain != from_domain {
            findings.push(SpoofingFinding {
                finding_type: "message_id_anomaly".to_string(),
                severity: "low".to_string(),
                confidence: "medium".to_string(),
                title: "Message-ID domain differs from From domain".to_string(),
                description: format!(
                    "From: {} (domain: {}), Message-ID domain: {}",
                    from_addr, from_domain, msg_id_domain
                ),
                indicator: format!("{} vs {}", from_domain, msg_id_domain),
            });
        }
    }
    
    // 5. Homoglyph/punycode detection
    if is_homoglyph_domain(&from_domain) || from_domain.starts_with("xn--") {
        findings.push(SpoofingFinding {
            finding_type: "homoglyph_domain".to_string(),
            severity: "critical".to_string(),
            confidence: "high".to_string(),
            title: "Possible homoglyph/punycode domain attack".to_string(),
            description: format!(
                "Domain '{}' may be using visual confusable characters to impersonate another domain",
                from_domain
            ),
            indicator: from_domain.clone(),
        });
    }
    
    // 6. Auth failure findings
    if auth_results.spf.result == "fail" {
        findings.push(SpoofingFinding {
            finding_type: "spf_failure".to_string(),
            severity: "high".to_string(),
            confidence: "high".to_string(),
            title: "SPF authentication failed".to_string(),
            description: "The sending server is not authorized to send email for this domain".to_string(),
            indicator: format!("SPF fail for {}", from_domain),
        });
    }
    
    if auth_results.dkim.iter().any(|d| d.result == "fail") {
        findings.push(SpoofingFinding {
            finding_type: "dkim_failure".to_string(),
            severity: "high".to_string(),
            confidence: "high".to_string(),
            title: "DKIM signature verification failed".to_string(),
            description: "The message's DKIM signature could not be verified".to_string(),
            indicator: "DKIM fail".to_string(),
        });
    }
    
    if auth_results.dmarc.result == "fail" {
        findings.push(SpoofingFinding {
            finding_type: "dmarc_failure".to_string(),
            severity: "critical".to_string(),
            confidence: "high".to_string(),
            title: "DMARC authentication failed".to_string(),
            description: "Both SPF and DKIM failed alignment checks".to_string(),
            indicator: format!("DMARC fail for {}", from_domain),
        });
    }
    
    findings
}

/// Detect deep content threats including BEC wire fraud, lookalike domains, reply-to hijacks, and forwarding rules
#[allow(dead_code)]
pub fn detect_content_threats(
    from_addr: &str,
    from_display: Option<&str>,
    subject: Option<&str>,
    body_text: Option<&str>,
) -> Vec<SpoofingFinding> {
    detect_bec_and_content_threats(from_addr, from_display, subject, body_text, "", None)
}

/// Full DFIR BEC, lookalike-domain, thread-hijack, and content-threat analyzer
pub fn detect_bec_and_content_threats(
    from_addr: &str,
    from_display: Option<&str>,
    subject: Option<&str>,
    body_text: Option<&str>,
    headers_raw: &str,
    protected_domain: Option<&str>,
) -> Vec<SpoofingFinding> {
    let mut findings = Vec::new();
    let subj = subject.unwrap_or("").to_lowercase();
    let body = body_text.unwrap_or("").to_lowercase();
    let full_content = format!("{} {}", subj, body);

    let from_domain = extract_domain(from_addr).to_lowercase();
    let display_str = from_display.unwrap_or("").to_lowercase();

    // 1. Cousin / Lookalike Domain Detection against protected corporate domain
    if let Some(corp_dom) = protected_domain.map(|d| d.trim().to_lowercase()).filter(|d| !d.is_empty()) {
        if !from_domain.is_empty() && from_domain != corp_dom && is_lookalike_domain(&from_domain, &corp_dom) {
            findings.push(SpoofingFinding {
                finding_type: "lookalike_domain".to_string(),
                severity: "critical".to_string(),
                confidence: "high".to_string(),
                title: format!("BEC Lookalike / Cousin Domain: '{}' vs '{}'", from_domain, corp_dom),
                description: format!(
                    "Sender domain '{}' closely mimics primary organization domain '{}' (typosquatting / visual confusable substitution — often passes SPF/DKIM).",
                    from_domain, corp_dom
                ),
                indicator: format!("{} ~ {}", from_domain, corp_dom),
            });
        }
    }

    let wire_triggers = [
        "wire transfer", "updated bank details", "new bank account", "swift code",
        "routing number", "ach transfer", "direct deposit change", "urgent payment",
        "invoice overdue wire", "settlement fund payment", "remittance instruction",
        "fund transfer instruction", "account verification for wire", "change of bank",
        "updated payment instructions", "iban"
    ];
    let urgency_triggers = [
        "urgent", "immediately", "asap", "confidential", "before end of day",
        "do not call", "strictly private", "keep this between us", "wire today",
        "wire promptly", "in a meeting", "email only"
    ];

    let has_wire = wire_triggers.iter().any(|&w| full_content.contains(w));
    let has_urgency = urgency_triggers.iter().any(|&u| full_content.contains(u));

    if has_wire {
        let severity = if has_urgency { "critical" } else { "high" };
        let matched_trigger = wire_triggers.iter().find(|&&w| full_content.contains(w)).unwrap_or(&"wire transfer");
        findings.push(SpoofingFinding {
            finding_type: "bec_wire_fraud".to_string(),
            severity: severity.to_string(),
            confidence: "high".to_string(),
            title: format!("BEC / Wire & Bank Change Request: '{}'", matched_trigger),
            description: format!(
                "Financial payment redirection pattern detected ('{}'). Urgency / secrecy language: {}",
                matched_trigger, if has_urgency { "HIGH (Immediate/secretive action demanded)" } else { "Standard" }
            ),
            indicator: format!("wire_trigger: {}", matched_trigger),
        });
    }

    // 2. Reply-To Hijack combined with Financial / Invoice Lure
    if let Some(reply_to_dom) = extract_reply_to_domain(headers_raw) {
        let fin_words = ["invoice", "payment", "wire", "bank", "ach", "remittance", "overdue", "statement", "po #"];
        if reply_to_dom != from_domain && !from_domain.is_empty() && fin_words.iter().any(|&w| full_content.contains(w)) {
            findings.push(SpoofingFinding {
                finding_type: "bec_reply_to_hijack".to_string(),
                severity: "critical".to_string(),
                confidence: "high".to_string(),
                title: format!("BEC Reply-To Payment Hijack ({} -> {})", from_domain, reply_to_dom),
                description: format!(
                    "Financial/invoice email claims to be from '{}' but redirects replies to '{}' — classic BEC vendor thread hijacking.",
                    from_addr, reply_to_dom
                ),
                indicator: format!("Reply-To {} != From {}", reply_to_dom, from_domain),
            });
        }
    }

    // 3. Auto-Forwarding / Inbox Rule Exfiltration Indicators
    let hdr_lower = headers_raw.to_lowercase();
    if hdr_lower.contains("x-ms-exchange-inbox-rules-loop:")
        || hdr_lower.contains("x-forwarded-to:")
        || hdr_lower.contains("x-gm-original-to:")
    {
        findings.push(SpoofingFinding {
            finding_type: "bec_autoforward_rule".to_string(),
            severity: "high".to_string(),
            confidence: "medium".to_string(),
            title: "Automated Inbox Forwarding / Rule Header Detected".to_string(),
            description: "Transport headers indicate automated mailbox rule forwarding, frequently abused in BEC compromises to monitor threads silently.".to_string(),
            indicator: "auto_forward_header".to_string(),
        });
    }

    let giftcard_triggers = [
        "apple gift card", "itunes gift card", "google play card", "steam card", 
        "buy gift cards", "need you to run an errand", "discreet task for me"
    ];
    if let Some(&gc) = giftcard_triggers.iter().find(|&&g| full_content.contains(g)) {
        findings.push(SpoofingFinding {
            finding_type: "gift_card_fraud".to_string(),
            severity: "high".to_string(),
            confidence: "high".to_string(),
            title: format!("Gift Card Scam Pattern: '{}'", gc),
            description: format!("Message requests gift card purchasing or non-standard executive procurement ('{}')", gc),
            indicator: format!("gift_card: {}", gc),
        });
    }

    let cred_triggers = [
        "verify your account", "password reset requested", "mailbox size exceeded", 
        "account suspended", "mfa reset required", "login attempt blocked", 
        "update your credentials", "microsoft 365 security notice", "re-authenticate now",
        "verify banking details", "unlock your account"
    ];
    if let Some(&lure) = cred_triggers.iter().find(|&&c| full_content.contains(c)) {
        findings.push(SpoofingFinding {
            finding_type: "credential_phishing".to_string(),
            severity: "high".to_string(),
            confidence: "high".to_string(),
            title: format!("Credential Phishing Lure: '{}'", lure),
            description: format!("Phishing pattern detected attempting to harvest credentials or manipulate authentication ('{}')", lure),
            indicator: format!("phishing_lure: {}", lure),
        });
    }

    let legal_triggers = [
        "attorney-client privilege", "privileged and confidential", "strictly confidential", 
        "trade secret", "internal use only", "non-disclosure agreement", "material non-public"
    ];
    if let Some(&legal) = legal_triggers.iter().find(|&&l| full_content.contains(l)) {
        findings.push(SpoofingFinding {
            finding_type: "confidential_exfiltration".to_string(),
            severity: "medium".to_string(),
            confidence: "high".to_string(),
            title: format!("Privileged / Confidential Information: '{}'", legal),
            description: format!("Message contains legal privilege or corporate confidentiality notice ('{}')", legal),
            indicator: format!("confidential_marker: {}", legal),
        });
    }

    let free_webmail = ["gmail.com", "yahoo.com", "hotmail.com", "outlook.com", "aol.com", "icloud.com", "protonmail.com"];
    let vip_titles = ["ceo", "cfo", "chief executive", "president", "managing director", "general counsel", "vp", "vice president"];
    let is_webmail = free_webmail.iter().any(|&d| from_domain.contains(d));
    let has_vip_title = vip_titles.iter().any(|&v| display_str.contains(v));

    if is_webmail && has_vip_title {
        findings.push(SpoofingFinding {
            finding_type: "executive_impersonation".to_string(),
            severity: "critical".to_string(),
            confidence: "high".to_string(),
            title: "Executive Impersonation via Public Webmail Domain".to_string(),
            description: format!(
                "Display name '{}' claims executive rank but sender domain is public webmail ('{}')",
                from_display.unwrap_or(""), from_domain
            ),
            indicator: format!("{} on {}", display_str, from_domain),
        });
    }

    findings
}

pub fn extract_domain(email: &str) -> String {
    email.split('@').nth(1)
        .map(|d| d.trim_matches('>').trim().to_lowercase())
        .unwrap_or_default()
}

fn extract_email_from_display_name(display: &str) -> Option<String> {
    display.find('<').and_then(|start| {
        display[start..].find('>').map(|end| display[start + 1..start + end].to_string())
    })
}

fn extract_return_path_domain(headers_raw: &str) -> Option<String> {
    headers_raw.lines()
        .find(|l| l.to_lowercase().starts_with("return-path:"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim())
        .and_then(|v| {
            let email = v.trim_matches(|c| c == '<' || c == '>');
            if email.is_empty() {
                None
            } else {
                Some(extract_domain(email))
            }
        })
}

fn extract_reply_to_domain(headers_raw: &str) -> Option<String> {
    headers_raw.lines()
        .find(|l| l.to_lowercase().starts_with("reply-to:"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim())
        .and_then(|v| {
            extract_email_from_display_name(v)
                .or_else(|| {
                    let cleaned = v.trim_matches(|c| c == '<' || c == '>');
                    if cleaned.contains('@') {
                        Some(cleaned.to_string())
                    } else {
                        None
                    }
                })
        })
        .map(|e| extract_domain(&e))
}

fn extract_message_id_domain(headers_raw: &str) -> Option<String> {
    let domain = headers_raw.lines()
        .find(|l| l.to_lowercase().starts_with("message-id:"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim())
        .and_then(|v| {
            v.split('@').nth(1)
                .map(|d| d.trim_matches('>').to_lowercase())
        })?;
    
    if !domain.contains('.') {
        return None;
    }
    
    let internal_names = ["localhost", "mail", "mx", "smtp", "exchange", "domino"];
    if internal_names.contains(&domain.as_str()) {
        return None;
    }
    
    Some(domain)
}

fn is_homoglyph_domain(domain: &str) -> bool {
    if domain.starts_with("xn--") || domain.contains(".xn--") {
        return true;
    }
    
    let has_latin = domain.chars().any(|c| c.is_ascii_alphabetic());
    let has_cyrillic = domain.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c));
    let has_greek = domain.chars().any(|c| ('\u{0370}'..='\u{03FF}').contains(&c));
    
    (has_latin && has_cyrillic) || (has_latin && has_greek)
}
