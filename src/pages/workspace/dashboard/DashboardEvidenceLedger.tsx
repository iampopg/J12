import { useState } from "react";
import { Evidence, View } from "../types";

interface Props {
  evidence: Evidence[];
  onNavigate: (view: View) => void;
}

function formatBytes(bytes: number): string {
  if (!bytes || bytes <= 0) return "—";
  if (bytes >= 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
  if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  if (bytes >= 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${bytes} B`;
}

export function DashboardEvidenceLedger({ evidence, onNavigate }: Props) {
  const [copiedHash, setCopiedHash] = useState<string | null>(null);

  if (evidence.length === 0) return null;

  const handleCopy = (e: React.MouseEvent, hash: string) => {
    e.stopPropagation();
    navigator.clipboard.writeText(hash);
    setCopiedHash(hash);
    setTimeout(() => setCopiedHash(null), 2000);
  };

  const uniqueEvidence = evidence.reduce((unique: Evidence[], item) => {
    const existing = unique.find((u) => u.filename === item.filename);
    if (!existing) unique.push(item);
    else if (item.message_count > existing.message_count) {
      unique[unique.indexOf(existing)] = item;
    }
    return unique;
  }, []);

  return (
    <div className="card mb-0" style={{ padding: "18px 20px" }}>
      <div className="row between" style={{ alignItems: "center", marginBottom: 14, flexWrap: "wrap", gap: 8 }}>
        <div>
          <div style={{ fontSize: 11, fontWeight: 700, letterSpacing: "0.06em", textTransform: "uppercase", color: "var(--text-3)" }}>
            Provenance &amp; Integrity
          </div>
          <h3 style={{ fontSize: 15, fontWeight: 700, margin: 0, color: "var(--text-0)" }}>
            Sealed Evidence Containers ({uniqueEvidence.length})
          </h3>
        </div>
        <div className="row gap-2">
          <button
            type="button"
            className="btn btn-ghost btn-xs"
            onClick={() => onNavigate("custody")}
          >
            Chain of Custody
          </button>
          <button
            type="button"
            className="btn btn-ghost btn-xs"
            onClick={() => onNavigate("evidence")}
          >
            Evidence Vault →
          </button>
        </div>
      </div>

      <div style={{ overflowX: "auto" }}>
        <table style={{ width: "100%", borderCollapse: "collapse" }}>
          <thead>
            <tr>
              <th className="th">Source Container</th>
              <th className="th" style={{ width: 90 }}>Format</th>
              <th className="th" style={{ width: 95, textAlign: "right" }}>Size</th>
              <th className="th" style={{ width: 105 }}>Status</th>
              <th className="th" style={{ width: 105, textAlign: "right" }}>Messages</th>
              <th className="th" style={{ minWidth: 260 }}>SHA-256 Cryptographic Seal</th>
            </tr>
          </thead>
          <tbody>
            {uniqueEvidence.map((ev) => {
              const st = (ev.parse_status || "").toLowerCase();
              const statusBadge =
                st === "done" || st === "parsed" || st === "completed"
                  ? "green"
                  : st === "failed" || st === "error"
                  ? "red"
                  : st === "parsing" || st === "ingesting"
                  ? "blue"
                  : "gray";

              return (
                <tr
                  key={ev.id}
                  className="tr-click"
                  onClick={() => onNavigate("emails")}
                  title="Click to inspect messages in this evidence container"
                >
                  <td className="td">
                    <div style={{ fontWeight: 600, color: "var(--text-0)", fontSize: 12.5 }}>
                      {ev.filename}
                    </div>
                    {ev.source_description && (
                      <div className="muted" style={{ fontSize: 11 }}>
                        {ev.source_description}
                      </div>
                    )}
                  </td>
                  <td className="td">
                    <span className="badge badge-blue" style={{ fontSize: 10 }}>
                      {ev.format.toUpperCase()}
                    </span>
                  </td>
                  <td className="td mono muted" style={{ textAlign: "right", fontSize: 11.5 }}>
                    {formatBytes(ev.size_bytes)}
                  </td>
                  <td className="td">
                    <span className={`badge badge-${statusBadge}`} style={{ fontSize: 10, textTransform: "uppercase" }}>
                      {ev.parse_status}
                    </span>
                  </td>
                  <td
                    className="td mono"
                    style={{ textAlign: "right", fontWeight: 700, fontVariantNumeric: "tabular-nums" }}
                  >
                    {ev.message_count.toLocaleString()}
                  </td>
                  <td className="td">
                    <div className="row gap-2" style={{ alignItems: "center" }}>
                      <span
                        className="mono"
                        style={{
                          fontSize: 10.5,
                          color: "#93c5fd",
                          background: "rgba(59, 130, 246, 0.08)",
                          padding: "2px 7px",
                          borderRadius: 4,
                          border: "1px solid rgba(59, 130, 246, 0.2)",
                          maxWidth: 220,
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                          whiteSpace: "nowrap",
                          display: "inline-block",
                        }}
                        title={ev.sha256}
                      >
                        {ev.sha256}
                      </span>
                      <button
                        type="button"
                        className="btn btn-ghost btn-xs"
                        onClick={(e) => handleCopy(e, ev.sha256)}
                        style={{ fontSize: 10, padding: "2px 7px" }}
                      >
                        {copiedHash === ev.sha256 ? "✓ Copied" : "Copy"}
                      </button>
                    </div>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}
