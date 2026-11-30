use std::fs;
use base64::Engine;
use chrono::Utc;
use serde_json::Value;
use tauri::State;

use crate::AppState;
use super::builder::generate_report_data;
use super::pdf_template::{esc_html, wrap_dossier_document, J12_LOGO_BYTES};

#[tauri::command]
pub async fn export_report_pdf(
    state: State<'_, AppState>,
    case_id: String,
    evidence_id: Option<String>,
    sections: Option<Vec<String>>,
    exhibits: Option<Vec<Value>>,
) -> Result<String, String> {
    let report_data = generate_report_data(
        state,
        serde_json::json!({
            "case_id": case_id,
            "evidence_id": evidence_id
        }),
    )
    .await?;

    let logo_b64 = base64::engine::general_purpose::STANDARD.encode(J12_LOGO_BYTES);
    let logo_uri = format!("data:image/png;base64,{}", logo_b64);

    let downloads_dir = crate::os_utils::default_downloads_dir();
    let case_title = report_data["case"]["title"].as_str().unwrap_or("Forensic_Investigation");
    let case_num = report_data["case"]["case_number"].as_str().unwrap_or("J12-001");
    let examiner = report_data["case"]["examiner_name"].as_str().unwrap_or("Assigned Investigator");
    let badge = report_data["case"]["examiner_badge"].as_str().unwrap_or("N/A");
    let agency = report_data["case"]["examiner_agency"].as_str().unwrap_or("Digital Forensics Unit");
    let target_name = report_data["case"]["target_name"].as_str().unwrap_or("—");
    let target_email = report_data["case"]["target_email"].as_str().unwrap_or("—");
    let target_org = report_data["case"]["target_organization"].as_str().unwrap_or("—");
    let generated_at = report_data["generated_at"].as_str().unwrap_or("");

    let safe_name = crate::os_utils::sanitize_filename(case_title).replace(' ', "_");
    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    let html_filename = format!("{}_J12_Dossier_{}.html", safe_name, timestamp);
    let output_path = downloads_dir.join(&html_filename);

    let enabled: Option<std::collections::HashSet<String>> =
        sections.map(|v| v.into_iter().collect());
    let has_section = |id: &str| -> bool {
        enabled
            .as_ref()
            .map(|set| set.is_empty() || set.contains(id))
            .unwrap_or(true)
    };

    let mut content_pages: Vec<(String, String)> = Vec::new();

    // Page: Case Overview, Executive Summary & Volume Telemetry
    if has_section("case_info") || has_section("exec_summary") {
        let stats = &report_data["email_stats"];
        let html = format!(
            r#"<p class="lead">{}</p>
<div class="kpi-grid">
  <div class="kpi"><span>Total Messages</span><strong>{}</strong></div>
  <div class="kpi"><span>Inbox</span><strong>{}</strong></div>
  <div class="kpi"><span>Sent</span><strong>{}</strong></div>
  <div class="kpi"><span>Deleted / Carved</span><strong>{}</strong></div>
  <div class="kpi"><span>High-Risk (&gt;40)</span><strong>{}</strong></div>
  <div class="kpi"><span>Attachments</span><strong>{}</strong></div>
</div>
<table class="table">
  <tbody>
    <tr><th>Case Title</th><td>{}</td><th>Case Number</th><td>#{}</td></tr>
    <tr><th>Investigator</th><td>{} ({})</td><th>Agency / Unit</th><td>{}</td></tr>
    <tr><th>Target Subject</th><td>{}</td><th>Target Email</th><td>{}</td></tr>
    <tr><th>Organization</th><td>{}</td><th>Temporal Span</th><td>{} &rarr; {}</td></tr>
  </tbody>
</table>"#,
            esc_html(report_data["executive_summary"].as_str().unwrap_or("")),
            stats["total"].as_i64().unwrap_or(0),
            stats["inbox"].as_i64().unwrap_or(0),
            stats["sent"].as_i64().unwrap_or(0),
            stats["deleted"].as_i64().unwrap_or(0),
            stats["high_risk"].as_i64().unwrap_or(0),
            stats["total_attachments"].as_i64().unwrap_or(0),
            esc_html(case_title),
            esc_html(case_num),
            esc_html(examiner),
            esc_html(badge),
            esc_html(agency),
            esc_html(target_name),
            esc_html(target_email),
            esc_html(target_org),
            esc_html(stats["date_from"].as_str().unwrap_or("—")),
            esc_html(stats["date_to"].as_str().unwrap_or("—")),
        );
        content_pages.push(("1. Executive Summary & Investigation Overview".to_string(), html));
    }

    // Page: Evidence Sources & Folder Structure
    if has_section("sources") || has_section("folders") {
        let ev_rows = report_data["evidence_summary"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|e| {
                format!(
                    "<tr><td><strong>{}</strong></td><td>{}</td><td>{}</td><td>{}</td><td class=\"hash\">{}</td></tr>",
                    esc_html(e["filename"].as_str().unwrap_or("")),
                    esc_html(&e["format"].as_str().unwrap_or("").to_uppercase()),
                    e["size_bytes"].as_i64().unwrap_or(0),
                    e["message_count"].as_i64().unwrap_or(0),
                    esc_html(e["sha256"].as_str().unwrap_or("")),
                )
            })
            .collect::<Vec<_>>()
            .join("");

        let folder_rows = report_data["folder_breakdown"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|f| {
                format!(
                    "<tr><td><strong>{}</strong></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    esc_html(f["folder_name"].as_str().unwrap_or("")),
                    esc_html(f["folder_category"].as_str().unwrap_or("")),
                    f["count"].as_i64().unwrap_or(0),
                    esc_html(f["date_from"].as_str().unwrap_or("—")),
                    esc_html(f["date_to"].as_str().unwrap_or("—")),
                )
            })
            .collect::<Vec<_>>()
            .join("");

        let html = format!(
            r#"<h3>Acquired Evidence Containers &amp; SHA-256 Seals</h3>
<table class="table"><thead><tr><th>Container</th><th>Format</th><th>Bytes</th><th>Messages</th><th>SHA-256 Hash</th></tr></thead><tbody>{}</tbody></table>
<h3 style="margin-top:20px;">Mailbox Folder Structure</h3>
<table class="table"><thead><tr><th>Folder</th><th>Category</th><th>Items</th><th>Earliest UTC</th><th>Latest UTC</th></tr></thead><tbody>{}</tbody></table>"#,
            ev_rows, folder_rows
        );
        content_pages.push(("2. Evidence Containers & Mailbox Hierarchy".to_string(), html));
    }

    // Page: Security Findings & BEC Threat Detections
    if has_section("findings") {
        let rows = report_data["findings"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|f| {
                let sev = f["severity"].as_str().unwrap_or("low");
                format!(
                    "<tr><td><span class=\"badge badge-{}\">{}</span></td><td><strong>{}</strong></td><td>{}</td><td>{}</td></tr>",
                    esc_html(sev),
                    esc_html(&sev.to_uppercase()),
                    esc_html(f["title"].as_str().unwrap_or("")),
                    esc_html(f["type"].as_str().unwrap_or("")),
                    esc_html(f["description"].as_str().unwrap_or("")),
                )
            })
            .collect::<Vec<_>>()
            .join("");
        let html = format!(
            r#"<table class="table"><thead><tr><th style="width:90px;">Severity</th><th>Finding</th><th style="width:120px;">Category</th><th>Forensic Details</th></tr></thead><tbody>{}</tbody></table>"#,
            if rows.is_empty() { "<tr><td colspan=\"4\">No threat findings recorded.</td></tr>".to_string() } else { rows }
        );
        content_pages.push(("3. Security Findings, Spoofing & BEC Detections".to_string(), html));
    }

    // Page: Extracted Artifacts & Correspondent Entities
    if has_section("artifacts") || has_section("target_dossier") {
        let art_rows = report_data["artifacts"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .take(40)
            .map(|a| {
                format!(
                    "<tr><td>{}</td><td><strong>{}</strong></td><td class=\"hash\">{}</td><td>{}</td></tr>",
                    esc_html(a["domain_id"].as_str().unwrap_or("")),
                    esc_html(a["title"].as_str().unwrap_or("")),
                    esc_html(a["primary_value"].as_str().unwrap_or("")),
                    esc_html(a["email_from"].as_str().unwrap_or("")),
                )
            })
            .collect::<Vec<_>>()
            .join("");

        let ent_rows = report_data["entities"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .take(25)
            .map(|en| {
                format!(
                    "<tr><td><strong>{}</strong></td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    esc_html(en["email_address"].as_str().unwrap_or("")),
                    esc_html(en["display_name"].as_str().unwrap_or("—")),
                    en["sent_count"].as_i64().unwrap_or(0),
                    en["received_count"].as_i64().unwrap_or(0),
                )
            })
            .collect::<Vec<_>>()
            .join("");

        let html = format!(
            r#"<h3>Extracted Forensic Artifacts (IOCs, URLs, IPs, Financials)</h3>
<table class="table"><thead><tr><th>Domain</th><th>Artifact</th><th>Extracted Value</th><th>Source Sender</th></tr></thead><tbody>{}</tbody></table>
<h3 style="margin-top:20px;">Key Entities &amp; Correspondents</h3>
<table class="table"><thead><tr><th>Email Address</th><th>Display Name</th><th>Sent</th><th>Received</th></tr></thead><tbody>{}</tbody></table>"#,
            if art_rows.is_empty() { "<tr><td colspan=\"4\">No extracted artifacts in scope.</td></tr>".to_string() } else { art_rows },
            if ent_rows.is_empty() { "<tr><td colspan=\"4\">No entities indexed.</td></tr>".to_string() } else { ent_rows }
        );
        content_pages.push(("4. Extracted Forensic Artifacts & Entity Intelligence".to_string(), html));
    }

    // Page: Attachments & Key Messages / Exhibits / Notes
    if has_section("attachments") || has_section("key_ledger") || has_section("exhibits") {
        let att_rows = report_data["attachments_manifest"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .take(35)
            .map(|a| {
                format!(
                    "<tr><td><strong>{}</strong></td><td>{}</td><td>{}</td><td class=\"hash\">{}</td></tr>",
                    esc_html(a["filename"].as_str().unwrap_or("")),
                    esc_html(a["mime_type"].as_str().unwrap_or("")),
                    a["size_bytes"].as_i64().unwrap_or(0),
                    esc_html(a["sha256"].as_str().unwrap_or("")),
                )
            })
            .collect::<Vec<_>>()
            .join("");

        let msg_rows = report_data["key_messages_ledger"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .take(35)
            .map(|m| {
                format!(
                    "<tr><td>{}</td><td>{}</td><td><strong>{}</strong></td><td>{}</td></tr>",
                    esc_html(&m["date_sent_utc"].as_str().unwrap_or("—").chars().take(16).collect::<String>()),
                    esc_html(m["from_addr"].as_str().unwrap_or("")),
                    esc_html(m["subject"].as_str().unwrap_or("")),
                    m["risk_score"].as_i64().unwrap_or(0),
                )
            })
            .collect::<Vec<_>>()
            .join("");

        let mut ex_block = String::new();
        if let Some(ex_list) = exhibits.as_ref().filter(|l| !l.is_empty()) {
            let ex_rows = ex_list
                .iter()
                .map(|ex| {
                    format!(
                        "<tr><td><strong>{}</strong></td><td>{}</td><td>{}</td><td>{}</td></tr>",
                        esc_html(ex["exhibit_number"].as_str().unwrap_or("")),
                        esc_html(ex["subject"].as_str().unwrap_or("")),
                        esc_html(ex["from_addr"].as_str().unwrap_or("")),
                        esc_html(ex["notes"].as_str().unwrap_or("")),
                    )
                })
                .collect::<Vec<_>>()
                .join("");
            ex_block = format!(
                r#"<h3 style="margin-top:20px;">Marked Court Exhibits</h3>
<table class="table"><thead><tr><th>Exhibit #</th><th>Subject</th><th>Sender</th><th>Notes</th></tr></thead><tbody>{}</tbody></table>"#,
                ex_rows
            );
        }

        let html = format!(
            r#"<h3>Attachments &amp; Carved File Manifest</h3>
<table class="table"><thead><tr><th>Filename</th><th>MIME Type</th><th>Size (Bytes)</th><th>SHA-256</th></tr></thead><tbody>{}</tbody></table>
<h3 style="margin-top:20px;">Evidentiary Communications Ledger</h3>
<table class="table"><thead><tr><th>Date UTC</th><th>Sender</th><th>Subject</th><th>Risk</th></tr></thead><tbody>{}</tbody></table>
{}"#,
            if att_rows.is_empty() { "<tr><td colspan=\"4\">No file attachments extracted.</td></tr>".to_string() } else { att_rows },
            if msg_rows.is_empty() { "<tr><td colspan=\"4\">No communications in scope.</td></tr>".to_string() } else { msg_rows },
            ex_block
        );
        content_pages.push(("5. Attachments Manifest, Communications Ledger & Exhibits".to_string(), html));
    }

    // Final Page: Investigator Notes, Chain of Custody & Sworn Certification
    if has_section("custody") || has_section("certification") || has_section("notes") {
        let note_rows = report_data["case_notes"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|n| {
                format!(
                    "<tr><td><strong>{}</strong></td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    esc_html(n["title"].as_str().unwrap_or("")),
                    esc_html(n["category"].as_str().unwrap_or("")),
                    esc_html(n["author"].as_str().unwrap_or("")),
                    esc_html(n["content"].as_str().unwrap_or("")),
                )
            })
            .collect::<Vec<_>>()
            .join("");

        let coc_rows = report_data["chain_of_custody"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|c| {
                format!(
                    "<tr><td>{}</td><td><strong>{}</strong></td><td>{}</td><td>{}</td></tr>",
                    esc_html(c["timestamp"].as_str().unwrap_or("")),
                    esc_html(c["action"].as_str().unwrap_or("")),
                    esc_html(c["performed_by"].as_str().unwrap_or("")),
                    esc_html(c["notes"].as_str().unwrap_or("")),
                )
            })
            .collect::<Vec<_>>()
            .join("");

        let html = format!(
            r#"<h3>Investigator Case Notes</h3>
<table class="table"><thead><tr><th>Title</th><th>Category</th><th>Investigator</th><th>Notes</th></tr></thead><tbody>{}</tbody></table>
<h3 style="margin-top:20px;">Cryptographic Chain of Custody</h3>
<table class="table"><thead><tr><th>Timestamp</th><th>Action</th><th>Actor</th><th>Details</th></tr></thead><tbody>{}</tbody></table>
<div class="cert-box">
  <h3>Formal Forensic Investigator Certification</h3>
  <p>I hereby certify that this digital forensic examination was conducted in accordance with ISO/IEC 27037 and NIST SP 800-86 evidentiary standards without alteration to the original cryptographic source containers.</p>
  <div class="sig-row">
    <div><div class="sig-script">{examiner}</div><div class="sig-line"><strong>{examiner}</strong> &middot; Badge: {badge} &middot; {agency}</div></div>
    <div><div class="sig-line">Generated UTC: <strong>{generated_at}</strong></div></div>
  </div>
</div>"#,
            if note_rows.is_empty() { "<tr><td colspan=\"4\">No examiner notes recorded.</td></tr>".to_string() } else { note_rows },
            coc_rows,
            examiner = esc_html(examiner),
            badge = esc_html(badge),
            agency = esc_html(agency),
            generated_at = esc_html(generated_at),
        );
        content_pages.push(("6. Investigator Notes, Chain of Custody & Certification".to_string(), html));
    }

    let html_content = wrap_dossier_document(
        &logo_uri,
        case_title,
        case_num,
        examiner,
        badge,
        agency,
        target_name,
        target_email,
        generated_at,
        &content_pages,
    );

    fs::write(&output_path, html_content)
        .map_err(|e| format!("Failed to write HTML report: {}", e))?;

    crate::audit_logger::log_forensic_event(
        &case_id,
        "REPORTING",
        "REPORT_GENERATED",
        examiner,
        evidence_id.as_deref(),
        None,
        &format!("Generated J12 multi-page forensic dossier at \"{}\"", output_path.display()),
    );

    Ok(output_path.to_string_lossy().to_string())
}
