import {
  ResponsiveContainer,
  AreaChart,
  Area,
  XAxis,
  YAxis,
  Tooltip,
  CartesianGrid,
} from "recharts";
import { Dashboard, View } from "../types";

export interface DailyTimelinePoint {
  date: string;
  total: number;
  sent: number;
  received: number;
  high_risk: number;
  deleted: number;
}

interface Props {
  data: Dashboard;
  timeline: DailyTimelinePoint[];
  totalFindings: number;
  onNavigate: (view: View) => void;
}

export function DashboardFolderTally({ data, timeline, totalFindings, onNavigate }: Props) {
  const totalEmails = Math.max(data.email_count, 1);

  const folders = [
    { label: "Inbox", count: data.inbox_count, color: "#3b82f6", view: "inbox" as View },
    { label: "Sent Items", count: data.sent_count, color: "#10b981", view: "sent" as View },
    { label: "Deleted / Trash", count: data.soft_deleted_count, color: "#f43f5e", view: "soft_deleted" as View },
    { label: "Spam / Junk", count: data.spam_count, color: "#f59e0b", view: "spam" as View },
    { label: "Drafts", count: data.drafts_count, color: "#a855f7", view: "drafts" as View },
    { label: "Other Folders", count: data.other_count, color: "#64748b", view: "other" as View },
  ];

  const severities = [
    { label: "Critical", value: data.severity_breakdown?.critical || 0, color: "#ef4444" },
    { label: "High", value: data.severity_breakdown?.high || 0, color: "#f97316" },
    { label: "Medium", value: data.severity_breakdown?.medium || 0, color: "#eab308" },
    { label: "Low", value: data.severity_breakdown?.low || 0, color: "#22c55e" },
  ];

  const peakDay =
    timeline.length > 0
      ? timeline.reduce((best, cur) => (cur.total > best.total ? cur : best), timeline[0])
      : null;

  const chartData =
    timeline.length > 90
      ? timeline.filter((_, i) => i % Math.ceil(timeline.length / 90) === 0 || i === timeline.length - 1)
      : timeline;

  return (
    <div
      style={{
        display: "grid",
        gridTemplateColumns: "repeat(auto-fit, minmax(380px, 1fr))",
        gap: 16,
        marginBottom: 18,
      }}
    >
      {/* Left: Communication Volume & Anomaly Timeline */}
      <div
        className="card mb-0"
        style={{
          padding: "18px 20px",
          display: "flex",
          flexDirection: "column",
          justifyContent: "space-between",
          minHeight: 300,
        }}
      >
        <div className="row between" style={{ alignItems: "flex-start", marginBottom: 12, gap: 10 }}>
          <div>
            <div
              style={{
                fontSize: 11,
                fontWeight: 700,
                letterSpacing: "0.06em",
                textTransform: "uppercase",
                color: "var(--text-3)",
                marginBottom: 2,
              }}
            >
              Temporal Velocity
            </div>
            <h3 style={{ fontSize: 15, fontWeight: 700, margin: 0, color: "var(--text-0)" }}>
              Message Volume &amp; High-Risk Activity
            </h3>
          </div>

          <div className="row gap-2" style={{ alignItems: "center" }}>
            {peakDay && peakDay.total > 0 && (
              <span
                className="mono"
                style={{
                  fontSize: 10.5,
                  padding: "3px 8px",
                  borderRadius: "var(--r-xs)",
                  background: "rgba(59, 130, 246, 0.12)",
                  color: "#93c5fd",
                }}
              >
                Peak: {peakDay.total} ({peakDay.date})
              </span>
            )}
            <button
              type="button"
              className="btn btn-ghost btn-xs"
              onClick={() => onNavigate("timeline")}
            >
              Timeline →
            </button>
          </div>
        </div>

        {chartData.length > 0 ? (
          <div style={{ width: "100%", height: 215 }}>
            <ResponsiveContainer width="100%" height="100%">
              <AreaChart data={chartData} margin={{ top: 8, right: 8, left: -18, bottom: 0 }}>
                <defs>
                  <linearGradient id="dashVolGrad" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="5%" stopColor="#3b82f6" stopOpacity={0.38} />
                    <stop offset="95%" stopColor="#3b82f6" stopOpacity={0.0} />
                  </linearGradient>
                  <linearGradient id="dashRiskGrad" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="5%" stopColor="#ef4444" stopOpacity={0.45} />
                    <stop offset="95%" stopColor="#ef4444" stopOpacity={0.0} />
                  </linearGradient>
                </defs>
                <CartesianGrid strokeDasharray="3 3" stroke="rgba(148,163,184,0.1)" vertical={false} />
                <XAxis
                  dataKey="date"
                  tick={{ fill: "#8494ab", fontSize: 10 }}
                  tickLine={false}
                  axisLine={{ stroke: "rgba(148,163,184,0.15)" }}
                  minTickGap={28}
                />
                <YAxis
                  tick={{ fill: "#8494ab", fontSize: 10 }}
                  tickLine={false}
                  axisLine={false}
                  allowDecimals={false}
                />
                <Tooltip
                  contentStyle={{
                    background: "#0f172a",
                    border: "1px solid rgba(148,163,184,0.25)",
                    borderRadius: 6,
                    fontSize: 11.5,
                    color: "#f8fafc",
                  }}
                />
                <Area
                  type="monotone"
                  dataKey="total"
                  name="Total Messages"
                  stroke="#3b82f6"
                  strokeWidth={2}
                  fill="url(#dashVolGrad)"
                />
                <Area
                  type="monotone"
                  dataKey="high_risk"
                  name="High-Risk (>50)"
                  stroke="#ef4444"
                  strokeWidth={1.75}
                  fill="url(#dashRiskGrad)"
                />
              </AreaChart>
            </ResponsiveContainer>
          </div>
        ) : (
          <div
            className="empty"
            style={{
              height: 200,
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              justifyContent: "center",
              gap: 6,
            }}
          >
            <div style={{ fontSize: 13, fontWeight: 600, color: "var(--text-1)" }}>
              No timestamped communications indexed yet
            </div>
            <div className="muted" style={{ fontSize: 11.5 }}>
              Ingest mailbox evidence to visualize message velocity and risk spikes over time.
            </div>
          </div>
        )}

        <div className="row gap-4" style={{ marginTop: 8, fontSize: 11, color: "var(--text-3)" }}>
          <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
            <span style={{ width: 8, height: 8, borderRadius: 2, background: "#3b82f6" }} /> Total Volume
          </span>
          <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
            <span style={{ width: 8, height: 8, borderRadius: 2, background: "#ef4444" }} /> High-Risk Flagged
          </span>
        </div>
      </div>

      {/* Right: Mailbox Taxonomy & Threat Severity Posture */}
      <div
        className="card mb-0"
        style={{
          padding: "18px 20px",
          display: "flex",
          flexDirection: "column",
          justifyContent: "space-between",
        }}
      >
        <div>
          <div className="row between" style={{ alignItems: "center", marginBottom: 12 }}>
            <div>
              <div
                style={{
                  fontSize: 11,
                  fontWeight: 700,
                  letterSpacing: "0.06em",
                  textTransform: "uppercase",
                  color: "var(--text-3)",
                  marginBottom: 2,
                }}
              >
                Corpus Breakdown
              </div>
              <h3 style={{ fontSize: 15, fontWeight: 700, margin: 0, color: "var(--text-0)" }}>
                Mailbox Folder Distribution
              </h3>
            </div>
            <span className="mono muted" style={{ fontSize: 11 }}>
              {data.email_count.toLocaleString()} msgs
            </span>
          </div>

          <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
            {folders.map((f) => {
              const pct = data.email_count > 0 ? Math.round((f.count / totalEmails) * 100) : 0;
              return (
                <button
                  key={f.label}
                  type="button"
                  onClick={() => onNavigate(f.view)}
                  style={{
                    width: "100%",
                    background: "rgba(15, 23, 42, 0.55)",
                    border: "1px solid rgba(148, 163, 184, 0.12)",
                    borderRadius: "var(--r-xs)",
                    padding: "7px 10px",
                    cursor: "pointer",
                    textAlign: "left",
                    transition: "border-color 0.15s ease",
                  }}
                  onMouseEnter={(e) => (e.currentTarget.style.borderColor = `${f.color}88`)}
                  onMouseLeave={(e) => (e.currentTarget.style.borderColor = "rgba(148, 163, 184, 0.12)")}
                >
                  <div className="row between" style={{ fontSize: 12, marginBottom: 4 }}>
                    <span style={{ fontWeight: 600, color: "var(--text-1)", display: "inline-flex", alignItems: "center", gap: 7 }}>
                      <span style={{ width: 7, height: 7, borderRadius: "50%", background: f.color }} />
                      {f.label}
                    </span>
                    <span className="mono" style={{ fontSize: 11.5, color: "var(--text-0)", fontVariantNumeric: "tabular-nums" }}>
                      <strong>{f.count.toLocaleString()}</strong>{" "}
                      <span className="muted" style={{ fontSize: 10.5 }}>({pct}%)</span>
                    </span>
                  </div>
                  <div style={{ height: 4, background: "rgba(148,163,184,0.1)", borderRadius: 2, overflow: "hidden" }}>
                    <div
                      style={{
                        width: `${Math.max(pct, f.count > 0 ? 3 : 0)}%`,
                        height: "100%",
                        background: f.color,
                        borderRadius: 2,
                      }}
                    />
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        {/* Severity Posture Strip */}
        <div
          style={{
            marginTop: 14,
            paddingTop: 12,
            borderTop: "1px solid rgba(148, 163, 184, 0.12)",
          }}
        >
          <div className="row between" style={{ marginBottom: 8, alignItems: "center" }}>
            <span style={{ fontSize: 11, fontWeight: 700, textTransform: "uppercase", letterSpacing: "0.05em", color: "var(--text-3)" }}>
              Severity Posture
            </span>
            <button
              type="button"
              className="btn btn-ghost btn-xs"
              onClick={() => onNavigate("findings")}
            >
              {totalFindings} Findings →
            </button>
          </div>
          <div style={{ display: "grid", gridTemplateColumns: "repeat(4, 1fr)", gap: 6 }}>
            {severities.map((s) => (
              <div
                key={s.label}
                onClick={() => onNavigate("findings")}
                style={{
                  cursor: "pointer",
                  padding: "6px 8px",
                  borderRadius: "var(--r-xs)",
                  background: "rgba(15, 23, 42, 0.65)",
                  border: `1px solid ${s.value > 0 ? `${s.color}44` : "rgba(148,163,184,0.12)"}`,
                  textAlign: "center",
                }}
              >
                <div className="mono" style={{ fontSize: 14, fontWeight: 800, color: s.value > 0 ? s.color : "var(--text-3)" }}>
                  {s.value}
                </div>
                <div style={{ fontSize: 10, color: "var(--text-3)", fontWeight: 600 }}>{s.label}</div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
