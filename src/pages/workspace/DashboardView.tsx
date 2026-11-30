import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Dashboard, Evidence, Case, View } from "./types";
import { DashboardHeader } from "./dashboard/DashboardHeader";
import { DashboardKpis } from "./dashboard/DashboardKpis";
import { DashboardThreatRadar } from "./dashboard/DashboardThreatRadar";
import { DashboardFolderTally, DailyTimelinePoint } from "./dashboard/DashboardFolderTally";
import { DashboardEvidenceLedger } from "./dashboard/DashboardEvidenceLedger";

interface Props {
  data: Dashboard;
  evidence: Evidence[];
  caseData: Case | null;
  caseId: string;
  evidenceFilter?: string | null;
  onNavigate: (view: View) => void;
  onNavigateEntity?: (email?: string) => void;
  onRefresh: () => void;
  onSwitchCase?: () => void;
}

export function DashboardView({
  data,
  evidence,
  caseData,
  caseId,
  evidenceFilter,
  onNavigate,
  onNavigateEntity,
  onRefresh,
  onSwitchCase,
}: Props) {
  const [criticalFindings, setCriticalFindings] = useState<any[]>([]);
  const [targetPartners, setTargetPartners] = useState<any[]>([]);
  const [timeline, setTimeline] = useState<DailyTimelinePoint[]>([]);
  const [analyzing, setAnalyzing] = useState(false);
  const [scanMessage, setScanMessage] = useState<string | null>(null);

  useEffect(() => {
    invoke<any[]>("findings_list", {
      input: { case_id: caseId, evidence_id: evidenceFilter || undefined },
    })
      .then((res) => {
        const sorted = [...(res || [])].sort((a, b) => {
          const rank: Record<string, number> = { critical: 0, high: 1, medium: 2, low: 3 };
          return (rank[a.severity] ?? 4) - (rank[b.severity] ?? 4);
        });
        setCriticalFindings(sorted.slice(0, 5));
      })
      .catch(() => setCriticalFindings([]));

    invoke<any>("timeline_data", {
      input: { case_id: caseId, evidence_id: evidenceFilter || undefined },
    })
      .then((res) => {
        setTimeline(Array.isArray(res?.daily) ? res.daily : []);
      })
      .catch(() => setTimeline([]));

    if (caseData?.target_email) {
      invoke<any>("entity_dive", {
        input: {
          case_id: caseId,
          email_address: caseData.target_email,
          evidence_id: evidenceFilter || undefined,
        },
      })
        .then((res) => {
          if (res?.top_sent_to || res?.top_received_from) {
            const combined = [...(res.top_sent_to || []), ...(res.top_received_from || [])];
            setTargetPartners(combined.slice(0, 5));
          } else {
            setTargetPartners([]);
          }
        })
        .catch(() => setTargetPartners([]));
    } else {
      setTargetPartners([]);
    }
  }, [caseId, caseData?.target_email, evidenceFilter, data.email_count, data.finding_count]);

  const totalFindings =
    (data.severity_breakdown?.critical || 0) +
    (data.severity_breakdown?.high || 0) +
    (data.severity_breakdown?.medium || 0) +
    (data.severity_breakdown?.low || 0);

  const handleRunAnalysis = async () => {
    setAnalyzing(true);
    setScanMessage(null);
    try {
      await invoke("run_analysis", { input: { case_id: caseId } });
      onRefresh();
      setScanMessage("✓ Forensic scan completed — threat findings & scores updated");
      setTimeout(() => setScanMessage(null), 4000);
    } catch (e) {
      console.error("Analysis failed:", e);
      setScanMessage(`Scan error: ${e}`);
    } finally {
      setAnalyzing(false);
    }
  };

  const isEmptyCase = evidence.length === 0 && data.email_count === 0;

  return (
    <div style={{ maxWidth: 1440, margin: "0 auto", paddingBottom: 36 }}>
      {/* 1. Command Masthead & Case Metadata */}
      <DashboardHeader
        caseData={caseData}
        data={data}
        analyzing={analyzing}
        scanMessage={scanMessage}
        onRunAnalysis={handleRunAnalysis}
        onRefresh={onRefresh}
        onNavigate={onNavigate}
        onSwitchCase={onSwitchCase}
      />

      {/* Empty-Case Acquisition Launchpad (stays right on Dashboard instead of redirecting away) */}
      {isEmptyCase && (
        <div
          className="card"
          style={{
            marginBottom: 18,
            padding: "22px 24px",
            background: "linear-gradient(135deg, rgba(37, 99, 235, 0.12) 0%, rgba(15, 23, 42, 0.9) 100%)",
            border: "1px solid rgba(59, 130, 246, 0.3)",
          }}
        >
          <div className="row between" style={{ flexWrap: "wrap", gap: 14, marginBottom: 14 }}>
            <div>
              <div style={{ fontSize: 11, fontWeight: 700, letterSpacing: "0.07em", textTransform: "uppercase", color: "#60a5fa", marginBottom: 4 }}>
                Ready for Evidence Acquisition
              </div>
              <h3 style={{ fontSize: 16, fontWeight: 700, color: "var(--text-0)", margin: 0 }}>
                Ingest Your First Mailbox Source to Populate This Command Dashboard
              </h3>
            </div>
            <button
              type="button"
              className="btn btn-primary btn-sm"
              onClick={() => onNavigate("evidence")}
            >
              Open Acquisition Hub →
            </button>
          </div>

          <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(220px, 1fr))", gap: 12 }}>
            {[
              {
                title: "Mailbox Containers & Archives",
                desc: "Drop or browse Outlook .PST/.OST/.MSG, .MBOX, .EML/.EMLX, or .ZIP exports with SHA-256 sealing.",
              },
              {
                title: "Mounted Disk Image & Mobile",
                desc: "Scan mounted E01/DD/VHD drives, KAPE folders, or Android/iOS mail client extractions across all OSes.",
              },
              {
                title: "Live IMAP / POP3 Streaming",
                desc: "Stream cloud or enterprise mailboxes directly over TLS with incremental deduplication.",
              },
            ].map((item) => (
              <button
                key={item.title}
                type="button"
                onClick={() => onNavigate("evidence")}
                style={{
                  textAlign: "left",
                  padding: "12px 14px",
                  borderRadius: "var(--r-sm)",
                  background: "rgba(15, 23, 42, 0.72)",
                  border: "1px solid rgba(148, 163, 184, 0.16)",
                  cursor: "pointer",
                }}
              >
                <div style={{ fontSize: 13, fontWeight: 700, color: "var(--text-0)", marginBottom: 4 }}>
                  {item.title}
                </div>
                <div className="muted" style={{ fontSize: 11.5, lineHeight: 1.45 }}>
                  {item.desc}
                </div>
              </button>
            ))}
          </div>
        </div>
      )}

      {/* 2. 6-Card Forensic Telemetry Strip */}
      <DashboardKpis data={data} totalFindings={totalFindings} onNavigate={onNavigate} />

      {/* 3. Temporal Volume & Anomaly Chart + Proportional Folder Distribution */}
      <DashboardFolderTally
        data={data}
        timeline={timeline}
        totalFindings={totalFindings}
        onNavigate={onNavigate}
      />

      {/* 4. Subject Intelligence & Priority BEC / Threat Radar */}
      <DashboardThreatRadar
        caseData={caseData}
        evidence={evidence}
        targetPartners={
          targetPartners.length > 0
            ? targetPartners
            : (data.top_correspondents || []).map((c) => ({
                email: c.email,
                display_name: c.email,
                count: (c.sent || 0) + (c.received || 0) || 1,
              }))
        }
        criticalFindings={criticalFindings}
        totalFindings={totalFindings}
        onNavigate={onNavigate}
        onNavigateEntity={onNavigateEntity}
      />

      {/* 5. Cryptographic Provenance & Evidence Ledger */}
      <DashboardEvidenceLedger evidence={evidence} onNavigate={onNavigate} />
    </div>
  );
}
