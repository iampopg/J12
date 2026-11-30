import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ReportSection,
  Exhibit,
  ReportData,
  REPORT_SECTIONS,
} from "./report/types";
import { ReportDossierPreview } from "./report/ReportDossierPreview";
import { ExhibitPickerModal } from "./report/ExhibitPickerModal";

interface CaseOption {
  id: string;
  title: string;
  case_number: string;
}

interface EvidenceOption {
  id: string;
  filename: string;
  format: string;
  message_count: number;
}

export function ReportView({
  caseId,
  caseData,
  evidenceFilter,
}: {
  caseId: string;
  caseData: any;
  evidenceFilter?: string | null;
}) {
  const [selectedCaseId, setSelectedCaseId] = useState<string>(caseId);
  const [selectedEvidenceId, setSelectedEvidenceId] = useState<string>(evidenceFilter || "all");
  const [allCases, setAllCases] = useState<CaseOption[]>([]);
  const [caseSources, setCaseSources] = useState<EvidenceOption[]>([]);

  const [sections, setSections] = useState<ReportSection[]>(REPORT_SECTIONS);
  const [showSectionFilter, setShowSectionFilter] = useState(false);
  const [reportData, setReportData] = useState<ReportData | null>(null);
  const [exhibits, setExhibits] = useState<Exhibit[]>([]);
  const [showExhibitPicker, setShowExhibitPicker] = useState(false);
  const [loading, setLoading] = useState(true);
  const [exporting, setExporting] = useState(false);
  const [toastMessage, setToastMessage] = useState<string | null>(null);

  const showToast = (msg: string) => {
    setToastMessage(msg);
    setTimeout(() => setToastMessage(null), 3500);
  };

  useEffect(() => {
    setSelectedCaseId(caseId);
    setSelectedEvidenceId(evidenceFilter || "all");
  }, [caseId, evidenceFilter]);

  // Load all investigations so examiner can select any investigation directly in Report
  useEffect(() => {
    invoke<CaseOption[]>("case_list")
      .then((list) => setAllCases(list || []))
      .catch(() => {});
  }, []);

  // Load exhibits and evidence containers for the selected investigation
  useEffect(() => {
    try {
      const saved = localStorage.getItem(`j12_exhibits_${selectedCaseId}`);
      setExhibits(saved ? JSON.parse(saved) : []);
    } catch {
      setExhibits([]);
    }

    invoke<EvidenceOption[]>("evidence_list", { input: { case_id: selectedCaseId } })
      .then((evs) => setCaseSources(evs || []))
      .catch(() => setCaseSources([]));
  }, [selectedCaseId]);

  const loadReportData = useCallback(async () => {
    setLoading(true);
    try {
      const data = await invoke<ReportData>("generate_report_data", {
        input: {
          case_id: selectedCaseId,
          evidence_id: selectedEvidenceId === "all" ? undefined : selectedEvidenceId,
        },
      });
      setReportData(data);
    } catch (e) {
      console.error("Failed to load report data:", e);
    } finally {
      setLoading(false);
    }
  }, [selectedCaseId, selectedEvidenceId]);

  useEffect(() => {
    loadReportData();
  }, [loadReportData]);

  useEffect(() => {
    try {
      localStorage.setItem(`j12_exhibits_${selectedCaseId}`, JSON.stringify(exhibits));
    } catch {}
  }, [selectedCaseId, exhibits]);

  const toggleSection = (id: string) => {
    setSections((prev) =>
      prev.map((s) => (s.id === id ? { ...s, enabled: !s.enabled } : s))
    );
  };

  const handlePickExhibitEmail = (email: any) => {
    const newEx: Exhibit = {
      id: `exhibit_${Date.now()}`,
      exhibit_number: `EXHIBIT-${String.fromCharCode(65 + exhibits.length)}`,
      email_id: email.id,
      from_addr: email.from_addr,
      from_display: email.from_display || null,
      subject: email.subject || "(no subject)",
      date_sent: email.date_sent || "",
      sha256: email.message_id || email.id,
      notes: "Marked during forensic examination",
    };
    setExhibits((prev) => [...prev, newEx]);
    showToast(`✓ Added ${newEx.exhibit_number}`);
  };

  const handleExportDossier = async () => {
    setExporting(true);
    try {
      const savedPath = await invoke<string>("export_report_pdf", {
        caseId: selectedCaseId,
        evidenceId: selectedEvidenceId === "all" ? null : selectedEvidenceId,
        sections: sections.filter((s) => s.enabled).map((s) => s.id),
        exhibits,
      });
      showToast(`✓ Exported J12 Dossier to Downloads: ${savedPath}`);
    } catch (e: any) {
      console.error(e);
      showToast(`❌ Export error: ${e}`);
    } finally {
      setExporting(false);
    }
  };

  const enabledSections = new Set(sections.filter((s) => s.enabled).map((s) => s.id));
  const activeSourceObj = caseSources.find((s) => s.id === selectedEvidenceId);
  const scopeLabel = activeSourceObj
    ? `${activeSourceObj.filename} (${activeSourceObj.format.toUpperCase()})`
    : `Complete Investigation (${caseSources.length} source${caseSources.length === 1 ? "" : "s"})`;

  return (
    <div>
      {toastMessage && (
        <div
          className="card report-no-print"
          style={{
            position: "fixed",
            bottom: 24,
            right: 24,
            zIndex: 9999,
            background: "#0f172a",
            border: "1px solid #22c55e",
            color: "#4ade80",
            padding: "10px 18px",
            fontWeight: 600,
            fontSize: 12.5,
            boxShadow: "0 10px 25px rgba(0,0,0,0.55)",
          }}
        >
          {toastMessage}
        </div>
      )}

      {/* Report Control & Investigation Selector Toolbar (Hidden When Printing) */}
      <div className="card mb-4 report-no-print" style={{ padding: "16px 20px" }}>
        <div className="row between" style={{ flexWrap: "wrap", gap: 14, marginBottom: 14 }}>
          <div>
            <h2 style={{ fontSize: 20, fontWeight: 800, color: "var(--text-0)", margin: 0 }}>
              Investigation Report
            </h2>
            <p className="muted" style={{ fontSize: 12, margin: "3px 0 0" }}>
              Multi-page forensic dossier starting with the J12 Cover Page and J12 seal on every page across the selected investigation.
            </p>
          </div>

          <div className="row gap-2" style={{ flexWrap: "wrap" }}>
            <button
              type="button"
              className="btn btn-ghost btn-sm"
              onClick={() => setShowExhibitPicker(true)}
            >
              + Mark Exhibit ({exhibits.length})
            </button>
            <button
              type="button"
              className={`btn btn-sm ${showSectionFilter ? "btn-primary" : "btn-ghost"}`}
              onClick={() => setShowSectionFilter(!showSectionFilter)}
            >
              ⚙️ Sections ({enabledSections.size}/{sections.length})
            </button>
            <button
              type="button"
              className="btn btn-ghost btn-sm"
              disabled={exporting}
              onClick={handleExportDossier}
              title="Export standalone multi-page HTML dossier with embedded J12 logos to Downloads"
            >
              {exporting ? "Exporting..." : "📥 Export HTML Dossier"}
            </button>
            <button
              type="button"
              className="btn btn-primary btn-sm"
              onClick={() => window.print()}
            >
              🖨️ Print / Save PDF
            </button>
          </div>
        </div>

        {/* Investigation & Evidence Scope Selectors */}
        <div className="grid-2" style={{ gap: 12 }}>
          <div>
            <label className="label" style={{ fontSize: 11, marginBottom: 4 }}>
              Select Investigation
            </label>
            <select
              className="input"
              value={selectedCaseId}
              onChange={(e) => {
                setSelectedCaseId(e.target.value);
                setSelectedEvidenceId("all");
              }}
            >
              {allCases.map((c) => (
                <option key={c.id} value={c.id}>
                  #{c.case_number} — {c.title}
                </option>
              ))}
            </select>
          </div>

          <div>
            <label className="label" style={{ fontSize: 11, marginBottom: 4 }}>
              Evidence Scope
            </label>
            <select
              className="input"
              value={selectedEvidenceId}
              onChange={(e) => setSelectedEvidenceId(e.target.value)}
            >
              <option value="all">
                Entire Investigation ({caseSources.length} Evidence Source{caseSources.length === 1 ? "" : "s"})
              </option>
              {caseSources.map((ev) => (
                <option key={ev.id} value={ev.id}>
                  {ev.filename} ({ev.format.toUpperCase()} · {ev.message_count.toLocaleString()} msgs)
                </option>
              ))}
            </select>
          </div>
        </div>

        {/* Optional Section Checkboxes + Exhibit Quick Strip */}
        {showSectionFilter && (
          <div
            style={{
              marginTop: 14,
              paddingTop: 12,
              borderTop: "1px solid var(--border)",
              display: "grid",
              gridTemplateColumns: "repeat(auto-fit, minmax(240px, 1fr))",
              gap: 8,
            }}
          >
            {sections.map((s) => (
              <label
                key={s.id}
                style={{
                  display: "flex",
                  alignItems: "center",
                  gap: 8,
                  padding: "6px 10px",
                  borderRadius: "var(--r-xs)",
                  background: "var(--bg-2)",
                  border: "1px solid var(--border)",
                  fontSize: 12,
                  cursor: "pointer",
                }}
              >
                <input
                  type="checkbox"
                  checked={s.enabled}
                  onChange={() => toggleSection(s.id)}
                />
                <span>{s.title}</span>
              </label>
            ))}
          </div>
        )}
      </div>

      {/* Paginated Multi-Page J12 Forensic Dossier */}
      {loading ? (
        <div className="card empty">
          <span className="spinner" style={{ marginRight: 10 }} /> Compiling complete J12 investigation dossier...
        </div>
      ) : (
        <ReportDossierPreview
          reportData={reportData}
          caseData={selectedCaseId === caseId ? caseData : reportData?.case_info}
          scopeLabel={scopeLabel}
          enabledSections={enabledSections}
          exhibits={exhibits}
        />
      )}

      {showExhibitPicker && (
        <ExhibitPickerModal
          caseId={selectedCaseId}
          existingEmailIds={new Set(exhibits.map((e) => e.email_id))}
          onSelect={handlePickExhibitEmail}
          onClose={() => setShowExhibitPicker(false)}
        />
      )}
    </div>
  );
}
