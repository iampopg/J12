import { View, FolderFilter, Evidence, Dashboard } from "./types";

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
  onOpenAbout?: () => void;
}

export function WorkspaceSidebar({
  sidebarCollapsed,
  setSidebarCollapsed,
  emailFolderOpen,
  setEmailFolderOpen,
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
  onOpenAbout,
}: Props) {
  const emailViews: View[] = ["emails", "inbox", "sent", "drafts", "soft_deleted", "spam", "other"];
  const isMailActive = emailViews.includes(view);

  if (sidebarCollapsed) {
    const railItems: Array<{
      key: string;
      icon: string;
      label: string;
      active: boolean;
      dot?: boolean;
      disabled?: boolean;
      onClick: () => void;
    }> = [
      { key: "dashboard", icon: "◫", label: "Dashboard (⌘1)", active: view === "dashboard", onClick: () => setView("dashboard") },
      { key: "search", icon: "🔍", label: "Advanced Search (⌘K)", active: view === "search", onClick: () => setView("search") },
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
      {
        key: "emails",
        icon: "📬",
        label: `Messages (${emailCounts.total || 0})`,
        active: isMailActive,
        onClick: () => {
          setFolderFilter("all");
          setView("emails");
        },
      },
      { key: "sep-1", icon: "", label: "", active: false, onClick: () => {} },
      {
        key: "findings",
        icon: "🚨",
        label: `Threat Findings (${dashboard?.finding_count || 0})`,
        active: view === "findings",
        dot: Boolean(dashboard && dashboard.finding_count > 0),
        onClick: () => setView("findings"),
      },
      { key: "artifacts", icon: "🧩", label: "Artifacts", active: view === "artifacts", onClick: () => setView("artifacts") },
      { key: "attachments", icon: "📎", label: "Attachments", active: view === "attachments", onClick: () => setView("attachments") },
      { key: "graph", icon: "🕸️", label: "Network Graph", active: view === "graph", disabled: !hasDone, onClick: () => hasDone && setView("graph") },
      { key: "entities", icon: "👥", label: "Entities", active: view === "entities", disabled: !hasDone, onClick: () => hasDone && setView("entities") },
      { key: "timeline", icon: "📅", label: "Timeline", active: view === "timeline", disabled: !hasDone, onClick: () => hasDone && setView("timeline") },
      { key: "sep-2", icon: "", label: "", active: false, onClick: () => {} },
      { key: "report", icon: "📄", label: "Report", active: view === "report", onClick: () => setView("report") },
      { key: "notes", icon: "📝", label: `Notes (${notesCount})`, active: view === "notes", dot: notesCount > 0, onClick: () => setView("notes") },
      { key: "custody", icon: "📋", label: "Chain of Custody", active: view === "custody", onClick: () => setView("custody") },
      { key: "case_manage", icon: "⚙️", label: "Case Settings", active: view === "case_manage", onClick: () => setView("case_manage") },
      { key: "about", icon: "ⓘ", label: "About J12 & Contribute", active: false, onClick: () => onOpenAbout?.() },
    ];

    return (
      <nav className="sidebar" aria-label="Case navigation" style={{ width: 54, minWidth: 54 }}>
        <div className="sb-section" style={{ display: "flex", justifyContent: "center", padding: "4px 0 6px" }}>
          <button
            className="sb-toggle"
            onClick={() => setSidebarCollapsed(false)}
            title="Expand Sidebar (Ctrl/⌘+B)"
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

  const sectionLabelStyle: React.CSSProperties = {
    fontSize: 10,
    fontWeight: 700,
    letterSpacing: "0.08em",
    textTransform: "uppercase",
    color: "var(--text-3)",
    padding: "10px 12px 4px",
  };

  return (
    <nav className="sidebar" aria-label="Case navigation" style={{ width: 224, minWidth: 224 }}>
      {/* Collapse header */}
      <div className="row between" style={{ padding: "4px 10px 6px 12px", alignItems: "center" }}>
        <span style={{ fontSize: 10, fontWeight: 700, letterSpacing: "0.08em", textTransform: "uppercase", color: "var(--text-3)" }}>
          Navigation
        </span>
        <button
          className="sb-toggle"
          onClick={() => setSidebarCollapsed(true)}
          title="Collapse Sidebar (Ctrl/⌘+B)"
          aria-label="Collapse sidebar"
        >
          ←
        </button>
      </div>

      {/* 1. PRIMARY WORKSPACE (Always Visible — Search & Dashboard Front-and-Center) */}
      <div style={{ display: "flex", flexDirection: "column", gap: 2, padding: "0 6px" }}>
        <button className={`sb-item ${view === "dashboard" ? "active" : ""}`} onClick={() => setView("dashboard")}>
          <span className="sb-icon">◫</span>
          <span>Dashboard</span>
        </button>

        <button
          className={`sb-item ${view === "search" ? "active" : ""}`}
          onClick={() => setView("search")}
          style={{
            fontWeight: 600,
            border: view === "search" ? undefined : "1px solid rgba(59, 130, 246, 0.22)",
            background: view === "search" ? undefined : "rgba(37, 99, 235, 0.08)",
          }}
        >
          <span className="sb-icon">🔍</span>
          <span>Advanced Search</span>
          <span className="sb-count mono" style={{ fontSize: 9.5 }}>⌘K</span>
        </button>

        <button
          className={`sb-item ${view === "evidence" ? "active" : ""}`}
          onClick={() => {
            setActiveEvidenceId(null);
            setView("evidence");
          }}
        >
          <span className="sb-icon">📥</span>
          <span>Evidence &amp; Ingest</span>
          {evidence.length > 0 && <span className="sb-count">{evidence.length}</span>}
        </button>

        {/* Messages + Optional Subfolder Drawer */}
        <div style={{ display: "flex", alignItems: "center", gap: 2 }}>
          <button
            className={`sb-item ${folderFilter === "all" && view === "emails" ? "active" : ""}`}
            style={{ flex: 1 }}
            onClick={() => {
              setFolderFilter("all");
              setView("emails");
            }}
          >
            <span className="sb-icon">📬</span>
            <span>Messages</span>
            <span className="sb-count">{emailCounts.total || 0}</span>
          </button>
          <button
            type="button"
            className="btn btn-ghost btn-xs"
            onClick={() => setEmailFolderOpen(!emailFolderOpen)}
            title={emailFolderOpen ? "Hide folders" : "Show mailbox folders"}
            style={{ padding: "4px 6px", fontSize: 10, color: "var(--text-3)" }}
          >
            {emailFolderOpen ? "▾" : "▸"}
          </button>
        </div>

        {emailFolderOpen && (
          <div style={{ paddingLeft: 14, display: "flex", flexDirection: "column", gap: 1 }}>
            {[
              { id: "inbox" as FolderFilter, v: "inbox" as View, label: "Inbox", count: emailCounts.inbox || 0 },
              { id: "sent" as FolderFilter, v: "sent" as View, label: "Sent", count: emailCounts.sent || 0 },
              { id: "soft_deleted" as FolderFilter, v: "soft_deleted" as View, label: "Deleted / Trash", count: emailCounts.soft_deleted || 0 },
              { id: "spam" as FolderFilter, v: "spam" as View, label: "Spam / Junk", count: emailCounts.spam || 0 },
              { id: "drafts" as FolderFilter, v: "drafts" as View, label: "Drafts", count: emailCounts.drafts || 0 },
              { id: "other" as FolderFilter, v: "other" as View, label: "Other", count: emailCounts.other || 0 },
            ].map((f) => (
              <button
                key={f.id}
                className={`sb-item ${view === f.v ? "active" : ""}`}
                style={{ fontSize: 11.5, padding: "5px 10px" }}
                onClick={() => {
                  setFolderFilter(f.id);
                  setView(f.v);
                }}
              >
                <span>{f.label}</span>
                <span className="sb-count">{f.count}</span>
              </button>
            ))}
          </div>
        )}
      </div>

      {/* 2. ANALYSIS & INTELLIGENCE */}
      <div style={sectionLabelStyle}>Analysis &amp; Triage</div>
      <div style={{ display: "flex", flexDirection: "column", gap: 2, padding: "0 6px" }}>
        <button className={`sb-item ${view === "findings" ? "active" : ""}`} onClick={() => setView("findings")}>
          <span className="sb-icon">🚨</span>
          <span>Threat Findings</span>
          {dashboard && dashboard.finding_count > 0 && (
            <span
              className="sb-count"
              style={{ background: "rgba(239, 68, 68, 0.2)", borderColor: "rgba(239, 68, 68, 0.4)", color: "#fca5a5" }}
            >
              {dashboard.finding_count}
            </span>
          )}
        </button>
        <button className={`sb-item ${view === "artifacts" ? "active" : ""}`} onClick={() => setView("artifacts")}>
          <span className="sb-icon">🧩</span>
          <span>Artifacts</span>
        </button>
        <button className={`sb-item ${view === "attachments" ? "active" : ""}`} onClick={() => setView("attachments")}>
          <span className="sb-icon">📎</span>
          <span>Attachments</span>
        </button>
        <button
          className={`sb-item ${view === "entities" ? "active" : ""}`}
          onClick={() => hasDone && setView("entities")}
          style={{ opacity: hasDone ? 1 : 0.5 }}
        >
          <span className="sb-icon">👥</span>
          <span>Entities</span>
        </button>
        <button className={`sb-item ${view === "target" ? "active" : ""}`} onClick={() => setView("target")}>
          <span className="sb-icon">🎯</span>
          <span>Subject Dossier</span>
        </button>
        <button
          className={`sb-item ${view === "graph" ? "active" : ""}`}
          onClick={() => hasDone && setView("graph")}
          style={{ opacity: hasDone ? 1 : 0.5 }}
        >
          <span className="sb-icon">🕸️</span>
          <span>Network Graph</span>
        </button>
        <button
          className={`sb-item ${view === "timeline" ? "active" : ""}`}
          onClick={() => hasDone && setView("timeline")}
          style={{ opacity: hasDone ? 1 : 0.5 }}
        >
          <span className="sb-icon">📅</span>
          <span>Timeline</span>
        </button>
        <button className={`sb-item ${view === "locker" ? "active" : ""}`} onClick={() => setView("locker")}>
          <span className="sb-icon">🏷️</span>
          <span>Evidence Locker</span>
        </button>
      </div>

      {/* 3. CASE & REPORTING */}
      <div style={sectionLabelStyle}>Case &amp; Reporting</div>
      <div style={{ display: "flex", flexDirection: "column", gap: 2, padding: "0 6px" }}>
        <button className={`sb-item ${view === "report" ? "active" : ""}`} onClick={() => setView("report")}>
          <span className="sb-icon">📄</span>
          <span>Report</span>
        </button>
        <button className={`sb-item ${view === "notes" ? "active" : ""}`} onClick={() => setView("notes")}>
          <span className="sb-icon">📝</span>
          <span>Case Notes</span>
          {notesCount > 0 && <span className="sb-count">{notesCount}</span>}
        </button>
        <button className={`sb-item ${view === "custody" ? "active" : ""}`} onClick={() => setView("custody")}>
          <span className="sb-icon">📋</span>
          <span>Chain of Custody</span>
        </button>
        <button className={`sb-item ${view === "case_manage" ? "active" : ""}`} onClick={() => setView("case_manage")}>
          <span className="sb-icon">⚙️</span>
          <span>Case Settings</span>
        </button>
        <button className="sb-item" style={{ opacity: 0.45, cursor: "not-allowed" }} disabled title="Coming Soon">
          <span className="sb-icon">🤖</span>
          <span>AI Setup</span>
          <span className="sb-count">Soon</span>
        </button>
      </div>

      {/* Bottom Help & About Strip */}
      <div
        style={{
          marginTop: "auto",
          padding: "8px 8px 10px",
          borderTop: "1px solid var(--border)",
          display: "flex",
          gap: 4,
        }}
      >
        <button
          type="button"
          className={`btn btn-xs ${view === "docs" ? "btn-primary" : "btn-ghost"}`}
          style={{ flex: 1, justifyContent: "center" }}
          onClick={() => setView("docs")}
        >
          📖 Guide
        </button>
        <button
          type="button"
          className="btn btn-ghost btn-xs"
          style={{ flex: 1, justifyContent: "center" }}
          onClick={() => onOpenAbout?.()}
        >
          ⓘ About
        </button>
      </div>
    </nav>
  );
}
