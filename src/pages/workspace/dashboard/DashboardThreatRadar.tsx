import { Case, Evidence, View, cleanDisplayName } from "../types";

interface Props {
  caseData: Case | null;
  evidence?: Evidence[];
  targetPartners: any[];
  criticalFindings: any[];
  totalFindings: number;
  onNavigate: (view: View) => void;
  onNavigateEntity?: (email?: string) => void;
}

function classifyFindingBadge(f: any): { tag: string; color: string } {
  const raw = `${f.type_ || f.type || ""} ${f.title || ""}`.toLowerCase();
  if (raw.includes("bec") || raw.includes("lookalike") || raw.includes("wire") || raw.includes("hijack") || raw.includes("forward")) {
    return { tag: "BEC", color: "#f97316" };
  }
  if (raw.includes("spoof") || raw.includes("spf") || raw.includes("dkim") || raw.includes("dmarc")) {
    return { tag: "AUTH / SPOOF", color: "#ef4444" };
  }
  if (raw.includes("attach") || raw.includes("macro") || raw.includes("exe") || raw.includes("entropy")) {
    return { tag: "PAYLOAD", color: "#ec4899" };
  }
  if (raw.includes("phish") || raw.includes("credential")) {
    return { tag: "PHISHING", color: "#eab308" };
  }
  return { tag: "DETECTION", color: "#38bdf8" };
}

