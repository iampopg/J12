import React from "react";
import { ReportData, Exhibit, cleanDisplayName } from "./types";
import { ReportCoverSheet, ReportPageSheet } from "./ReportPageFrame";
import { buildLedgerAndCustodyPages } from "./ReportLedgerPages";

interface Props {
  reportData: ReportData | null;
  caseData: any;
  scopeLabel: string;
  enabledSections: Set<string>;
  exhibits: Exhibit[];
}

export function ReportDossierPreview({
  reportData,
  caseData,
  scopeLabel,
  enabledSections,
  exhibits,
}: Props) {
  const info = reportData?.case_info || caseData || {};
  const caseNumber = info.case_number || "J12-001";
  const caseTitle = info.title || "Forensic Email Investigation";
  const stats = reportData?.email_stats || {};

  const sources = reportData?.evidence_inventory || [];
  const folders = reportData?.folder_breakdown || [];
  const findings = reportData?.findings || [];
  const artifacts = reportData?.artifacts || [];
  const entities = reportData?.entities || [];
  const attachments = reportData?.attachments_manifest || [];
  const ledger = reportData?.key_messages_ledger || [];
  const tagged = reportData?.tagged_emails || [];
  const notes = reportData?.case_notes || [];
  const custody = reportData?.custody_chain || [];

  const pages: Array<{ title: string; content: React.ReactNode }> = [];

  // Page: 1. Executive Summary & Case Overview
  if (enabledSections.has("case_info")) {
    pages.push({
      title: "1. Executive Summary & Investigation Overview",
      content: (
        <div>
          {reportData?.executive_summary && (
            <div
              style={{
                padding: "12px 16px",
                borderRadius: "var(--r-sm)",
                background: "rgba(37, 99, 235, 0.1)",
                borderLeft: "4px solid #3b82f6",
                fontSize: 12.5,
                lineHeight: 1.6,
                color: "var(--text-1)",
                marginBottom: 18,
              }}
            >
              {reportData.executive_summary}
            </div>
          )}

          <div
            style={{
              display: "grid",
              gridTemplateColumns: "repeat(6, 1fr)",
              gap: 8,
              marginBottom: 18,
            }}
          >
            {[
              ["Total Messages", stats.total || 0, "#3b82f6"],
              ["Inbox", stats.inbox || 0, "#10b981"],
              ["Sent", stats.sent || 0, "#38bdf8"],
              ["Deleted / Carved", stats.deleted || 0, "#f43f5e"],
              ["High-Risk", stats.high_risk || 0, "#ef4444"],
              ["Attachments", stats.total_attachments || 0, "#a855f7"],
            ].map(([lbl, val, col]) => (
              <div
                key={String(lbl)}
                style={{
                  background: "var(--bg-2)",
                  border: "1px solid var(--border)",
                  borderRadius: "var(--r-xs)",
                  padding: "10px 8px",
                  textAlign: "center",
                }}
              >
                <div className="mono" style={{ fontSize: 18, fontWeight: 800, color: String(col) }}>
                  {Number(val).toLocaleString()}
                </div>
                <div style={{ fontSize: 9.5, fontWeight: 700, color: "var(--text-3)", textTransform: "uppercase" }}>
                  {lbl}
                </div>
              </div>
            ))}
          </div>

          <h4 style={{ fontSize: 12, fontWeight: 700, textTransform: "uppercase", color: "var(--text-2)", marginBottom: 8 }}>
            Case &amp; Subject Identification Matrix
          </h4>
          <table style={{ width: "100%", fontSize: 12 }}>
            <tbody>
              <tr>
                <td className="td" style={{ width: 170, fontWeight: 700, background: "var(--bg-2)" }}>Case Title</td>
                <td className="td">{caseTitle}</td>
                <td className="td" style={{ width: 170, fontWeight: 700, background: "var(--bg-2)" }}>Case Number</td>
                <td className="td mono">#{caseNumber}</td>
              </tr>
              <tr>
                <td className="td" style={{ fontWeight: 700, background: "var(--bg-2)" }}>Investigator</td>
                <td className="td">
                  <strong>{info.examiner_name || "Assigned Investigator"}</strong>{" "}
                  {info.examiner_badge && <span className="mono muted">({info.examiner_badge})</span>}
                </td>
                <td className="td" style={{ fontWeight: 700, background: "var(--bg-2)" }}>Unit / Agency</td>
                <td className="td">{info.examiner_agency || "Digital Forensics Unit"}</td>
              </tr>
              <tr>
                <td className="td" style={{ fontWeight: 700, background: "var(--bg-2)" }}>Target Subject</td>
                <td className="td"><strong>{info.target_name || "—"}</strong></td>
                <td className="td" style={{ fontWeight: 700, background: "var(--bg-2)" }}>Target Email</td>
                <td className="td mono" style={{ color: "#93c5fd" }}>{info.target_email || "—"}</td>
              </tr>
              <tr>
                <td className="td" style={{ fontWeight: 700, background: "var(--bg-2)" }}>Organization</td>
                <td className="td">{info.target_organization || "—"}</td>
                <td className="td" style={{ fontWeight: 700, background: "var(--bg-2)" }}>Temporal Span</td>
                <td className="td mono">
                  {stats.date_from?.slice(0, 10) || "—"} &rarr; {stats.date_to?.slice(0, 10) || "—"}
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      ),
    });
  }

  // Page: 2. Evidence Sources & Folder Structure
  if (enabledSections.has("sources")) {
    pages.push({
      title: "2. Evidence Sources & Mailbox Folder Structure",
      content: (
        <div>
          <h4 style={{ fontSize: 12, fontWeight: 700, textTransform: "uppercase", color: "var(--text-2)", marginBottom: 8 }}>
            Cryptographically Sealed Evidence Containers ({sources.length})
          </h4>
          <table style={{ width: "100%", fontSize: 11.5, marginBottom: 22 }}>
            <thead>
              <tr>
                <th className="th">Container Filename</th>
                <th className="th" style={{ width: 75 }}>Format</th>
                <th className="th" style={{ width: 100 }}>Size</th>
                <th className="th" style={{ width: 90 }}>Messages</th>
                <th className="th">SHA-256 Hash</th>
              </tr>
            </thead>
            <tbody>
              {sources.length === 0 ? (
                <tr><td className="td muted" colSpan={5}>No evidence containers ingested yet.</td></tr>
              ) : (
                sources.map((ev: any) => (
                  <tr key={ev.id}>
                    <td className="td">
                      <strong>{ev.filename}</strong>
                      <div className="muted" style={{ fontSize: 10 }}>
                        Acquired: {ev.acquired_at ? new Date(ev.acquired_at).toLocaleString() : "—"}
                      </div>
                    </td>
                    <td className="td"><span className="badge badge-blue">{(ev.format || "").toUpperCase()}</span></td>
                    <td className="td mono muted">{((ev.size_bytes || 0) / (1024 * 1024)).toFixed(2)} MB</td>
                    <td className="td mono"><strong>{(ev.message_count || 0).toLocaleString()}</strong></td>
                    <td className="td mono" style={{ fontSize: 10, color: "#93c5fd", wordBreak: "break-all" }}>{ev.sha256}</td>
                  </tr>
                ))
              )}
            </tbody>
          </table>

          <h4 style={{ fontSize: 12, fontWeight: 700, textTransform: "uppercase", color: "var(--text-2)", marginBottom: 8 }}>
            Mailbox Folder Hierarchy &amp; Date Spans ({folders.length})
          </h4>
          <table style={{ width: "100%", fontSize: 11.5 }}>
            <thead>
              <tr>
                <th className="th">Folder Name</th>
                <th className="th" style={{ width: 115 }}>Taxonomy</th>
                <th className="th" style={{ width: 90 }}>Items</th>
                <th className="th" style={{ width: 120 }}>Earliest UTC</th>
                <th className="th" style={{ width: 120 }}>Latest UTC</th>
              </tr>
            </thead>
            <tbody>
              {folders.length === 0 ? (
                <tr><td className="td muted" colSpan={5}>No folders indexed.</td></tr>
              ) : (
                folders.map((f: any, i: number) => (
                  <tr key={i}>
                    <td className="td"><strong>{f.folder_name}</strong></td>
                    <td className="td"><span className="badge">{f.folder_category}</span></td>
                    <td className="td mono">{(f.count || 0).toLocaleString()}</td>
                    <td className="td mono muted">{f.date_from?.slice(0, 10) || "—"}</td>
                    <td className="td mono muted">{f.date_to?.slice(0, 10) || "—"}</td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      ),
    });
  }

  // Page: 3. Security Findings, BEC & Spoofing Matrix
  if (enabledSections.has("findings")) {
    pages.push({
      title: `3. Security Findings, BEC & Spoofing Matrix (${findings.length})`,
      content: (
        <table style={{ width: "100%", fontSize: 11.5 }}>
          <thead>
            <tr>
              <th className="th" style={{ width: 90 }}>Severity</th>
              <th className="th" style={{ width: 120 }}>Category</th>
              <th className="th">Finding &amp; Forensic Evidence</th>
              <th className="th" style={{ width: 85 }}>Status</th>
            </tr>
          </thead>
          <tbody>
            {findings.length === 0 ? (
              <tr>
                <td className="td muted" colSpan={4}>
                  No security violations or BEC anomalies flagged in selected scope.
                </td>
              </tr>
            ) : (
              findings.map((f: any) => (
                <tr key={f.id}>
                  <td className="td">
                    <span
                      className={`badge badge-${
                        f.severity === "critical" ? "red" : f.severity === "high" ? "orange" : "blue"
                      }`}
                    >
                      {(f.severity || "low").toUpperCase()}
                    </span>
                  </td>
                  <td className="td mono" style={{ fontSize: 10.5 }}>{f.type}</td>
                  <td className="td">
                    <strong>{f.title}</strong>
                    {f.description && (
                      <div className="muted" style={{ fontSize: 11, marginTop: 2 }}>{f.description}</div>
                    )}
                  </td>
                  <td className="td">{f.status || "open"}</td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      ),
    });
  }

  // Page: 4. Extracted Forensic Artifacts & Entity Network
  if (enabledSections.has("artifacts")) {
    pages.push({
      title: "4. Extracted Forensic Artifacts & Correspondent Network",
      content: (
        <div>
          <h4 style={{ fontSize: 12, fontWeight: 700, textTransform: "uppercase", color: "var(--text-2)", marginBottom: 8 }}>
            Extracted Indicators &amp; Artifacts ({artifacts.length})
          </h4>
          <table style={{ width: "100%", fontSize: 11, marginBottom: 22 }}>
            <thead>
              <tr>
                <th className="th" style={{ width: 105 }}>Domain</th>
                <th className="th" style={{ width: 145 }}>Artifact Type</th>
                <th className="th">Extracted Value</th>
                <th className="th" style={{ width: 180 }}>Source Sender</th>
              </tr>
            </thead>
            <tbody>
              {artifacts.length === 0 ? (
                <tr><td className="td muted" colSpan={4}>No extracted artifacts recorded yet.</td></tr>
              ) : (
                artifacts.slice(0, 35).map((a: any, i: number) => (
                  <tr key={i}>
                    <td className="td"><span className="badge">{a.domain_id}</span></td>
                    <td className="td"><strong>{a.title}</strong></td>
                    <td className="td mono" style={{ color: "#93c5fd", wordBreak: "break-all" }}>{a.primary_value}</td>
                    <td className="td mono muted" style={{ fontSize: 10 }}>{a.email_from}</td>
                  </tr>
                ))
              )}
            </tbody>
          </table>

          <h4 style={{ fontSize: 12, fontWeight: 700, textTransform: "uppercase", color: "var(--text-2)", marginBottom: 8 }}>
            Key Entities &amp; Top Correspondents ({entities.length})
          </h4>
          <table style={{ width: "100%", fontSize: 11.5 }}>
            <thead>
              <tr>
                <th className="th">Email Address</th>
                <th className="th">Display Name</th>
                <th className="th" style={{ width: 85 }}>Sent</th>
                <th className="th" style={{ width: 85 }}>Received</th>
                <th className="th" style={{ width: 110 }}>Last Seen</th>
              </tr>
            </thead>
            <tbody>
              {entities.length === 0 ? (
                <tr><td className="td muted" colSpan={5}>No entities indexed.</td></tr>
              ) : (
                entities.slice(0, 25).map((en: any, i: number) => (
                  <tr key={i}>
                    <td className="td mono" style={{ color: "#93c5fd" }}>{en.email_address}</td>
                    <td className="td">{cleanDisplayName(en.display_name) || "—"}</td>
                    <td className="td mono">{en.sent_count || 0}</td>
                    <td className="td mono">{en.received_count || 0}</td>
                    <td className="td mono muted">{en.last_seen?.slice(0, 10) || "—"}</td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      ),
    });
  }

  pages.push(
    ...buildLedgerAndCustodyPages({
      enabledSections,
      attachments,
      exhibits,
      tagged,
      ledger,
      notes,
      custody,
      caseInfo: info,
    })
  );

  const totalPages = 1 + pages.length;

  return (
    <div>
      {/* Page 1: Official J12 Head Cover Page */}
      <ReportCoverSheet
        totalPages={totalPages}
        caseInfo={info}
        emailStats={stats}
        scopeLabel={scopeLabel}
        counts={{
          sources: sources.length,
          findings: findings.length,
          artifacts: artifacts.length,
          entities: entities.length,
          attachments: attachments.length,
          notes: notes.length,
        }}
        tocTitles={pages.map((p) => p.title)}
      />

      {/* Pages 2..N: Every Page Stamped with J12 Logo Header & Footer */}
      {pages.map((page, idx) => (
        <ReportPageSheet
          key={page.title}
          pageNumber={idx + 2}
          totalPages={totalPages}
          caseNumber={caseNumber}
          caseTitle={caseTitle}
          sectionTitle={page.title}
        >
          {page.content}
        </ReportPageSheet>
      ))}
    </div>
  );
}
