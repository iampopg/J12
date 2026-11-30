import { useState, useEffect, useMemo } from "react";
import { invoke } from "@tauri-apps/api/core";

interface CandidateEmail {
  id: string;
  message_id?: string;
  from_addr: string;
  from_display?: string | null;
  subject?: string | null;
  date_sent?: string | null;
  risk_score?: number;
}

interface Props {
  caseId: string;
  existingEmailIds: Set<string>;
  onSelect: (email: CandidateEmail) => void;
  onClose: () => void;
}

export function ExhibitPickerModal({ caseId, existingEmailIds, onSelect, onClose }: Props) {
  const [emails, setEmails] = useState<CandidateEmail[]>([]);
  const [loading, setLoading] = useState(true);
  const [search, setSearch] = useState("");

  useEffect(() => {
    invoke<CandidateEmail[]>("email_list", { input: { case_id: caseId, limit: 500 } })
      .then((res) => setEmails(res || []))
      .catch(() => setEmails([]))
      .finally(() => setLoading(false));
  }, [caseId]);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return emails
      .filter((e) => {
        if (!q) return true;
        return (
          (e.subject || "").toLowerCase().includes(q) ||
          e.from_addr.toLowerCase().includes(q) ||
          (e.from_display || "").toLowerCase().includes(q) ||
          e.id.toLowerCase().includes(q)
        );
      })
      .sort((a, b) => (b.risk_score || 0) - (a.risk_score || 0))
      .slice(0, 80);
  }, [emails, search]);

  return (
    <div className="overlay" onClick={onClose}>
      <div className="panel" style={{ width: "min(680px, 94vw)" }} onClick={(e) => e.stopPropagation()}>
        <div className="panel-hdr">
          <div>
            <h3 style={{ fontSize: 16, fontWeight: 700, color: "var(--text-0)" }}>Add Evidentiary Exhibit</h3>
            <p className="muted" style={{ fontSize: 12 }}>Select a case message to mark as a numbered court exhibit</p>
          </div>
          <button className="btn btn-ghost btn-sm" onClick={onClose}>✕</button>
        </div>
        <div className="panel-bdy">
          <input
            className="input mb-3"
            placeholder="Search by subject, sender address, or message ID..."
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            autoFocus
          />

          {loading ? (
            <div className="empty" style={{ padding: 32 }}>Loading case messages...</div>
          ) : filtered.length === 0 ? (
            <div className="empty" style={{ padding: 32 }}>No matching messages found in this case.</div>
          ) : (
            <div style={{ maxHeight: 380, overflowY: "auto", border: "1px solid var(--border)", borderRadius: "var(--r-md)" }}>
              <table>
                <thead>
                  <tr>
                    <th className="th">Subject &amp; Sender</th>
                    <th className="th" style={{ width: 95 }}>Date</th>
                    <th className="th" style={{ width: 100, textAlign: "right" }}>Action</th>
                  </tr>
                </thead>
                <tbody>
                  {filtered.map((em) => {
                    const added = existingEmailIds.has(em.id);
                    return (
                      <tr key={em.id} className="tr">
                        <td className="td">
                          <div style={{ fontWeight: 600, color: "var(--text-0)", fontSize: 12.5 }}>
                            {em.subject || "(no subject)"}
                          </div>
                          <div className="mono muted" style={{ fontSize: 11 }}>
                            {em.from_display ? `${em.from_display} <${em.from_addr}>` : em.from_addr}
                          </div>
                        </td>
                        <td className="td muted" style={{ fontSize: 11 }}>
                          {em.date_sent ? em.date_sent.slice(0, 10) : "—"}
                        </td>
                        <td className="td" style={{ textAlign: "right" }}>
                          <button
                            className={`btn btn-xs ${added ? "btn-ghost" : "btn-primary"}`}
                            disabled={added}
                            onClick={() => onSelect(em)}
                          >
                            {added ? "✓ Added" : "+ Add Exhibit"}
                          </button>
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
