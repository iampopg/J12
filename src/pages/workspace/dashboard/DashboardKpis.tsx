import { Dashboard, View } from "../types";

interface Props {
  data: Dashboard;
  totalFindings: number;
  onNavigate: (view: View) => void;
}

export function DashboardKpis({ data, totalFindings, onNavigate }: Props) {
  const highRiskCount = data.high_risk_emails || 0;
  const criticalCount = data.severity_breakdown?.critical || 0;
  const highCount = data.severity_breakdown?.high || 0;
  const riskPct =
    data.email_count > 0 ? ((highRiskCount / data.email_count) * 100).toFixed(1) : "0.0";

  const cards = [
    {
      id: "emails",
      label: "Indexed Messages",
      value: data.email_count.toLocaleString(),
      detail: `${data.inbox_count.toLocaleString()} inbox · ${data.sent_count.toLocaleString()} sent`,
      accent: "#3b82f6",
      view: "emails" as View,
    },
    {
      id: "high_risk",
      label: "High-Risk Emails",
      value: highRiskCount.toLocaleString(),
      detail: `${riskPct}% of corpus scored >50`,
      accent: highRiskCount > 0 ? "#ef4444" : "#10b981",
      view: "search" as View,
    },
    {
      id: "findings",
      label: "Threat Findings",
      value: totalFindings.toLocaleString(),
      detail:
        totalFindings > 0
          ? `${criticalCount} critical · ${highCount} high`
          : "No active anomalies",
      accent: criticalCount > 0 ? "#ef4444" : totalFindings > 0 ? "#f59e0b" : "#10b981",
      view: "findings" as View,
    },
    {
      id: "deleted",
      label: "Deleted / Carved",
      value: data.deleted_recovered.toLocaleString(),
      detail: "Soft-deleted & trash items",
      accent: data.deleted_recovered > 0 ? "#f43f5e" : "#64748b",
      view: "soft_deleted" as View,
    },
    {
      id: "entities",
      label: "Unique Entities",
      value: (data.entity_count || 0).toLocaleString(),
      detail: "Correspondents & aliases",
      accent: "#38bdf8",
      view: "entities" as View,
    },
    {
      id: "evidence",
      label: "Evidence Sources",
      value: data.evidence_count.toLocaleString(),
      detail: "SHA-256 sealed containers",
      accent: "#10b981",
      view: "evidence" as View,
    },
  ];

  return (
    <div
      style={{
        display: "grid",
        gridTemplateColumns: "repeat(auto-fit, minmax(175px, 1fr))",
        gap: 12,
        marginBottom: 18,
      }}
    >
      {cards.map((c) => (
        <button
          key={c.id}
          type="button"
          onClick={() => onNavigate(c.view)}
          style={{
            textAlign: "left",
            background: "linear-gradient(180deg, rgba(22, 31, 48, 0.88) 0%, rgba(15, 22, 35, 0.94) 100%)",
            border: "1px solid rgba(148, 163, 184, 0.14)",
            borderTop: `2.5px solid ${c.accent}`,
            borderRadius: "var(--r-md)",
            padding: "14px 16px",
            cursor: "pointer",
            transition: "transform 0.16s ease, border-color 0.16s ease, box-shadow 0.16s ease",
          }}
          onMouseEnter={(e) => {
            e.currentTarget.style.transform = "translateY(-2px)";
            e.currentTarget.style.borderColor = `${c.accent}88`;
            e.currentTarget.style.boxShadow = "0 10px 22px rgba(0, 0, 0, 0.3)";
          }}
          onMouseLeave={(e) => {
            e.currentTarget.style.transform = "translateY(0)";
            e.currentTarget.style.borderColor = "rgba(148, 163, 184, 0.14)";
            e.currentTarget.style.borderTopColor = c.accent;
            e.currentTarget.style.boxShadow = "none";
          }}
        >
          <div className="row between" style={{ alignItems: "center", marginBottom: 8 }}>
            <span
              style={{
                fontSize: 11,
                fontWeight: 700,
                letterSpacing: "0.05em",
                textTransform: "uppercase",
                color: "var(--text-2)",
              }}
            >
              {c.label}
            </span>
            <span style={{ fontSize: 12, color: c.accent, fontWeight: 700 }}>↗</span>
          </div>

          <div
            className="mono"
            style={{
              fontSize: 26,
              fontWeight: 800,
              lineHeight: 1.1,
              color: "var(--text-0)",
              fontVariantNumeric: "tabular-nums",
              marginBottom: 6,
            }}
          >
            {c.value}
          </div>

          <div
            style={{
              fontSize: 11.5,
              color: "var(--text-3)",
              whiteSpace: "nowrap",
              overflow: "hidden",
              textOverflow: "ellipsis",
            }}
          >
            {c.detail}
          </div>
        </button>
      ))}
    </div>
  );
}
