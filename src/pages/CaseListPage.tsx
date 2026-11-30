import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { J12Logo } from "../components/J12Logo";
import { FooterSignature } from "../components/FooterSignature";
import { AboutModal } from "../components/AboutModal";

interface Case {
  id: string;
  title: string;
  case_number: string;
  description: string;
  status: string;
  target_email: string | null;
  target_name: string | null;
  target_organization: string | null;
  investigation_type: string;
  working_dir: string | null;
  examiner_name?: string | null;
  examiner_badge?: string | null;
  examiner_agency?: string | null;
  created_at: string;
}

export function CaseListPage({ onSelectCase }: { onSelectCase: (id: string) => void }) {
  const [cases, setCases] = useState<Case[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [showAbout, setShowAbout] = useState(false);
  const [createErr, setCreateErr] = useState<string | null>(null);
  const [sysFolders, setSysFolders] = useState<{
    documents?: string | null;
    desktop?: string | null;
    downloads?: string | null;
    sep?: string;
    platform?: string;
  }>({});
  const [form, setForm] = useState({
    title: "",
    case_number: "",
    description: "",
    examiner_name: "",
    examiner_badge: "",
    examiner_agency: "",
    target_email: "",
    target_name: "",
    target_organization: "",
    investigation_type: "general",
    working_dir: ""
  });

  const load = async () => {
    setLoading(true);
    try {
      const result = await invoke<Case[]>("case_list");
      setCases(result);
    } catch (e) {
      console.error(e);
    } finally { setLoading(false); }
  };

  useEffect(() => {
    load();
    invoke<any>("get_system_folders")
      .then((res) => res && setSysFolders(res))
      .catch(() => {});
  }, []);

  const buildPresetPath = (base: string | null | undefined, fallbackName: string, caseNum: string) => {
    const sep = sysFolders.sep || (navigator.userAgent.includes("Windows") ? "\\" : "/");
    const slug = caseNum.trim() || "CASE-" + Date.now().toString().slice(-4);
    if (base) {
      return `${base.replace(/[/\\]+$/, "")}${sep}J12_Cases${sep}${slug}`;
    }
    return `~/${fallbackName}/J12_Cases/${slug}`;
  };

  const handleBrowseFolder = async () => {
    try {
      const selected = await invoke<string | null>("open_folder_dialog");
      if (selected) {
        setForm(prev => ({ ...prev, working_dir: selected }));
      }
    } catch (e) {
      console.error("Failed to open folder dialog:", e);
    }
  };

  const create = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const newCase = await invoke<Case>("case_create", {
        input: {
          title: form.title,
          case_number: form.case_number || null,
          description: form.description || null,
          examiner_name: form.examiner_name || null,
          examiner_badge: form.examiner_badge || null,
          examiner_agency: form.examiner_agency || null,
          target_email: form.target_email || null,
          target_name: form.target_name || null,
          target_organization: form.target_organization || null,
          investigation_type: form.investigation_type || null,
          working_dir: form.working_dir || null,
        }
      });
      setShowCreate(false);
      setForm({ 
        title: "", 
        case_number: "", 
        description: "",
        examiner_name: "",
        examiner_badge: "",
        examiner_agency: "",
        target_email: "", 
        target_name: "", 
        target_organization: "", 
        investigation_type: "general",
        working_dir: "" 
      });
      onSelectCase(newCase.id);
    } catch (e: any) {
      console.error(e);
      setCreateErr(`Failed to create case: ${e}`);
    }
  };

  const invTypeLabel = (type: string) => {
    const types: Record<string, string> = {
      general: "General",
      fraud: "Fraud",
      bec: "BEC",
      phishing: "Phishing",
      harassment: "Harassment",
      ip: "IP Theft",
      compliance: "Compliance",
      litigation: "Litigation"
    };
    return types[type] || type;
  };

  return (
    <div className="app">
      <header className="topbar">
        <div className="brand">
          <J12Logo size={32} showText={true} />
        </div>
        <div className="row gap-2" style={{ alignItems: "center" }}>
          <span className="muted" style={{ fontSize: 12 }}>
            {cases.length} {cases.length === 1 ? "Case" : "Cases"}
          </span>
          <button
            type="button"
            className="btn btn-ghost btn-sm"
            onClick={() => setShowAbout(true)}
            style={{ fontSize: 12 }}
          >
            ⓘ About &amp; GitHub
          </button>
        </div>
      </header>

      <div className="content" style={{ maxWidth: 1000, margin: "0 auto", width: "100%" }}>
        <div className="row between mb-4">
          <div>
            <h2 style={{ fontSize: 24, fontWeight: 700, color: "var(--text-0)", marginBottom: 4 }}>Investigations</h2>
            <p className="muted">Select a case to begin or create a new investigation</p>
          </div>
          <button className="btn btn-primary" onClick={() => setShowCreate(true)}>+ New Case</button>
        </div>

        {showCreate && (
          <div className="card" style={{ maxWidth: 640, marginBottom: 24 }}>
            <h3 style={{ fontSize: 16, fontWeight: 600, marginBottom: 20 }}>Create New Case</h3>
            {createErr && <div className="login-error">{createErr}</div>}
            <form onSubmit={create}>
              <div className="field">
                <label className="label">Case Title *</label>
                <input className="input" required placeholder="e.g. Fraud Investigation Q4 2024" value={form.title}
                  onChange={(e) => setForm({ ...form, title: e.target.value })} />
              </div>
              <div className="grid-2">
                <div className="field">
                  <label className="label">Case Number</label>
                  <input className="input" placeholder="e.g. 2024-001" value={form.case_number}
                    onChange={(e) => setForm({ ...form, case_number: e.target.value })} />
                </div>
                <div className="field">
                  <label className="label">Investigation Type</label>
                  <select className="input" value={form.investigation_type}
                    onChange={(e) => setForm({ ...form, investigation_type: e.target.value })}>
                    <option value="general">General</option>
                    <option value="fraud">Fraud</option>
                    <option value="bec">BEC (Business Email Compromise)</option>
                    <option value="phishing">Phishing</option>
                    <option value="harassment">Harassment</option>
                    <option value="ip">IP Theft</option>
                    <option value="compliance">Compliance</option>
                    <option value="litigation">Litigation</option>
                  </select>
                </div>
              </div>

              {/* Working Folder / Storage Location */}
              <div className="field" style={{ marginTop: 12 }}>
                <label className="label">Case Storage / Working Directory Path *</label>
                <div className="row gap-2 mb-2">
                  <input 
                    className="input" 
                    placeholder={
                      sysFolders.documents
                        ? `${sysFolders.documents}${sysFolders.sep || "/"}J12_Cases${sysFolders.sep || "/"}CASE-001`
                        : "Select or enter case storage directory"
                    } 
                    value={form.working_dir}
                    onChange={(e) => setForm({ ...form, working_dir: e.target.value })} 
                    style={{ flex: 1, fontFamily: "var(--mono)", fontSize: 12 }}
                  />
                  <button 
                    type="button" 
                    className="btn btn-ghost" 
                    style={{ whiteSpace: "nowrap" }}
                    onClick={handleBrowseFolder}
                    title="Open native file explorer to pick a folder"
                  >
                    📂 Browse Folder
                  </button>
                </div>

                {/* Quick Presets for 1-Click Selection */}
                <div className="row gap-2" style={{ alignItems: "center", fontSize: 11, color: "var(--text-3)" }}>
                  <span>Quick Presets:</span>
                  <button
                    type="button"
                    className="btn btn-ghost btn-sm"
                    style={{ padding: "2px 8px", fontSize: 11 }}
                    onClick={() => setForm(f => ({ ...f, working_dir: buildPresetPath(sysFolders.documents, "Documents", f.case_number) }))}
                  >
                    📁 Documents
                  </button>
                  <button
                    type="button"
                    className="btn btn-ghost btn-sm"
                    style={{ padding: "2px 8px", fontSize: 11 }}
                    onClick={() => setForm(f => ({ ...f, working_dir: buildPresetPath(sysFolders.desktop, "Desktop", f.case_number) }))}
                  >
                    💻 Desktop
                  </button>
                  <button
                    type="button"
                    className="btn btn-ghost btn-sm"
                    style={{ padding: "2px 8px", fontSize: 11 }}
                    onClick={() => setForm(f => ({ ...f, working_dir: buildPresetPath(sysFolders.downloads, "Downloads", f.case_number) }))}
                  >
                    📥 Downloads
                  </button>
                </div>

                <span className="muted" style={{ fontSize: 11, marginTop: 6, display: "block" }}>
                  Destination folder where carved evidence, parsed attachments, reports, and audit logs are saved.
                </span>
              </div>

              <div style={{ margin: "16px 0", padding: "14px 16px", background: "var(--bg-3)", borderRadius: "var(--r-md)" }}>
                <h4 style={{ fontSize: 13, fontWeight: 600, color: "var(--text-1)", marginBottom: 12 }}>Assigned Investigator / Examiner</h4>
                <div className="grid-2">
                  <div className="field">
                    <label className="label">Investigator Full Name *</label>
                    <input className="input" required placeholder="e.g. Alex Rivera" value={form.examiner_name}
                      onChange={(e) => setForm({ ...form, examiner_name: e.target.value })} />
                  </div>
                  <div className="field">
                    <label className="label">Badge / Examiner ID</label>
                    <input className="input" placeholder="e.g. DFIR-104" value={form.examiner_badge}
                      onChange={(e) => setForm({ ...form, examiner_badge: e.target.value })} />
                  </div>
                </div>
                <div className="field" style={{ marginTop: 10 }}>
                  <label className="label">Unit / Agency / Organization</label>
                  <input className="input" placeholder="e.g. Incident Response Team / Digital Forensics Lab" value={form.examiner_agency}
                    onChange={(e) => setForm({ ...form, examiner_agency: e.target.value })} />
                </div>
              </div>

              <div style={{ margin: "16px 0", padding: "14px 16px", background: "var(--bg-3)", borderRadius: "var(--r-md)" }}>
                <h4 style={{ fontSize: 13, fontWeight: 600, color: "var(--text-1)", marginBottom: 12 }}>Target / Subject Information</h4>
                <div className="grid-2">
                  <div className="field">
                    <label className="label">Target Email Address</label>
                    <input className="input" placeholder="suspect@company.com" value={form.target_email}
                      onChange={(e) => setForm({ ...form, target_email: e.target.value })} />
                  </div>
                  <div className="field">
                    <label className="label">Target Name</label>
                    <input className="input" placeholder="John Smith" value={form.target_name}
                      onChange={(e) => setForm({ ...form, target_name: e.target.value })} />
                  </div>
                </div>
                <div className="field" style={{ marginTop: 12 }}>
                  <label className="label">Target Organization</label>
                  <input className="input" placeholder="Company Inc." value={form.target_organization}
                    onChange={(e) => setForm({ ...form, target_organization: e.target.value })} />
                </div>
              </div>

              <div className="field">
                <label className="label">Description</label>
                <textarea className="textarea" placeholder="Investigation scope, suspects, legal context..." value={form.description}
                  onChange={(e) => setForm({ ...form, description: e.target.value })} />
              </div>
              <div className="row gap-2" style={{ justifyContent: "flex-end" }}>
                <button type="button" className="btn btn-ghost" onClick={() => setShowCreate(false)}>Cancel</button>
                <button type="submit" className="btn btn-primary">Create Case</button>
              </div>
            </form>
          </div>
        )}

        {loading ? (
          <div className="empty">Loading cases...</div>
        ) : cases.length === 0 ? (
          <div className="card" style={{ textAlign: "center", padding: "60px 40px" }}>
            <div style={{ fontSize: 48, marginBottom: 16 }}>📁</div>
            <h3 style={{ fontSize: 18, marginBottom: 8, color: "var(--text-0)" }}>No cases yet</h3>
            <p className="muted mb-4">Create your first investigation to begin analyzing email evidence.</p>
            <button className="btn btn-primary" onClick={() => setShowCreate(true)}>+ Create First Case</button>
          </div>
        ) : (
          <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fill, minmax(340px, 1fr))", gap: 16 }}>
            {cases.map((c) => (
              <div key={c.id} className="card case-card" onClick={() => onSelectCase(c.id)}>
                <div className="row between mb-4">
                  <span className={`badge badge-${c.status === "open" ? "green" : "gray"}`}>{c.status}</span>
                  <span className="badge badge-blue">{invTypeLabel(c.investigation_type)}</span>
                </div>
                <h3 style={{ fontSize: 16, fontWeight: 600, color: "var(--text-0)", marginBottom: 6 }}>{c.title}</h3>
                {c.case_number && <p className="mono muted" style={{ fontSize: 12, marginBottom: 6 }}>{c.case_number}</p>}
                {c.examiner_name && (
                  <div style={{ fontSize: 12, color: "var(--text-1)", marginBottom: 8, display: "flex", alignItems: "center", gap: 6 }}>
                    <span>👤</span>
                    <strong>{c.examiner_name}</strong>
                    {c.examiner_badge && <span className="mono muted" style={{ fontSize: 11 }}>({c.examiner_badge})</span>}
                  </div>
                )}
                
                {c.working_dir && (
                  <div style={{ fontSize: 11, fontFamily: "var(--mono)", color: "var(--text-3)", marginBottom: 8, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                    📂 {c.working_dir}
                  </div>
                )}

                {(c.target_name || c.target_email) && (
                  <div style={{ padding: "10px 12px", background: "var(--bg-3)", borderRadius: "var(--r-sm)", marginBottom: 12 }}>
                    <div style={{ fontSize: 11, color: "var(--text-3)", marginBottom: 2 }}>TARGET</div>
                    {c.target_name && <div style={{ fontSize: 13, color: "var(--text-1)", fontWeight: 500 }}>{c.target_name}</div>}
                    {c.target_email && <div style={{ fontSize: 12, color: "var(--accent)", fontFamily: "var(--mono)" }}>{c.target_email}</div>}
                    {c.target_organization && <div style={{ fontSize: 11, color: "var(--text-3)", marginTop: 2 }}>{c.target_organization}</div>}
                  </div>
                )}
                <p style={{ fontSize: 13, color: "var(--text-2)", lineHeight: 1.6 }}>
                  {c.description || "No description provided"}
                </p>
                <div className="row between" style={{ marginTop: 12, paddingTop: 12, borderTop: "1px solid var(--border)" }}>
                  <span className="muted" style={{ fontSize: 11 }}>{new Date(c.created_at).toLocaleDateString()}</span>
                  <span style={{ fontSize: 11, color: "var(--accent)" }}>Open →</span>
                </div>
              </div>
            ))}
          </div>
        )}

        {/* Footer Signature & GitHub Star */}
        <FooterSignature style={{ marginTop: 40 }} />
      </div>
      <AboutModal isOpen={showAbout} onClose={() => setShowAbout(false)} />
    </div>
  );
}
