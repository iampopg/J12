import { View, FolderFilter, Evidence, Dashboard } from "./types";
import { FooterSignature } from "../../components/FooterSignature";

interface Props {
  sidebarCollapsed: boolean;
  setSidebarCollapsed: (b: boolean) => void;
  overviewOpen: boolean;
  setOverviewOpen: (b: boolean) => void;
  intelligenceOpen: boolean;
  setIntelligenceOpen: (b: boolean) => void;
  emailFolderOpen: boolean;
  setEmailFolderOpen: (b: boolean) => void;
  investigationFolderOpen: boolean;
  setInvestigationFolderOpen: (b: boolean) => void;
  caseManagementOpen: boolean;
  setCaseManagementOpen: (b: boolean) => void;
  helpFolderOpen: boolean;
  setHelpFolderOpen: (b: boolean) => void;
  view: View;
  setView: (v: View) => void;
  folderFilter: FolderFilter;
  setFolderFilter: (f: FolderFilter) => void;
  setActiveEvidenceId: (id: string | null) => void;
  evidence: Evidence[];
  dashboard: Dashboard | null;
  emailCounts: Record<string, number>;
  notesCount: number;
  hasDone: boolean;
  onOpenExport: () => void;
  onOpenDelete: () => void;
}

export function WorkspaceSidebar({
  sidebarCollapsed,
  setSidebarCollapsed,
  overviewOpen,
  setOverviewOpen,
  intelligenceOpen,
  setIntelligenceOpen,
  emailFolderOpen,
  setEmailFolderOpen,
  investigationFolderOpen,
  setInvestigationFolderOpen,
  caseManagementOpen,
  setCaseManagementOpen,
  helpFolderOpen,
  setHelpFolderOpen,
  view,
  setView,
  folderFilter,
  setFolderFilter,
  setActiveEvidenceId,
  evidence,
  dashboard,
  emailCounts,
  notesCount,
  hasDone,
  onOpenExport,
  onOpenDelete,
}: Props) {
  if (sidebarCollapsed) {
    const emailViews: View[] = ["emails", "inbox", "sent", "drafts", "soft_deleted", "spam", "other"];
    const railItems: Array<{
      key: string;
      icon: string;
      label: string;
      active: boolean;
      dot?: boolean;
      danger?: boolean;
      disabled?: boolean;
      onClick: () => void;
    }> = [
      { key: "dashboard", icon: "◫", label: "Case Dashboard", active: view === "dashboard", onClick: () => setView("dashboard") },
      { key: "target", icon: "🎯", label: "Target Dossier", active: view === "target", onClick: () => setView("target") },
      {
        key: "evidence",
        icon: "📥",
        label: `Evidence & Ingest (${evidence.length})`,
        active: view === "evidence",
        dot: evidence.length > 0,
        onClick: () => {
          setActiveEvidenceId(null);
          setView("evidence");
        },
      },
      { key: "sep-1", icon: "", label: "", active: false, onClick: () => {} },
      { key: "artifacts", icon: "🧩", label: "Artifacts Hub", active: view === "artifacts", onClick: () => setView("artifacts") },
      { key: "attachments", icon: "📎", label: "Attachments & Files", active: view === "attachments", onClick: () => setView("attachments") },
      {
        key: "findings",
        icon: "🚨",
        label: `Security Findings (${dashboard?.finding_count || 0})`,
        active: view === "findings",
        dot: Boolean(dashboard && dashboard.finding_count > 0),
        onClick: () => setView("findings"),
      },
      { key: "locker", icon: "🏷️", label: "Tagged Evidence Locker", active: view === "locker", onClick: () => setView("locker") },
      { key: "sep-2", icon: "", label: "", active: false, onClick: () => {} },
      {
        key: "emails",
        icon: "📬",
        label: `Email Messages (${emailCounts.total || 0})`,
        active: emailViews.includes(view),
        onClick: () => {
          setFolderFilter("all");
          setView("emails");
        },
      },
      { key: "search", icon: "🔍", label: "Advanced Search (Ctrl/Cmd+K)", active: view === "search", onClick: () => setView("search") },
      { key: "graph", icon: "🕸️", label: "Network Graph", active: view === "graph", disabled: !hasDone, onClick: () => hasDone && setView("graph") },
      { key: "entities", icon: "👥", label: "Entity Profiles", active: view === "entities", disabled: !hasDone, onClick: () => hasDone && setView("entities") },
      { key: "timeline", icon: "📅", label: "Incident Timeline", active: view === "timeline", disabled: !hasDone, onClick: () => hasDone && setView("timeline") },
      { key: "sep-3", icon: "", label: "", active: false, onClick: () => {} },
      { key: "case_manage", icon: "⚙️", label: "Case Settings", active: view === "case_manage", onClick: () => setView("case_manage") },
      { key: "integrity", icon: "🔒", label: "Verify Evidence Integrity", active: view === "integrity", onClick: () => setView("integrity") },
      { key: "notes", icon: "📝", label: `Case Notes (${notesCount})`, active: view === "notes", dot: notesCount > 0, onClick: () => setView("notes") },
      { key: "report", icon: "📄", label: "Generate Report", active: view === "report", onClick: () => setView("report") },
      { key: "docs", icon: "📖", label: "Documentation", active: view === "docs", onClick: () => setView("docs") },
    ];

    return (
      <nav className="sidebar" aria-label="Case navigation" style={{ width: 56, minWidth: 56 }}>
        <div className="sb-section" style={{ display: "flex", justifyContent: "center", padding: "4px 0 8px" }}>
          <button
            className="sb-toggle"
            onClick={() => setSidebarCollapsed(false)}
            title="Expand Sidebar (Ctrl/Cmd+B)"
            aria-label="Expand sidebar"
          >
            →
          </button>
        </div>
        {railItems.map((item) =>
          item.key.startsWith("sep-") ? (
            <div key={item.key} className="sb-rail-divider" />
          ) : (
            <button
              key={item.key}
              className={`sb-rail-btn ${item.active ? "active" : ""}`}
              onClick={item.onClick}
              disabled={item.disabled}
              title={item.label}
              aria-label={item.label}
              style={{ opacity: item.disabled ? 0.35 : 1 }}
            >
              <span>{item.icon}</span>
              {item.dot && <span className="sb-rail-dot" />}
            </button>
          )
        )}
      </nav>
    );
  }

  return (
    <nav className="sidebar" aria-label="Case navigation" style={{ width: 230, minWidth: 230 }}>
      <div className="sb-section" style={{ display: "flex", justifyContent: "flex-end", padding: "4px 10px" }}>
        <button
          className="sb-toggle"
          onClick={() => setSidebarCollapsed(true)}
          title="Collapse Sidebar (Ctrl/Cmd+B)"
          aria-label="Collapse sidebar"
        >
          ←
        </button>
      </div>

      {/* 1. Case Overview */}
      <div className="sb-folder">
        <div className="sb-folder-header" onClick={() => setOverviewOpen(!overviewOpen)}>
          <span className="sb-folder-arrow">{overviewOpen ? "▼" : "▶"}</span>
          <span className="sb-label" style={{ padding: 0 }}>Case Overview</span>
        </div>
        {overviewOpen && (
          <div className="sb-folder-content">
            <button className={`sb-item ${view === "dashboard" ? "active" : ""}`} onClick={() => setView("dashboard")}>
              <span className="sb-icon">◫</span> Case Dashboard
            </button>
            <button className={`sb-item ${view === "target" ? "active" : ""}`} onClick={() => setView("target")}>
              <span className="sb-icon">🎯</span> Target Dossier
            </button>
          </div>
        )}
      </div>

      {/* 2. Evidence & Ingest Hub */}
      <div style={{ marginBottom: 4 }}>
        <button
          className={`sb-item ${view === "evidence" ? "active" : ""}`}
          onClick={() => {
            setActiveEvidenceId(null);
            setView("evidence");
          }}
          style={{ fontWeight: 600 }}
          title="Evidence Sources & Ingest Hub"
        >
          <span className="sb-icon">📥</span>
          <span>Evidence &amp; Ingest</span>
          {evidence.length > 0 && <span className="sb-count">{evidence.length}</span>}
        </button>
      </div>

      {/* 3. Forensic Intelligence */}
      <div className="sb-folder">
        <div className="sb-folder-header" onClick={() => setIntelligenceOpen(!intelligenceOpen)}>
          <span className="sb-folder-arrow">{intelligenceOpen ? "▼" : "▶"}</span>
          <span className="sb-label" style={{ padding: 0 }}>Forensic Intelligence</span>
        </div>
        {intelligenceOpen && (
          <div className="sb-folder-content">
            <button className={`sb-item ${view === "artifacts" ? "active" : ""}`} onClick={() => setView("artifacts")}>
              <span className="sb-icon">🧩</span> Artifacts Hub
            </button>
            <button className={`sb-item ${view === "attachments" ? "active" : ""}`} onClick={() => setView("attachments")}>
              <span className="sb-icon">📎</span> Attachments &amp; Files
            </button>
            <button className={`sb-item ${view === "findings" ? "active" : ""}`} onClick={() => setView("findings")}>
              <span className="sb-icon">🚨</span> Security Findings
              {dashboard && dashboard.finding_count > 0 && (
                <span className="sb-count" style={{ background: "rgba(239, 68, 68, 0.2)", borderColor: "rgba(239, 68, 68, 0.4)", color: "#fca5a5" }}>
                  {dashboard.finding_count}
                </span>
              )}
            </button>
            <button className={`sb-item ${view === "locker" ? "active" : ""}`} onClick={() => setView("locker")}>
              <span className="sb-icon">🏷️</span> Evidence Locker
            </button>
          </div>
        )}
      </div>

      {/* 4. Email Messages */}
      <div className="sb-folder">
        <div className="sb-folder-header" onClick={() => setEmailFolderOpen(!emailFolderOpen)}>
          <span className="sb-folder-arrow">{emailFolderOpen ? "▼" : "▶"}</span>
          <span className="sb-label" style={{ padding: 0 }}>Email Messages</span>
        </div>
        {emailFolderOpen && (
          <div className="sb-folder-content">
            <button className={`sb-item ${folderFilter === "all" && view === "emails" ? "active" : ""}`} onClick={() => { setFolderFilter("all"); setView("emails"); }} style={{ opacity: hasDone ? 1 : 0.45 }}>
              <span className="sb-icon">📬</span> All Emails
              <span className="sb-count">{emailCounts.total || 0}</span>
            </button>
            <button className={`sb-item ${folderFilter === "inbox" && (view === "inbox" || view === "emails") ? "active" : ""}`} onClick={() => { setFolderFilter("inbox"); setView("inbox"); }} style={{ opacity: hasDone ? 1 : 0.45 }}>
              <span className="sb-icon">📥</span> Inbox
              <span className="sb-count">{emailCounts.inbox || 0}</span>
            </button>
            <button className={`sb-item ${folderFilter === "sent" && (view === "sent" || view === "emails") ? "active" : ""}`} onClick={() => { setFolderFilter("sent"); setView("sent"); }} style={{ opacity: hasDone ? 1 : 0.45 }}>
              <span className="sb-icon">📤</span> Sent
              <span className="sb-count">{emailCounts.sent || 0}</span>
            </button>
            <button className={`sb-item ${folderFilter === "drafts" && (view === "drafts" || view === "emails") ? "active" : ""}`} onClick={() => { setFolderFilter("drafts"); setView("drafts"); }} style={{ opacity: hasDone ? 1 : 0.45 }}>
              <span className="sb-icon">📝</span> Drafts
              <span className="sb-count">{emailCounts.drafts || 0}</span>
            </button>
            <button className={`sb-item ${folderFilter === "soft_deleted" && (view === "soft_deleted" || view === "emails") ? "active" : ""}`} onClick={() => { setFolderFilter("soft_deleted"); setView("soft_deleted"); }} style={{ opacity: hasDone ? 1 : 0.45 }}>
              <span className="sb-icon">🗑️</span> Deleted (Bin)
              <span className="sb-count">{emailCounts.soft_deleted || 0}</span>
            </button>
            <button className={`sb-item ${folderFilter === "spam" && (view === "spam" || view === "emails") ? "active" : ""}`} onClick={() => { setFolderFilter("spam"); setView("spam"); }} style={{ opacity: hasDone ? 1 : 0.45 }}>
              <span className="sb-icon">⚠️</span> Spam / Junk
              <span className="sb-count">{emailCounts.spam || 0}</span>
            </button>
            <button className={`sb-item ${folderFilter === "other" && (view === "other" || view === "emails") ? "active" : ""}`} onClick={() => { setFolderFilter("other"); setView("other"); }} style={{ opacity: hasDone ? 1 : 0.45 }}>
              <span className="sb-icon">📁</span> Other Folders
              <span className="sb-count">{emailCounts.other || 0}</span>
            </button>
          </div>
        )}
      </div>

      {/* 5. Investigation & Graph */}
      <div className="sb-folder">
        <div className="sb-folder-header" onClick={() => setInvestigationFolderOpen(!investigationFolderOpen)}>
          <span className="sb-folder-arrow">{investigationFolderOpen ? "▼" : "▶"}</span>
          <span className="sb-label" style={{ padding: 0 }}>Investigation &amp; Graph</span>
        </div>
        {investigationFolderOpen && (
          <div className="sb-folder-content">
            <button className={`sb-item ${view === "search" ? "active" : ""}`} onClick={() => setView("search")}>
              <span className="sb-icon">🔍</span> Advanced Search
            </button>
            <button className={`sb-item ${view === "graph" ? "active" : ""}`} onClick={() => hasDone && setView("graph")} style={{ opacity: hasDone ? 1 : 0.45 }}>
              <span className="sb-icon">🕸️</span> Network Graph
            </button>
            <button className={`sb-item ${view === "entities" ? "active" : ""}`} onClick={() => hasDone && setView("entities")} style={{ opacity: hasDone ? 1 : 0.45 }}>
              <span className="sb-icon">👥</span> Entity Profiles
            </button>
            <button className={`sb-item ${view === "timeline" ? "active" : ""}`} onClick={() => hasDone && setView("timeline")} style={{ opacity: hasDone ? 1 : 0.45 }}>
              <span className="sb-icon">📅</span> Incident Timeline
            </button>
          </div>
        )}
      </div>

      {/* 6. Case Management */}
      <div className="sb-folder">
        <div className="sb-folder-header" onClick={() => setCaseManagementOpen(!caseManagementOpen)}>
          <span className="sb-folder-arrow">{caseManagementOpen ? "▼" : "▶"}</span>
          <span className="sb-label" style={{ padding: 0 }}>Case Management</span>
        </div>
        {caseManagementOpen && (
          <div className="sb-folder-content">
            <button className={`sb-item ${view === "case_manage" ? "active" : ""}`} onClick={() => setView("case_manage")}>
              <span className="sb-icon">⚙️</span> Case Settings
            </button>
            <button className={`sb-item ${view === "custody" ? "active" : ""}`} onClick={() => setView("custody")}>
              <span className="sb-icon">📋</span> Chain of Custody
            </button>
            <button className={`sb-item ${view === "integrity" ? "active" : ""}`} onClick={() => setView("integrity")}>
              <span className="sb-icon">🔒</span> Verify Integrity
            </button>
            <button className={`sb-item ${view === "notes" ? "active" : ""}`} onClick={() => setView("notes")}>
              <span className="sb-icon">📝</span> Case Notes
              {notesCount > 0 && <span className="sb-count">{notesCount}</span>}
            </button>
            <button className={`sb-item ${view === "report" ? "active" : ""}`} onClick={() => setView("report")}>
              <span className="sb-icon">📄</span> Generate Report
            </button>
            <button className="sb-item" style={{ opacity: 0.5, cursor: "not-allowed" }} disabled title="Coming Soon">
              <span className="sb-icon">🤖</span> AI Setup
              <span className="sb-count badge-gray">Soon</span>
            </button>
            <button className="sb-item" onClick={onOpenExport}>
              <span className="sb-icon">📦</span> Export Case
            </button>
            <button className="sb-item" style={{ color: "#f87171" }} onClick={onOpenDelete}>
              <span className="sb-icon">🗑️</span> Delete Case
            </button>
          </div>
        )}
      </div>

      {/* 7. Help */}
      <div className="sb-folder">
        <div className="sb-folder-header" onClick={() => setHelpFolderOpen(!helpFolderOpen)}>
          <span className="sb-folder-arrow">{helpFolderOpen ? "▼" : "▶"}</span>
          <span className="sb-label" style={{ padding: 0 }}>Help</span>
        </div>
        {helpFolderOpen && (
          <div className="sb-folder-content">
            <button className={`sb-item ${view === "docs" ? "active" : ""}`} onClick={() => setView("docs")}>
              <span className="sb-icon">📖</span> Documentation
            </button>
          </div>
        )}
      </div>

      <FooterSignature compact style={{ marginTop: "auto" }} />
    </nav>
  );
}