export function DashboardThreatRadar({
  caseData,
  evidence,
  targetPartners,
  criticalFindings,
  totalFindings,
  onNavigate,
  onNavigateEntity,
}: Props) {
  const maxPartnerCount = Math.max(...targetPartners.map((p) => p.count || 1), 1);

  const emailMatch = evidence?.find((e) => e.filename?.includes("@") || e.source_description?.includes("@"))
    ? evidence?.find((e) => e.filename?.includes("@"))?.filename?.match(/([a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,})/)?.[1] ||
      evidence?.find((e) => e.source_description?.includes("@"))?.source_description?.match(/([a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,})/)?.[1]
    : undefined;
  const targetEmail = caseData?.target_email || emailMatch || targetPartners[0]?.email;
  const targetName =
    caseData?.target_name ||
    (targetEmail?.includes("@") ? targetEmail.split("@")[0] : "Primary Mailbox Subject");
  const initials = targetName
    .split(/[\s._-]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((s: string) => s[0]?.toUpperCase())
    .join("") || "TG";

  return (
    <div
      style={{
        display: "grid",
        gridTemplateColumns: "repeat(auto-fit, minmax(360px, 1fr))",
        gap: 16,
        marginBottom: 18,
      }}
    >
      {/* Left: Subject & Correspondent Intelligence */}
      <div className="card mb-0" style={{ padding: "18px 20px" }}>
        <div className="row between" style={{ alignItems: "center", marginBottom: 14 }}>
          <div>
            <div style={{ fontSize: 11, fontWeight: 700, letterSpacing: "0.06em", textTransform: "uppercase", color: "var(--text-3)" }}>
              Subject Intelligence
            </div>
            <h3 style={{ fontSize: 15, fontWeight: 700, margin: 0, color: "var(--text-0)" }}>
              Target Profile &amp; Key Correspondents
            </h3>
          </div>
          <button
            type="button"
            className="btn btn-ghost btn-xs"
            onClick={() => onNavigate("target")}
          >
            Subject Dossier →
          </button>
        </div>

        {/* Subject Card */}
        <div
          style={{
            display: "flex",
            alignItems: "center",
            gap: 12,
            padding: "12px 14px",
            borderRadius: "var(--r-sm)",
            background: "rgba(15, 23, 42, 0.65)",
            border: "1px solid rgba(59, 130, 246, 0.22)",
            marginBottom: 14,
          }}
        >
          <div
            style={{
              width: 40,
              height: 40,
              borderRadius: 10,
              background: "linear-gradient(135deg, #2563eb, #0ea5e9)",
              color: "#fff",
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
              fontWeight: 800,
              fontSize: 14,
              flexShrink: 0,
            }}
          >
            {initials}
          </div>
          <div style={{ minWidth: 0, flex: 1 }}>
            <div style={{ fontSize: 14.5, fontWeight: 700, color: "var(--text-0)" }}>{targetName}</div>
            <div className="mono" style={{ fontSize: 11.5, color: "#93c5fd", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
              {targetEmail || "No target email configured"}
            </div>
            {caseData?.target_organization && (
              <div style={{ fontSize: 11, color: "var(--text-3)", marginTop: 1 }}>
                {caseData.target_organization}
              </div>
            )}
          </div>
        </div>

        {targetPartners.length > 0 ? (
          <div>
            <div className="row between" style={{ marginBottom: 8 }}>
              <span style={{ fontSize: 10.5, fontWeight: 700, letterSpacing: "0.06em", textTransform: "uppercase", color: "var(--text-3)" }}>
                Frequent Counterparties
              </span>
              <span className="muted" style={{ fontSize: 10.5 }}>Click to inspect entity</span>
            </div>
            <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
              {targetPartners.slice(0, 5).map((p, i) => {
                const name = cleanDisplayName(p.display_name) || p.email;
                const percent = Math.min(100, Math.round(((p.count || 1) / maxPartnerCount) * 100));
                return (
                  <button
                    key={i}
                    type="button"
                    onClick={() => (onNavigateEntity ? onNavigateEntity(p.email) : onNavigate("entities"))}
                    style={{
                      width: "100%",
                      textAlign: "left",
                      padding: "7px 10px",
                      background: "rgba(15, 23, 42, 0.5)",
                      borderRadius: "var(--r-xs)",
                      border: "1px solid rgba(148, 163, 184, 0.12)",
                      cursor: "pointer",
                      transition: "border-color 0.15s ease",
                    }}
                    onMouseEnter={(e) => (e.currentTarget.style.borderColor = "rgba(59, 130, 246, 0.45)")}
                    onMouseLeave={(e) => (e.currentTarget.style.borderColor = "rgba(148, 163, 184, 0.12)")}
                  >
                    <div className="row between" style={{ fontSize: 11.5, marginBottom: 4, gap: 8 }}>
                      <span
                        style={{
                          fontWeight: 600,
                          color: "var(--text-1)",
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                          whiteSpace: "nowrap",
                        }}
                      >
                        {name}
                      </span>
                      <span className="mono" style={{ fontSize: 10.5, color: "#93c5fd", flexShrink: 0 }}>
                        {p.count} msgs
                      </span>
                    </div>
                    <div style={{ height: 3.5, background: "rgba(148,163,184,0.1)", borderRadius: 2, overflow: "hidden" }}>
                      <div style={{ width: `${percent}%`, height: "100%", background: "#3b82f6", borderRadius: 2 }} />
                    </div>
                  </button>
                );
              })}
            </div>
          </div>
        ) : (
          <div className="empty" style={{ padding: 20, fontSize: 12 }}>
            No correspondent graph indexed yet. Run Forensic Scan after ingesting mail to map counterparties.
          </div>
        )}
      </div>

      {/* Right: Priority Threat & BEC Detections */}
      <div className="card mb-0" style={{ padding: "18px 20px" }}>
        <div className="row between" style={{ alignItems: "center", marginBottom: 14 }}>
          <div>
            <div style={{ fontSize: 11, fontWeight: 700, letterSpacing: "0.06em", textTransform: "uppercase", color: "var(--text-3)" }}>
              Detection Engine
            </div>
            <h3 style={{ fontSize: 15, fontWeight: 700, margin: 0, color: "var(--text-0)" }}>
              Priority Threat &amp; BEC Radar
            </h3>
          </div>
          <button
            type="button"
            className="btn btn-ghost btn-xs"
            onClick={() => onNavigate("findings")}
          >
            All Findings ({totalFindings}) →
          </button>
        </div>

        {criticalFindings.length > 0 ? (
          <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
            {criticalFindings.map((f: any) => {
              const sevColor =
                f.severity === "critical" ? "#ef4444" : f.severity === "high" ? "#f97316" : "#eab308";
              const meta = classifyFindingBadge(f);
              let emailCount = 0;
              try {
                emailCount = JSON.parse(f.email_ids || "[]").length;
              } catch {
                emailCount = 0;
              }

              return (
                <button
                  key={f.id}
                  type="button"
                  onClick={() => onNavigate("findings")}
                  style={{
                    width: "100%",
                    textAlign: "left",
                    padding: "10px 12px",
                    background: "rgba(15, 23, 42, 0.58)",
                    borderRadius: "var(--r-xs)",
                    border: "1px solid rgba(148, 163, 184, 0.14)",
                    borderLeft: `3px solid ${sevColor}`,
                    cursor: "pointer",
                    transition: "border-color 0.15s ease",
                  }}
                  onMouseEnter={(e) => (e.currentTarget.style.borderColor = `${sevColor}88`)}
                  onMouseLeave={(e) => {
                    e.currentTarget.style.borderColor = "rgba(148, 163, 184, 0.14)";
                    e.currentTarget.style.borderLeftColor = sevColor;
                  }}
                >
                  <div className="row between" style={{ alignItems: "center", gap: 8, marginBottom: 4 }}>
                    <div className="row gap-2" style={{ alignItems: "center", minWidth: 0, flex: 1 }}>
                      <span
                        className="mono"
                        style={{
                          fontSize: 9.5,
                          fontWeight: 700,
                          padding: "1px 6px",
                          borderRadius: 3,
                          background: `${meta.color}20`,
                          color: meta.color,
                          flexShrink: 0,
                        }}
                      >
                        {meta.tag}
                      </span>
                      <strong
                        style={{
                          fontSize: 12.5,
                          color: "var(--text-0)",
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                          whiteSpace: "nowrap",
                        }}
                      >
                        {f.title}
                      </strong>
                    </div>

                    <div className="row gap-1" style={{ alignItems: "center", flexShrink: 0 }}>
                      {emailCount > 0 && (
                        <span className="mono muted" style={{ fontSize: 10 }}>
                          {emailCount} msg{emailCount === 1 ? "" : "s"}
                        </span>
                      )}
                      <span
                        className={`badge badge-${
                          f.severity === "critical" ? "red" : f.severity === "high" ? "orange" : "yellow"
                        }`}
                        style={{ fontSize: 9.5, textTransform: "uppercase" }}
                      >
                        {f.severity}
                      </span>
                    </div>
                  </div>

                  {f.description && (
                    <div
                      style={{
                        fontSize: 11.5,
                        color: "var(--text-3)",
                        display: "-webkit-box",
                        WebkitLineClamp: 2,
                        WebkitBoxOrient: "vertical",
                        overflow: "hidden",
                        lineHeight: 1.45,
                      }}
                    >
                      {f.description}
                    </div>
                  )}
                </button>
              );
            })}
          </div>
        ) : (
          <div
            className="empty"
            style={{
              padding: "36px 20px",
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              justifyContent: "center",
              gap: 6,
            }}
          >
            <div
              style={{
                width: 36,
                height: 36,
                borderRadius: "50%",
                background: "rgba(16, 185, 129, 0.12)",
                border: "1px solid rgba(16, 185, 129, 0.3)",
                color: "#34d399",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                fontWeight: 800,
                marginBottom: 4,
              }}
            >
              ✓
            </div>
            <div style={{ fontSize: 13, fontWeight: 700, color: "var(--text-0)" }}>
              No High-Severity Detections Flagged
            </div>
            <div className="muted" style={{ fontSize: 11.5, maxWidth: 340, textAlign: "center" }}>
              Click <strong>⚡ Run Forensic Scan</strong> above to evaluate SPF/DKIM/DMARC authentication, BEC cousin domains, Reply-To hijacks, and risky attachments.
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
