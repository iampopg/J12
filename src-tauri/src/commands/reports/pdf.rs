use std::fs;
use chrono::Utc;
use serde_json::Value;
use tauri::State;

use crate::AppState;
use super::builder::generate_report_data;

fn esc_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[tauri::command]
pub async fn export_report_pdf(
    state: State<'_, AppState>,
    case_id: String,
    sections: Option<Vec<String>>,
    exhibits: Option<Vec<Value>>,
) -> Result<String, String> {
    let report_data = generate_report_data(state, serde_json::json!({ "case_id": case_id })).await?;

    let downloads_dir = crate::os_utils::default_downloads_dir();
    let case_title = report_data["case"]["title"].as_str().unwrap_or("Forensic_Report");
    let safe_name = crate::os_utils::sanitize_filename(case_title).replace(' ', "_");
    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    let html_filename = format!("{}_Forensic_Report_{}.html", safe_name, timestamp);
    let output_path = downloads_dir.join(&html_filename);

    let enabled: Option<std::collections::HashSet<String>> =
        sections.map(|v| v.into_iter().collect());
    let has_section = |id: &str| -> bool {
        enabled
            .as_ref()
            .map(|set| set.is_empty() || set.contains(id))
            .unwrap_or(true)
    };

    let mut body_sections = String::new();

    if has_section("executive") || has_section("summary") {
        body_sections.push_str(&format!(
            r#"<div class="section">
    <div class="section-title">EXECUTIVE SUMMARY &amp; SCOPE</div>
    <p>{}</p>
  </div>"#,
            esc_html(report_data["executive_summary"].as_str().unwrap_or(""))
        ));
    }

    if has_section("evidence") || has_section("sources") {
        let rows = report_data["evidence_summary"]
            .as_array()
            .unwrap_or(&vec![])
            .iter()
            .map(|e| {
                format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td class=\"hash\">{}</td></tr>",
                    esc_html(e["filename"].as_str().unwrap_or("")),
                    esc_html(e["format"].as_str().unwrap_or("")),
                    e["size_bytes"].as_i64().unwrap_or(0),
                    esc_html(e["acquired_at"].as_str().unwrap_or("")),
                    esc_html(e["sha256"].as_str().unwrap_or("")),
                )
            })
            .collect::<Vec<_>>()
            .join("");

        body_sections.push_str(&format!(
            r#"<div class="section">
    <div class="section-title">EVIDENCE SOURCES &amp; INTEGRITY HASHES</div>
    <table class="table">
      <thead><tr><th>Filename</th><th>Format</th><th>Size (Bytes)</th><th>Acquired At</th><th>SHA-256 Hash</th></tr></thead>
      <tbody>{}</tbody>
    </table>
  </div>"#,
            rows
        ));
    }

    if has_section("findings") {
        let rows = report_data["findings"]
            .as_array()
            .unwrap_or(&vec![])
            .iter()
            .map(|f| {
                let sev = f["severity"].as_str().unwrap_or("low");
                let badge_class = if sev == "critical" {
                    "badge badge-critical"
                } else if sev == "high" {
                    "badge badge-high"
                } else {
                    "badge"
                };
                format!(
                    "<tr><td><span class=\"{}\">{}</span></td><td><strong>{}</strong></td><td>{}</td><td>{}</td></tr>",
                    badge_class,
                    esc_html(sev),
                    esc_html(f["title"].as_str().unwrap_or("")),
                    esc_html(f["type"].as_str().unwrap_or("")),
                    esc_html(f["description"].as_str().unwrap_or("")),
                )
            })
            .collect::<Vec<_>>()
            .join("");

        body_sections.push_str(&format!(
            r#"<div class="section">
    <div class="section-title">FORENSIC FINDINGS &amp; THREAT INTELLIGENCE</div>
    <table class="table">
      <thead><tr><th>Severity</th><th>Title</th><th>Type</th><th>Description</th></tr></thead>
      <tbody>{}</tbody>
    </table>
  </div>"#,
            rows
        ));
    }

    if let Some(ex_list) = exhibits.as_ref().filter(|l| !l.is_empty()) {
        let rows = ex_list
            .iter()
            .map(|ex| {
                format!(
                    "<tr><td><strong>{}</strong></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    esc_html(ex["exhibit_number"].as_str().unwrap_or("")),
                    esc_html(ex["subject"].as_str().unwrap_or("")),
                    esc_html(ex["from_addr"].as_str().unwrap_or("")),
                    esc_html(ex["date_sent"].as_str().unwrap_or("")),
                    esc_html(ex["notes"].as_str().unwrap_or("")),
                )
            })
            .collect::<Vec<_>>()
            .join("");

        body_sections.push_str(&format!(
            r#"<div class="section">
    <div class="section-title">MARKED EVIDENTIARY EXHIBITS</div>
    <table class="table">
      <thead><tr><th>Exhibit #</th><th>Subject</th><th>Sender</th><th>Date</th><th>Examiner Notes</th></tr></thead>
      <tbody>{}</tbody>
    </table>
  </div>"#,
            rows
        ));
    }

    if has_section("custody") {
        let rows = report_data["chain_of_custody"]
            .as_array()
            .unwrap_or(&vec![])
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

        body_sections.push_str(&format!(
            r#"<div class="section">
    <div class="section-title">CHAIN OF CUSTODY AUDIT LOG</div>
    <table class="table">
      <thead><tr><th>Timestamp</th><th>Action</th><th>Performed By</th><th>Notes</th></tr></thead>
      <tbody>{}</tbody>
    </table>
  </div>"#,
            rows
        ));
    }

    let html_content = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<title>Forensic Examination Report - {}</title>
