//! HTML/Print pagination shell and embedded J12 logo helpers for exported reports.

pub const J12_LOGO_BYTES: &[u8] = include_bytes!("../../../icons/128x128.png");

pub fn esc_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn render_page(
    logo_uri: &str,
    case_num: &str,
    case_title: &str,
    page_num: usize,
    total_pages: usize,
    heading: &str,
    inner_html: &str,
) -> String {
    format!(
        r#"<section class="dossier-page">
  <header class="page-header">
    <div class="ph-brand">
      <img src="{logo_uri}" alt="J12" class="ph-logo" />
      <div>
        <div class="ph-suite">J12 FORENSIC SUITE</div>
        <div class="ph-sub">OFFICIAL DIGITAL INVESTIGATION REPORT</div>
      </div>
    </div>
    <div class="ph-meta">
      <div><strong>Case #{case_num}</strong> &mdash; {case_title}</div>
      <div>Page {page_num} of {total_pages}</div>
    </div>
  </header>
  <main class="page-body">
    <h2 class="section-title">{heading}</h2>
    {inner_html}
  </main>
  <footer class="page-footer">
    <div class="pf-left">
      <img src="{logo_uri}" alt="J12" class="pf-logo" />
      <span>J12 Email Forensic Suite v0.2.1 &middot; SHA-256 / ISO/IEC 27037 Evidentiary Record</span>
    </div>
    <div>CONFIDENTIAL &middot; Page {page_num} of {total_pages}</div>
  </footer>
</section>"#,
        logo_uri = logo_uri,
        case_num = esc_html(case_num),
        case_title = esc_html(case_title),
        page_num = page_num,
        total_pages = total_pages,
        heading = esc_html(heading),
        inner_html = inner_html,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn wrap_dossier_document(
    logo_uri: &str,
    case_title: &str,
    case_num: &str,
    examiner: &str,
    badge: &str,
    agency: &str,
    target_name: &str,
    target_email: &str,
    generated_at: &str,
    content_pages: &[(String, String)],
) -> String {
    let total_pages = 1 + content_pages.len();
    let toc_items = content_pages
        .iter()
        .enumerate()
        .map(|(idx, (title, _))| format!("<li><span>{}</span><span>Page {}</span></li>", esc_html(title), idx + 2))
        .collect::<Vec<_>>()
        .join("");

    let cover_page = format!(
        r#"<section class="dossier-page cover-page">
  <div class="cover-ribbon">CONFIDENTIAL &middot; DIGITAL FORENSIC EXAMINATION DOSSIER</div>
  <div class="cover-center">
    <img src="{logo_uri}" alt="J12 Forensic Logo" class="cover-logo" />
    <div class="cover-brand"><span>J12</span> FORENSIC SUITE</div>
    <div class="cover-subbrand">COMPLETE INVESTIGATION &amp; EVIDENTIARY REPORT</div>
    <h1 class="cover-title">{case_title}</h1>
    <div class="cover-ref">Case Reference: <strong>#{case_num}</strong></div>
    <div class="cover-grid">
      <div><span>Assigned Investigator</span><strong>{examiner} ({badge})</strong></div>
      <div><span>Forensic Unit / Agency</span><strong>{agency}</strong></div>
      <div><span>Subject / Target</span><strong>{target_name} ({target_email})</strong></div>
      <div><span>Report Generated (UTC)</span><strong>{generated_at}</strong></div>
    </div>
    <div class="cover-toc">
      <div class="toc-head">DOSSIER CONTENTS</div>
      <ul>{toc_items}</ul>
    </div>
  </div>
  <footer class="page-footer">
    <div class="pf-left"><img src="{logo_uri}" alt="J12" class="pf-logo" /><span>J12 Forensic Suite v0.2.1</span></div>
    <div>Page 1 of {total_pages}</div>
  </footer>
</section>"#,
        logo_uri = logo_uri,
        case_title = esc_html(case_title),
        case_num = esc_html(case_num),
        examiner = esc_html(examiner),
        badge = esc_html(badge),
        agency = esc_html(agency),
        target_name = esc_html(target_name),
        target_email = esc_html(target_email),
        generated_at = esc_html(generated_at),
        toc_items = toc_items,
        total_pages = total_pages,
    );

    let rendered_pages = content_pages
        .iter()
        .enumerate()
        .map(|(idx, (heading, inner))| {
            render_page(logo_uri, case_num, case_title, idx + 2, total_pages, heading, inner)
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<title>J12 Forensic Report - {case_title}</title>
<style>
  * {{ box-sizing: border-box; }}
  body {{ font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Arial, sans-serif; margin: 0; padding: 24px; background: #e2e8f0; color: #0f172a; line-height: 1.5; }}
  .dossier-page {{ background: #ffffff; max-width: 960px; min-height: 1120px; margin: 0 auto 28px; padding: 36px 44px; display: flex; flex-direction: column; justify-content: space-between; box-shadow: 0 10px 30px rgba(15,23,42,0.12); page-break-after: always; }}
  .page-header {{ display: flex; justify-content: space-between; align-items: center; border-bottom: 2px solid #0f172a; padding-bottom: 12px; margin-bottom: 20px; }}
  .ph-brand {{ display: flex; align-items: center; gap: 10px; }}
  .ph-logo {{ width: 34px; height: 34px; object-fit: contain; }}
  .ph-suite {{ font-size: 13px; font-weight: 800; letter-spacing: 0.06em; color: #0f172a; }}
  .ph-sub {{ font-size: 10px; color: #475569; font-weight: 600; letter-spacing: 0.05em; }}
  .ph-meta {{ text-align: right; font-size: 11px; color: #334155; }}
  .page-body {{ flex: 1; }}
  .page-footer {{ display: flex; justify-content: space-between; align-items: center; border-top: 1px solid #cbd5e1; padding-top: 10px; margin-top: 24px; font-size: 10.5px; color: #475569; }}
  .pf-left {{ display: flex; align-items: center; gap: 8px; font-weight: 600; }}
  .pf-logo {{ width: 18px; height: 18px; object-fit: contain; }}
  .cover-ribbon {{ text-align: center; font-size: 11px; font-weight: 800; letter-spacing: 0.14em; color: #1d4ed8; background: #eff6ff; border: 1px solid #bfdbfe; padding: 8px; border-radius: 6px; }}
  .cover-center {{ text-align: center; margin: auto 0; padding: 24px 0; }}
  .cover-logo {{ width: 92px; height: 92px; object-fit: contain; margin-bottom: 12px; }}
  .cover-brand {{ font-size: 22px; font-weight: 900; letter-spacing: 0.08em; color: #0f172a; }}
  .cover-brand span {{ color: #16a34a; }}
  .cover-subbrand {{ font-size: 11px; font-weight: 700; letter-spacing: 0.14em; color: #64748b; margin-bottom: 24px; }}
  .cover-title {{ font-size: 30px; font-weight: 900; color: #0f172a; margin: 0 0 8px; }}
  .cover-ref {{ font-size: 14px; color: #334155; margin-bottom: 24px; }}
  .cover-grid {{ display: grid; grid-template-columns: 1fr 1fr; gap: 12px; text-align: left; background: #f8fafc; border: 1px solid #cbd5e1; border-radius: 8px; padding: 16px 20px; margin-bottom: 24px; }}
  .cover-grid span {{ display: block; font-size: 10px; text-transform: uppercase; color: #64748b; font-weight: 700; }}
  .cover-grid strong {{ font-size: 13px; color: #0f172a; }}
  .cover-toc {{ text-align: left; border: 1px solid #e2e8f0; border-radius: 8px; padding: 14px 20px; }}
  .toc-head {{ font-size: 11px; font-weight: 800; letter-spacing: 0.08em; color: #475569; margin-bottom: 8px; }}
  .cover-toc ul {{ list-style: none; padding: 0; margin: 0; }}
  .cover-toc li {{ display: flex; justify-content: space-between; padding: 5px 0; border-bottom: 1px dashed #e2e8f0; font-size: 12.5px; font-weight: 600; }}
  .section-title {{ font-size: 17px; font-weight: 800; color: #0f172a; border-bottom: 1px solid #cbd5e1; padding-bottom: 6px; margin: 0 0 14px; }}
  h3 {{ font-size: 13.5px; font-weight: 800; color: #1e293b; margin: 14px 0 8px; text-transform: uppercase; letter-spacing: 0.04em; }}
  .lead {{ font-size: 13px; color: #334155; background: #f8fafc; border-left: 4px solid #2563eb; padding: 12px 14px; margin-bottom: 16px; }}
  .kpi-grid {{ display: grid; grid-template-columns: repeat(6, 1fr); gap: 8px; margin-bottom: 16px; }}
  .kpi {{ background: #f8fafc; border: 1px solid #cbd5e1; border-radius: 6px; padding: 8px 10px; text-align: center; }}
  .kpi span {{ display: block; font-size: 10px; color: #64748b; font-weight: 700; text-transform: uppercase; }}
  .kpi strong {{ font-size: 17px; color: #0f172a; }}
  .table {{ width: 100%; border-collapse: collapse; font-size: 11.5px; }}
  .table th, .table td {{ border: 1px solid #cbd5e1; padding: 6px 9px; text-align: left; vertical-align: top; }}
  .table th {{ background: #f1f5f9; font-weight: 700; color: #1e293b; }}
  .hash {{ font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 10px; word-break: break-all; color: #1d4ed8; }}
  .badge {{ display: inline-block; padding: 2px 6px; border-radius: 4px; font-size: 10px; font-weight: 800; background: #e2e8f0; }}
  .badge-critical {{ background: #fee2e2; color: #b91c1c; }}
  .badge-high {{ background: #ffedd5; color: #c2410c; }}
  .cert-box {{ margin-top: 22px; padding: 16px; border: 2px solid #0f172a; border-radius: 6px; background: #f8fafc; }}
  .sig-row {{ display: grid; grid-template-columns: 1.2fr 0.8fr; gap: 24px; margin-top: 20px; align-items: end; }}
  .sig-script {{ font-family: Georgia, serif; font-style: italic; font-size: 20px; color: #1d4ed8; margin-bottom: 4px; }}
  .sig-line {{ border-top: 1px solid #334155; padding-top: 6px; font-size: 11.5px; }}
  @media print {{
    body {{ background: #ffffff; padding: 0; }}
    .dossier-page {{ box-shadow: none; margin: 0; max-width: none; min-height: 98vh; }}
  }}
</style>
</head>
<body>
{cover_page}
{rendered_pages}
</body>
</html>"#,
        case_title = esc_html(case_title),
        cover_page = cover_page,
        rendered_pages = rendered_pages,
    )
}
