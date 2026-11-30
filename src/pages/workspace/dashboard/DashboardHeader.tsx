import { Case, Dashboard, View } from "../types";

interface Props {
  caseData: Case | null;
  data: Dashboard;
  analyzing: boolean;
  scanMessage: string | null;
  onRunAnalysis: () => void;
  onRefresh: () => void;
  onNavigate: (view: View) => void;
  onSwitchCase?: () => void;
}

const INV_LABELS: Record<string, string> = {
  general: "General Forensics",
  fraud: "Financial Fraud",
  bec: "BEC / Wire Compromise",
  phishing: "Phishing / Credential Theft",
  harassment: "Harassment / Insider",
  ip: "IP / Data Exfiltration",
  compliance: "Regulatory Compliance",
  litigation: "eDiscovery / Litigation",
};

function formatSpanDate(iso: string | null | undefined): string {
  if (!iso) return "";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso.slice(0, 10);
  return d.toLocaleDateString(undefined, { year: "numeric", month: "short", day: "numeric" });
}

export function DashboardHeader({
  caseData,
  data,
  analyzing,
  scanMessage,
  onRunAnalysis,
  onRefresh,
  onNavigate,
  onSwitchCase,
}: Props) {
  const statusLower = (caseData?.status || "open").toLowerCase();
  const statusColor = statusLower === "open" ? "#10b981" : statusLower === "closed" ? "#94a3b8" : "#f59e0b";
  const minDate = formatSpanDate(data.date_range?.[0]);
  const maxDate = formatSpanDate(data.date_range?.[1]);

  const quickTools: Array<{ label: string; shortcut?: string; view: View }> = [
    { label: "Advanced Search", shortcut: "⌘K", view: "search" },
    { label: "Message Ledger", view: "emails" },
    { label: "Incident Timeline", view: "timeline" },
    { label: "Network Graph", view: "graph" },
    { label: "Entity Dive", view: "entities" },
    { label: "Forensic Artifacts", view: "artifacts" },
    { label: "Attachment Vault", view: "attachments" },
    { label: "Findings Matrix", view: "findings" },
    { label: "Chain of Custody", view: "custody" },
  ];

  return (
    <div style={{ marginBottom: 18 }}>
      <div
        style={{
          position: "relative",
          padding: "20px 22px 16px",
          background: "linear-gradient(160deg, rgba(22, 32, 50, 0.92) 0%, rgba(13, 19, 31, 0.96) 100%)",
          border: "1px solid rgba(148, 163, 184, 0.14)",
          borderRadius: "var(--r-md)",
          boxShadow: "0 12px 32px rgba(0, 0, 0, 0.34)",
          overflow: "hidden",
        }}
      >
        {/* Top subtle accent hairline */}
        <div
          style={{
            position: "absolute",
            top: 0,
            left: 0,
            right: 0,
            height: 2,
            background: "linear-gradient(90deg, #3b82f6 0%, #38bdf8 45%, rgba(59, 130, 246, 0.1) 100%)",
          }}
        />

        <div className="row between" style={{ flexWrap: "wrap", gap: 16, alignItems: "flex-start" }}>
          <div style={{ minWidth: 260, flex: 1 }}>
            <div className="row gap-2" style={{ alignItems: "center", flexWrap: "wrap", marginBottom: 8 }}>
              <span
                style={{
                  display: "inline-flex",
                  alignItems: "center",
                  gap: 6,
                  padding: "3px 9px",
                  borderRadius: 999,
                  background: `${statusColor}18`,
                  border: `1px solid ${statusColor}44`,
                  fontSize: 10.5,
                  fontWeight: 700,
                  color: statusColor,
                  letterSpacing: "0.07em",
                  textTransform: "uppercase",
                }}
              >
                <span
                  style={{
                    width: 6,
                    height: 6,
                    borderRadius: "50%",
                    background: statusColor,
                    boxShadow: `0 0 8px ${statusColor}`,
                  }}
                />
                {statusLower} Case
              </span>

              <span
                className="mono"
                style={{
                  fontSize: 11,
                  fontWeight: 600,
                  padding: "3px 8px",
                  borderRadius: "var(--r-xs)",
                  background: "rgba(59, 130, 246, 0.12)",
                  border: "1px solid rgba(59, 130, 246, 0.28)",
                  color: "#93c5fd",
                }}
              >
                #{caseData?.case_number || "CASE"}
              </span>

              <span
                style={{
                  fontSize: 11,
                  fontWeight: 600,
                  padding: "3px 8px",
                  borderRadius: "var(--r-xs)",
                  background: "rgba(148, 163, 184, 0.1)",
                  color: "var(--text-1)",
                }}
              >
                {INV_LABELS[caseData?.investigation_type || "general"] || caseData?.investigation_type}
              </span>

              {caseData?.examiner_name && (
                <span
                  onClick={() => onNavigate("case_manage")}
                  title="Click to edit assigned Investigator"
                  style={{
                    cursor: "pointer",
                    fontSize: 11,
                    padding: "3px 9px",
                    borderRadius: "var(--r-xs)",
                    background: "rgba(16, 185, 129, 0.1)",
                    border: "1px solid rgba(16, 185, 129, 0.24)",
                    color: "#6ee7b7",
                    fontWeight: 600,
                  }}
                >
                  Investigator: {caseData.examiner_name}
                  {caseData.examiner_badge ? ` (${caseData.examiner_badge})` : ""}
                </span>
              )}
            </div>

            <h1
              style={{
                fontSize: 22,
                fontWeight: 800,
                letterSpacing: "-0.02em",
                color: "var(--text-0)",
                margin: 0,
                lineHeight: 1.25,
              }}
            >
              {caseData?.title || "Forensic Command Dashboard"}
            </h1>

            <div
              className="row gap-3"
              style={{
                marginTop: 6,
                flexWrap: "wrap",
                fontSize: 12,
                color: "var(--text-2)",
                alignItems: "center",
              }}
            >
              <span>
                {caseData?.description?.trim()
                  ? caseData.description
                  : "Cryptographic email triage, BEC & spoofing heuristics, entity link analysis, and evidentiary reporting."}
              </span>
              {minDate && maxDate && (
                <span
                  className="mono"
                  style={{
                    fontSize: 11,
                    color: "var(--text-3)",
                    padding: "2px 8px",
                    background: "rgba(15, 23, 42, 0.7)",
                    borderRadius: "var(--r-xs)",
                    border: "1px solid var(--border)",
                  }}
                >
                  Span: {minDate} → {maxDate}
                </span>
              )}
            </div>
          </div>

          {/* Right Command Actions */}
          <div style={{ display: "flex", flexDirection: "column", alignItems: "flex-end", gap: 6 }}>
            <div className="row gap-2" style={{ flexWrap: "wrap", justifyContent: "flex-end" }}>
              {onSwitchCase && (
                <button
                  type="button"
                  className="btn btn-ghost btn-sm"
                  onClick={onSwitchCase}
                  title="View all investigations or create a new case"
                  style={{ fontSize: 12 }}
                >
                  ⇄ Switch / New Case
                </button>
              )}
              <button
                type="button"
                className="btn btn-ghost btn-sm"
                onClick={() => onNavigate("evidence")}
                style={{ fontSize: 12 }}
              >
                + Add Evidence
              </button>
              <button
                type="button"
                className="btn btn-ghost btn-sm"
                onClick={onRunAnalysis}
                disabled={analyzing}
                style={{
                  fontSize: 12,
                  fontWeight: 600,
                  borderColor: "rgba(56, 189, 248, 0.35)",
                  color: "#7dd3fc",
                }}
              >
                {analyzing ? "Scanning Corpus..." : "⚡ Run Forensic Scan"}
              </button>
              <button
                type="button"
                className="btn btn-ghost btn-sm"
                onClick={onRefresh}
                title="Refresh metrics"
                style={{ fontSize: 12, padding: "5px 9px" }}
              >
                ↻
              </button>
              <button
                type="button"
                className="btn btn-primary btn-sm"
                onClick={() => onNavigate("report")}
                style={{ fontSize: 12, fontWeight: 600 }}
              >
                Export Dossier
              </button>
            </div>

            {scanMessage && (
              <div style={{ fontSize: 11.5, fontWeight: 600, color: "#34d399" }}>{scanMessage}</div>
            )}
          </div>
        </div>

        {/* Integrated Quick Navigation Bar */}
        <div
          style={{
            marginTop: 16,
            paddingTop: 12,
            borderTop: "1px solid rgba(148, 163, 184, 0.12)",
            display: "flex",
            alignItems: "center",
            gap: 6,
            flexWrap: "wrap",
          }}
        >
          <span
            style={{
              fontSize: 10.5,
              fontWeight: 700,
              letterSpacing: "0.07em",
              color: "var(--text-3)",
              textTransform: "uppercase",
              marginRight: 4,
            }}
          >
            Workbenches
          </span>
          {quickTools.map((t) => (
            <button
              key={t.view}
              type="button"
              onClick={() => onNavigate(t.view)}
              style={{
                display: "inline-flex",
                alignItems: "center",
                gap: 6,
                padding: "4px 10px",
                fontSize: 11.5,
                fontWeight: 500,
                color: "var(--text-1)",
                background: "rgba(15, 23, 42, 0.6)",
                border: "1px solid rgba(148, 163, 184, 0.14)",
                borderRadius: "var(--r-xs)",
                cursor: "pointer",
                transition: "all 0.15s ease",
              }}
              onMouseEnter={(e) => {
                e.currentTarget.style.borderColor = "rgba(59, 130, 246, 0.5)";
                e.currentTarget.style.color = "#ffffff";
                e.currentTarget.style.background = "rgba(37, 99, 235, 0.16)";
              }}
              onMouseLeave={(e) => {
                e.currentTarget.style.borderColor = "rgba(148, 163, 184, 0.14)";
                e.currentTarget.style.color = "var(--text-1)";
                e.currentTarget.style.background = "rgba(15, 23, 42, 0.6)";
              }}
            >
              <span>{t.label}</span>
              {t.shortcut && (
                <span
                  className="mono"
                  style={{
                    fontSize: 9.5,
                    padding: "0 4px",
                    borderRadius: 3,
                    background: "rgba(148, 163, 184, 0.14)",
                    color: "var(--text-3)",
                  }}
                >
                  {t.shortcut}
                </span>
              )}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
