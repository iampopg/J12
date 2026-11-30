import React from "react";
import { Exhibit } from "./types";
import { ReportCertificationCard } from "./ReportCertificationCard";

export function buildLedgerAndCustodyPages(params: {
  enabledSections: Set<string>;
  attachments: any[];
  exhibits: Exhibit[];
  tagged: any[];
  ledger: any[];
  notes: any[];
  custody: any[];
  caseInfo: any;
}): Array<{ title: string; content: React.ReactNode }> {
  const { enabledSections, attachments, exhibits, tagged, ledger, notes, custody, caseInfo } = params;
  const pages: Array<{ title: string; content: React.ReactNode }> = [];

  if (enabledSections.has("attachments")) {
    pages.push({
      title: `5. Carved Attachments & File Artifacts Manifest (${attachments.length})`,
      content: (
        <table style={{ width: "100%", fontSize: 11 }}>
          <thead>
            <tr>
              <th className="th">Filename</th>
              <th className="th" style={{ width: 140 }}>MIME Type</th>
              <th className="th" style={{ width: 90 }}>Size</th>
              <th className="th">Parent Email / Sender</th>
              <th className="th" style={{ width: 200 }}>SHA-256</th>
            </tr>
          </thead>
          <tbody>
            {attachments.length === 0 ? (
              <tr><td className="td muted" colSpan={5}>No binary file attachments in selected scope.</td></tr>
            ) : (
              attachments.slice(0, 40).map((att: any) => (
                <tr key={att.id}>
                  <td className="td"><strong>{att.filename}</strong></td>
                  <td className="td mono muted" style={{ fontSize: 10 }}>{att.mime_type || "application/octet-stream"}</td>
                  <td className="td mono">{((att.size_bytes || 0) / 1024).toFixed(1)} KB</td>
                  <td className="td" style={{ fontSize: 10.5 }}>
                    <div>{att.email_subject || "(No Subject)"}</div>
                    <div className="mono muted" style={{ fontSize: 9.5 }}>{att.email_from}</div>
                  </td>
                  <td className="td mono" style={{ fontSize: 9.5, color: "#93c5fd", wordBreak: "break-all" }}>
                    {att.sha256}
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      ),
    });
  }

  if (enabledSections.has("key_ledger")) {
    pages.push({
      title: "6. Evidentiary Communications Ledger, Court Exhibits & Tags",
      content: (
        <div>
          {exhibits.length > 0 && (
            <div style={{ marginBottom: 20 }}>
              <h4 style={{ fontSize: 12, fontWeight: 700, textTransform: "uppercase", color: "var(--text-2)", marginBottom: 8 }}>
                Marked Court Exhibits ({exhibits.length})
              </h4>
              <table style={{ width: "100%", fontSize: 11 }}>
                <thead>
                  <tr>
                    <th className="th" style={{ width: 95 }}>Exhibit #</th>
                    <th className="th">Subject</th>
                    <th className="th" style={{ width: 170 }}>Sender</th>
                    <th className="th">Examiner Notes</th>
                  </tr>
                </thead>
                <tbody>
                  {exhibits.map((ex) => (
                    <tr key={ex.id}>
                      <td className="td"><span className="badge badge-blue">{ex.exhibit_number}</span></td>
                      <td className="td"><strong>{ex.subject}</strong></td>
                      <td className="td mono" style={{ fontSize: 10 }}>{ex.from_addr}</td>
                      <td className="td muted">{ex.notes}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}

          {tagged.length > 0 && (
            <div style={{ marginBottom: 20 }}>
              <h4 style={{ fontSize: 12, fontWeight: 700, textTransform: "uppercase", color: "var(--text-2)", marginBottom: 8 }}>
                Tagged Evidentiary Messages ({tagged.length})
              </h4>
              <table style={{ width: "100%", fontSize: 11 }}>
                <thead>
                  <tr>
                    <th className="th" style={{ width: 110 }}>Tag</th>
                    <th className="th">Subject</th>
                    <th className="th" style={{ width: 180 }}>Sender</th>
                    <th className="th" style={{ width: 95 }}>Date</th>
                  </tr>
                </thead>
                <tbody>
                  {tagged.slice(0, 20).map((t: any, i: number) => (
                    <tr key={i}>
                      <td className="td"><span className="badge badge-blue">{t.tag}</span></td>
                      <td className="td"><strong>{t.subject}</strong></td>
                      <td className="td mono" style={{ fontSize: 10 }}>{t.from_addr}</td>
                      <td className="td mono muted">{t.date_sent_utc?.slice(0, 10) || "—"}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}

          <h4 style={{ fontSize: 12, fontWeight: 700, textTransform: "uppercase", color: "var(--text-2)", marginBottom: 8 }}>
            Key &amp; Priority Communications Ledger ({ledger.length})
          </h4>
          <table style={{ width: "100%", fontSize: 11 }}>
            <thead>
              <tr>
                <th className="th" style={{ width: 95 }}>Date UTC</th>
                <th className="th" style={{ width: 175 }}>Sender</th>
                <th className="th">Subject</th>
                <th className="th" style={{ width: 85 }}>Folder</th>
                <th className="th" style={{ width: 60 }}>Risk</th>
              </tr>
            </thead>
            <tbody>
              {ledger.length === 0 ? (
                <tr><td className="td muted" colSpan={5}>No messages in scope.</td></tr>
              ) : (
                ledger.slice(0, 35).map((m: any) => (
                  <tr key={m.id}>
                    <td className="td mono muted">{m.date_sent_utc?.slice(0, 10) || "—"}</td>
                    <td className="td mono" style={{ fontSize: 10 }}>{m.from_addr}</td>
                    <td className="td"><strong>{m.subject}</strong></td>
                    <td className="td">{m.folder_category}</td>
                    <td className="td mono">{m.risk_score}</td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      ),
    });
  }

  if (enabledSections.has("custody")) {
    pages.push({
      title: "7. Investigator Notes, Chain of Custody & Certification",
      content: (
        <div>
          <h4 style={{ fontSize: 12, fontWeight: 700, textTransform: "uppercase", color: "var(--text-2)", marginBottom: 8 }}>
            Investigator Case Notes ({notes.length})
          </h4>
          <table style={{ width: "100%", fontSize: 11.5, marginBottom: 20 }}>
            <thead>
              <tr>
                <th className="th" style={{ width: 160 }}>Title</th>
                <th className="th" style={{ width: 100 }}>Category</th>
                <th className="th" style={{ width: 120 }}>Investigator</th>
                <th className="th">Observation / Note</th>
              </tr>
            </thead>
            <tbody>
              {notes.length === 0 ? (
                <tr><td className="td muted" colSpan={4}>No investigator notes recorded.</td></tr>
              ) : (
                notes.map((n: any, i: number) => (
                  <tr key={i}>
                    <td className="td"><strong>{n.title}</strong></td>
                    <td className="td"><span className="badge">{n.category}</span></td>
                    <td className="td">{n.author}</td>
                    <td className="td">{n.content}</td>
                  </tr>
                ))
              )}
            </tbody>
          </table>

          <h4 style={{ fontSize: 12, fontWeight: 700, textTransform: "uppercase", color: "var(--text-2)", marginBottom: 8 }}>
            Immutable Chain of Custody Log ({custody.length})
          </h4>
          <table style={{ width: "100%", fontSize: 11 }}>
            <thead>
              <tr>
                <th className="th" style={{ width: 145 }}>Timestamp UTC</th>
                <th className="th" style={{ width: 135 }}>Action</th>
                <th className="th" style={{ width: 130 }}>Actor</th>
                <th className="th">Details</th>
              </tr>
            </thead>
            <tbody>
              {custody.map((c: any, i: number) => (
                <tr key={i}>
                  <td className="td mono muted">{c.timestamp ? new Date(c.timestamp).toLocaleString() : "—"}</td>
                  <td className="td"><strong>{c.action}</strong></td>
                  <td className="td">{c.performed_by || c.actor || "Investigator"}</td>
                  <td className="td">{c.notes || c.detail || "Verified custody event"}</td>
                </tr>
              ))}
            </tbody>
          </table>

          <ReportCertificationCard caseInfo={caseInfo} />
        </div>
      ),
    });
  }

  return pages;
}
