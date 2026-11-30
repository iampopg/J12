import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

interface DiscoveredMailStore {
  client: string;
  label: string;
  path: string;
  format: string;
  size_bytes: number;
}

interface Props {
  onIngestPath: (path: string, desc?: string) => void;
  ingesting: boolean;
}

export function LocalClientScanner({ onIngestPath, ingesting }: Props) {
  const [stores, setStores] = useState<DiscoveredMailStore[]>([]);
  const [scanning, setScanning] = useState(true);
  const [err, setErr] = useState<string | null>(null);

  const runScan = async () => {
    setScanning(true);
    setErr(null);
    try {
      const found = await invoke<DiscoveredMailStore[]>("discover_local_mail_clients");
      setStores(found || []);
    } catch (e: any) {
      setErr(`${e}`);
    } finally {
      setScanning(false);
    }
  };

  useEffect(() => {
    runScan();
  }, []);

  const formatSize = (bytes: number) => {
    if (bytes >= 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
    if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    if (bytes >= 1024) return `${(bytes / 1024).toFixed(0)} KB`;
    return `${bytes} B`;
  };

  const clientIcon = (client: string) => {
    if (client === "Outlook") return "🔷";
    if (client === "Thunderbird") return "🦅";
    if (client === "Apple Mail") return "📮";
    return "💻";
  };

  return (
    <div style={{ padding: "8px 4px" }}>
      <div className="row between mb-3" style={{ flexWrap: "wrap", gap: 10 }}>
        <div>
          <h4 style={{ fontSize: 15, fontWeight: 700, color: "var(--text-0)" }}>
            Local Desktop Mail Client Auto-Discovery
          </h4>
          <p className="muted" style={{ fontSize: 12 }}>
            Automatically scans Outlook (`.pst`/`.ost`), Mozilla Thunderbird (`ImapMail`/`Mail` MBOX), and Apple Mail (`.mbox`/`.emlx`) profiles on this workstation.
          </p>
        </div>
        <button className="btn btn-ghost btn-sm" onClick={runScan} disabled={scanning}>
          {scanning ? "Scanning..." : "↻ Re-Scan Workstation"}
        </button>
      </div>

      {err && <div className="login-error">{err}</div>}

      {scanning ? (
        <div className="empty" style={{ padding: 36 }}>
          <span className="spinner" style={{ marginRight: 10 }} /> Scanning local mail client profile directories...
        </div>
      ) : stores.length === 0 ? (
        <div style={{ textAlign: "center", padding: "32px 20px", border: "1px dashed var(--border)", borderRadius: "var(--r-md)" }}>
          <div style={{ fontSize: 32, marginBottom: 8 }}>💻</div>
          <div style={{ fontSize: 14, fontWeight: 600, color: "var(--text-0)", marginBottom: 4 }}>
            No default local mail client stores detected
          </div>
          <p className="muted" style={{ fontSize: 12, maxWidth: 480, margin: "0 auto" }}>
            Checked standard Outlook, Thunderbird, and Apple Mail directories. If your mailbox store is in a custom folder (or macOS Full Disk Access is restricted for Apple Mail), use the <strong>File Import → Browse Folder</strong> button to select it directly.
          </p>
        </div>
      ) : (
        <div style={{ border: "1px solid var(--border)", borderRadius: "var(--r-md)", overflow: "hidden" }}>
          <table>
            <thead>
              <tr>
                <th className="th">Application</th>
                <th className="th">Mailbox / Profile Store</th>
                <th className="th">Format</th>
                <th className="th">Size</th>
                <th className="th" style={{ textAlign: "right" }}>Action</th>
              </tr>
            </thead>
            <tbody>
              {stores.map((s) => (
                <tr key={s.path} className="tr">
                  <td className="td" style={{ fontWeight: 600 }}>
                    {clientIcon(s.client)} {s.client}
                  </td>
                  <td className="td">
                    <div style={{ fontWeight: 600, color: "var(--text-0)", fontSize: 12.5 }}>{s.label}</div>
                    <div className="mono muted" style={{ fontSize: 10.5, maxWidth: 420, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }} title={s.path}>
                      {s.path}
                    </div>
                  </td>
                  <td className="td">
                    <span className="badge badge-blue">{s.format}</span>
                  </td>
                  <td className="td mono muted" style={{ fontSize: 12 }}>
                    {formatSize(s.size_bytes)}
                  </td>
                  <td className="td" style={{ textAlign: "right" }}>
                    <button
                      className="btn btn-primary btn-sm"
                      disabled={ingesting}
                      onClick={() => onIngestPath(s.path, `Auto-discovered ${s.client} store (${s.label})`)}
                    >
                      ⚡ Ingest Store
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