<style>
  body {{ font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Arial, sans-serif; margin: 40px; color: #1e293b; background: #fff; line-height: 1.6; }}
  .header {{ border-bottom: 3px solid #0f172a; padding-bottom: 20px; margin-bottom: 30px; }}
  .title {{ font-size: 26px; font-weight: 800; color: #0f172a; margin: 0; }}
  .badge {{ display: inline-block; padding: 4px 8px; border-radius: 4px; font-size: 11px; font-weight: 700; text-transform: uppercase; background: #f1f5f9; color: #334155; }}
  .badge-critical {{ background: #fef2f2; color: #ef4444; border: 1px solid #f87171; }}
  .badge-high {{ background: #fff7ed; color: #f97316; border: 1px solid #fdba74; }}
  .table {{ width: 100%; border-collapse: collapse; margin-top: 15px; font-size: 13px; }}
  .table th, .table td {{ border: 1px solid #e2e8f0; padding: 8px 12px; text-align: left; vertical-align: top; }}
  .table th {{ background: #f8fafc; font-weight: 700; }}
  .section {{ margin-bottom: 35px; page-break-inside: avoid; }}
  .section-title {{ font-size: 18px; font-weight: 700; color: #1e293b; border-bottom: 1px solid #cbd5e1; padding-bottom: 6px; margin-bottom: 15px; }}
  .hash {{ font-family: monospace; font-size: 11px; color: #475569; word-break: break-all; }}
</style>
</head>
<body>
  <div class="header">
    <h1 class="title">J12 EMAIL FORENSIC EXAMINATION DOSSIER</h1>
    <div style="font-size: 14px; color: #475569; margin-top: 6px;">
      Case: <strong>{}</strong> | Case #: <strong>{}</strong> | Examiner: <strong>{}</strong> | Generated: <strong>{}</strong>
    </div>
  </div>
  {}
</body>
</html>"#,
        esc_html(case_title),
        esc_html(report_data["case"]["title"].as_str().unwrap_or("")),
        esc_html(report_data["case"]["case_number"].as_str().unwrap_or("N/A")),
        esc_html(report_data["case"]["examiner_name"].as_str().unwrap_or("Examiner")),
        esc_html(report_data["generated_at"].as_str().unwrap_or("")),
        body_sections,
    );

    fs::write(&output_path, html_content)
        .map_err(|e| format!("Failed to write HTML report: {}", e))?;

    crate::audit_logger::log_forensic_event(
        &case_id,
        "REPORTING",
        "REPORT_GENERATED",
        "Examiner",
        None,
        None,
        &format!(
            "Generated HTML forensic examination dossier at \"{}\"",
            output_path.display()
        ),
    );

    Ok(output_path.to_string_lossy().to_string())
}
