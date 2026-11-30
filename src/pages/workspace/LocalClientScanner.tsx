import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

interface MountedVolumeInfo {
  label: string;
  path: string;
  kind: string;
  encrypted: boolean;
}

interface ConnectedMobileDevice {
  platform: string;
  identifier: string;
  model: string;
  status: string;
  guidance: string;
}

interface TargetEnvironmentInfo {
  host_os: string;
  volumes: MountedVolumeInfo[];
  mobile_backups: MountedVolumeInfo[];
  usb_devices: ConnectedMobileDevice[];
}

interface ForensicMailStore {
  os_family: string;
  client: string;
  custodian: string;
  label: string;
  path: string;
  format: string;
  size_bytes: number;
  encrypted: boolean;
}

interface Props {
  onIngestPath: (path: string, desc?: string) => Promise<void> | void;
  ingesting: boolean;
}

type TargetMode = "host" | "image" | "mobile";
type TargetOs = "auto" | "windows" | "macos" | "linux" | "android" | "ios";

const OS_CATALOG: Record<TargetOs, { label: string; clients: string }> = {
  auto: {
    label: "🔍 Auto-Detect All",
    clients: "Scans Windows, macOS, Linux, Android & iOS mail signatures simultaneously",
  },
  windows: {
    label: "🪟 Windows",
    clients: "Classic Outlook (.pst/.ost), New Outlook / Windows Mail, Thunderbird, Postbox, eM Client, Mailbird, Claws Mail, The Bat!",
  },
  macos: {
    label: "🍎 macOS",
    clients: "Apple Mail (.mbox/.emlx + Envelope Index), Outlook for Mac (.olk15Message/.pst), Thunderbird, Postbox, Mailspring",
  },
  linux: {
    label: "🐧 Linux",
    clients: "Thunderbird (Native, Flatpak & Snap), GNOME Evolution, KDE KMail, Maildir (cur/new), Mutt, /var/mail Spools",
  },
  android: {
    label: "🤖 Android",
    clients: "Gmail (mailstore.*.db), Samsung / AOSP Email (EmailProvider.db), K-9 Mail & Thunderbird Mobile (via ADB / UFED extraction)",
  },
  ios: {
    label: "📱 iOS",
    clients: "Finder / iTunes MobileSync Backups (Manifest.db) & Cellebrite UFED / iLEAPP Extractions (HomeDomain/Library/Mail)",
  },
};

export function LocalClientScanner({ onIngestPath, ingesting }: Props) {
  const [targetMode, setTargetMode] = useState<TargetMode>("host");
  const [targetOs, setTargetOs] = useState<TargetOs>("auto");
  const [customPath, setCustomPath] = useState("");
  const [envInfo, setEnvInfo] = useState<TargetEnvironmentInfo | null>(null);
  const [stores, setStores] = useState<ForensicMailStore[]>([]);
  const [scanning, setScanning] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  const loadEnvironment = async () => {
    try {
      const info = await invoke<TargetEnvironmentInfo>("list_mounted_targets");
      setEnvInfo(info);
    } catch {
      // Ignore non-fatal environment probe errors
    }
  };

  const runScan = async (modeOverride?: TargetMode, osOverride?: TargetOs, pathOverride?: string) => {
    const mode = modeOverride ?? targetMode;
    const os = osOverride ?? targetOs;
    const pathToScan = pathOverride !== undefined ? pathOverride : customPath;

    if (mode !== "host" && !pathToScan.trim()) {
      setStores([]);
      return;
    }

    setScanning(true);
    setErr(null);
    try {
      const found = await invoke<ForensicMailStore[]>("scan_target_for_mail_clients", {
        targetMode: mode,
        targetOs: os,
        customPath: mode === "host" && !pathToScan.trim() ? null : pathToScan.trim(),
      });
      setStores(found || []);
    } catch (e: any) {
      setErr(`${e}`);
      setStores([]);
    } finally {
      setScanning(false);
    }
  };

  useEffect(() => {
    loadEnvironment();
    runScan("host", "auto", "");
  }, []);

  const handleModeSwitch = (mode: TargetMode) => {
    setTargetMode(mode);
    setErr(null);
    if (mode === "host") {
      setTargetOs("auto");
      setCustomPath("");
      runScan("host", "auto", "");
    } else if (mode === "mobile") {
      const nextOs: TargetOs = targetOs === "android" || targetOs === "ios" ? targetOs : "auto";
      setTargetOs(nextOs);
      const firstBackup = envInfo?.mobile_backups?.[0]?.path || "";
      setCustomPath(firstBackup);
      if (firstBackup) runScan("mobile", nextOs, firstBackup);
      else setStores([]);
    } else {
      const firstVol = envInfo?.volumes?.[0]?.path || "";
      setCustomPath(firstVol);
      if (firstVol) runScan("image", targetOs, firstVol);
      else setStores([]);
    }
  };

  const handleBrowseRoot = async () => {
    try {
      const folder = await invoke<string | null>("open_folder_dialog");
      if (folder) {
        setCustomPath(folder);
        runScan(targetMode, targetOs, folder);
      }
    } catch (e: any) {
      setErr(`${e}`);
    }
  };

  const handleIngestAll = async () => {
    const eligible = stores.filter((s) => !s.encrypted);
    for (const s of eligible) {
      await onIngestPath(
        s.path,
        `${s.os_family} ${s.client} (${s.custodian}: ${s.label})`
      );
    }
  };

  const formatSize = (bytes: number) => {
    if (bytes >= 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
    if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    if (bytes >= 1024) return `${(bytes / 1024).toFixed(0)} KB`;
    return `${bytes} B`;
  };

  return (
    <div style={{ padding: "6px 2px", display: "flex", flexDirection: "column", gap: 14 }}>
      {/* Step 1: Evidence Source Mode */}
      <div style={{ background: "var(--bg-2)", border: "1px solid var(--border)", borderRadius: "var(--r-md)", padding: 12 }}>
        <div style={{ fontSize: 11, fontWeight: 700, textTransform: "uppercase", letterSpacing: "0.05em", color: "var(--text-3)", marginBottom: 8 }}>
          1. Select Evidence Source
        </div>
        <div className="row gap-2" style={{ flexWrap: "wrap" }}>
          {[
            { id: "host" as TargetMode, title: "🖥️ Live Host System", sub: "Scan this workstation" },
            { id: "image" as TargetMode, title: "💿 Mounted Image / Triage Folder", sub: "Mounted E01/DD/VHD, KAPE, or external drive" },
            { id: "mobile" as TargetMode, title: "📱 Mobile Device / Backup", sub: "USB status, iTunes/Finder backup, UFED/ADB dump" },
          ].map((m) => (
            <button
              key={m.id}
              type="button"
              onClick={() => handleModeSwitch(m.id)}
              style={{
                flex: "1 1 200px",
                textAlign: "left",
                padding: "9px 12px",
                borderRadius: "var(--r-sm)",
                border: targetMode === m.id ? "1px solid var(--accent)" : "1px solid var(--border)",
                background: targetMode === m.id ? "var(--accent-soft)" : "var(--bg-1)",
                color: "var(--text-0)",
                cursor: "pointer",
              }}
            >
              <div style={{ fontSize: 13, fontWeight: 700 }}>{m.title}</div>
              <div className="muted" style={{ fontSize: 11, marginTop: 2 }}>{m.sub}</div>
            </button>
          ))}
        </div>

        {/* Step 2: Target OS Selector */}
        <div style={{ fontSize: 11, fontWeight: 700, textTransform: "uppercase", letterSpacing: "0.05em", color: "var(--text-3)", margin: "12px 0 6px" }}>
          2. Target Operating System & Client Signatures
        </div>
        <div className="row gap-1" style={{ flexWrap: "wrap", marginBottom: 6 }}>
          {(Object.keys(OS_CATALOG) as TargetOs[]).map((osKey) => (
            <button
              key={osKey}
              type="button"
              className={`btn btn-sm ${targetOs === osKey ? "btn-primary" : "btn-ghost"}`}
              onClick={() => {
                setTargetOs(osKey);
                runScan(targetMode, osKey, customPath);
              }}
            >
              {OS_CATALOG[osKey].label}
            </button>
          ))}
        </div>
        <div className="muted" style={{ fontSize: 11.5 }}>
          <strong>Covered clients:</strong> {OS_CATALOG[targetOs].clients}
        </div>

        {/* Step 3: Mounted Drive / Mobile Backup / Custom Folder Picker */}
        {targetMode !== "host" && (
          <div style={{ marginTop: 12, paddingTop: 10, borderTop: "1px solid var(--border)" }}>
            <div style={{ fontSize: 11, fontWeight: 700, textTransform: "uppercase", letterSpacing: "0.05em", color: "var(--text-3)", marginBottom: 8 }}>
              3. {targetMode === "image" ? "Select Mounted Image Volume or Triage Directory" : "Connected Mobile Devices & Backup / Extraction Path"}
            </div>

            {targetMode === "mobile" && envInfo && envInfo.usb_devices.length > 0 && (
              <div style={{ marginBottom: 10, display: "flex", flexDirection: "column", gap: 6 }}>
                {envInfo.usb_devices.map((d, idx) => (
                  <div key={idx} style={{ padding: "8px 10px", borderRadius: "var(--r-sm)", background: "rgba(59,130,246,0.08)", border: "1px solid rgba(59,130,246,0.25)", fontSize: 12 }}>
                    <strong>🔌 USB {d.platform} Detected: {d.model}</strong> <span className="mono muted">({d.identifier})</span>
                    <div className="muted" style={{ fontSize: 11, marginTop: 2 }}>{d.guidance}</div>
                  </div>
                ))}
              </div>
            )}

            {/* Quick-pick pills for mounted drives or local iOS backups */}
            {targetMode === "image" && envInfo && envInfo.volumes.length > 0 && (
              <div className="row gap-1" style={{ flexWrap: "wrap", marginBottom: 8 }}>
                <span className="muted" style={{ fontSize: 11, marginRight: 4 }}>Mounted Volumes:</span>
                {envInfo.volumes.map((v) => (
                  <button
                    key={v.path}
                    type="button"
                    className={`btn btn-xs ${customPath === v.path ? "btn-primary" : "btn-ghost"}`}
                    onClick={() => {
                      setCustomPath(v.path);
                      runScan("image", targetOs, v.path);
                    }}
                  >
                    💿 {v.label}
                  </button>
                ))}
              </div>
            )}

            {targetMode === "mobile" && envInfo && envInfo.mobile_backups.length > 0 && (
              <div className="row gap-1" style={{ flexWrap: "wrap", marginBottom: 8 }}>
                <span className="muted" style={{ fontSize: 11, marginRight: 4 }}>Detected iOS Backups:</span>
                {envInfo.mobile_backups.map((b) => (
                  <button
                    key={b.path}
                    type="button"
                    className={`btn btn-xs ${customPath === b.path ? "btn-primary" : "btn-ghost"}`}
                    onClick={() => {
                      setCustomPath(b.path);
                      runScan("mobile", "ios", b.path);
                      setTargetOs("ios");
                    }}
                  >
                    📱 {b.label} {b.encrypted ? "🔒" : ""}
                  </button>
                ))}
              </div>
            )}

            <div className="row gap-2">
              <input
                className="input mono"
                style={{ flex: 1, fontSize: 12 }}
                placeholder={
                  targetMode === "image"
                    ? "Select or paste mounted image path (e.g. E:\\, /Volumes/SuspectDisk, or KAPE/C/Users)..."
                    : "Select extracted mobile folder (UFED, Cellebrite, iLEAPP, ADB data/data, or MobileSync Backup)..."
                }
                value={customPath}
                onChange={(e) => setCustomPath(e.target.value)}
              />
              <button type="button" className="btn btn-ghost btn-sm" onClick={handleBrowseRoot}>
                📂 Browse Target...
              </button>
              <button
                type="button"
                className="btn btn-primary btn-sm"
                disabled={scanning || !customPath.trim()}
                onClick={() => runScan(targetMode, targetOs, customPath)}
              >
                {scanning ? "Scanning..." : "🔍 Scan Path"}
              </button>
            </div>
          </div>
        )}
      </div>

      {err && <div className="login-error">{err}</div>}

      {/* Header + Actions above results */}
      <div className="row between" style={{ flexWrap: "wrap", gap: 8 }}>
        <div className="muted" style={{ fontSize: 12 }}>
          {scanning ? "Scanning directories for mailbox artifacts..." : `Found ${stores.length} mailbox store(s)`}
        </div>
        <div className="row gap-2">
          <button
            type="button"
            className="btn btn-ghost btn-xs"
            disabled={scanning}
            onClick={() => {
              loadEnvironment();
              runScan(targetMode, targetOs, customPath);
            }}
          >
            ↻ Refresh Scan
          </button>
          {stores.filter((s) => !s.encrypted).length > 1 && (
            <button
              type="button"
              className="btn btn-primary btn-xs"
              disabled={ingesting}
              onClick={handleIngestAll}
            >
              ⚡ Ingest All ({stores.filter((s) => !s.encrypted).length})
            </button>
          )}
        </div>
      </div>

      {/* Results Table */}
      {scanning ? (
        <div className="empty" style={{ padding: 32 }}>
          <span className="spinner" style={{ marginRight: 10 }} /> Hunting across user profiles and mail client containers...
        </div>
      ) : stores.length === 0 ? (
        <div style={{ textAlign: "center", padding: "28px 20px", border: "1px dashed var(--border)", borderRadius: "var(--r-md)" }}>
          <div style={{ fontSize: 28, marginBottom: 6 }}>{targetMode === "mobile" ? "📱" : targetMode === "image" ? "💿" : "💻"}</div>
          <div style={{ fontSize: 13.5, fontWeight: 600, color: "var(--text-0)", marginBottom: 4 }}>
            {targetMode !== "host" && !customPath.trim()
              ? "Select a mounted drive, backup, or extraction folder above to scan"
              : "No matching mail client stores found in target location"}
          </div>
          <p className="muted" style={{ fontSize: 12, maxWidth: 520, margin: "0 auto" }}>
            {targetMode === "host"
              ? "Tip: On macOS, reading ~/Library/Mail requires Full Disk Access. To examine an already-imaged suspect drive or mobile dump, switch to 'Mounted Image' or 'Mobile Device' above."
              : "Point to the root of a mounted image (containing Users/ or home/), an AppData/Library mail folder, or an unencrypted mobile extraction."}
          </p>
        </div>
      ) : (
        <div style={{ border: "1px solid var(--border)", borderRadius: "var(--r-md)", overflow: "hidden" }}>
          <table>
            <thead>
              <tr>
                <th className="th">OS / Client</th>
                <th className="th">Custodian</th>
                <th className="th">Mailbox Store / Path</th>
                <th className="th">Format</th>
                <th className="th">Size</th>
                <th className="th" style={{ textAlign: "right" }}>Action</th>
              </tr>
            </thead>
            <tbody>
              {stores.map((s) => (
                <tr key={s.path} className="tr">
                  <td className="td">
                    <div style={{ fontWeight: 700, fontSize: 12.5, color: "var(--text-0)" }}>{s.client}</div>
                    <div className="muted" style={{ fontSize: 10.5 }}>{s.os_family}</div>
                  </td>
                  <td className="td">
                    <span className="badge">{s.custodian}</span>
                  </td>
                  <td className="td">
                    <div style={{ fontWeight: 600, color: "var(--text-0)", fontSize: 12.5 }}>{s.label}</div>
                    <div
                      className="mono muted"
                      style={{ fontSize: 10.5, maxWidth: 360, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}
                      title={s.path}
                    >
                      {s.path}
                    </div>
                  </td>
                  <td className="td">
                    <span className={`badge ${s.encrypted ? "badge-red" : "badge-blue"}`}>
                      {s.encrypted ? "🔒 encrypted" : s.format}
                    </span>
                  </td>
                  <td className="td mono muted" style={{ fontSize: 12 }}>
                    {formatSize(s.size_bytes)}
                  </td>
                  <td className="td" style={{ textAlign: "right" }}>
                    <button
                      type="button"
                      className="btn btn-primary btn-sm"
                      disabled={ingesting || s.encrypted}
                      title={s.encrypted ? "Decrypt iOS backup first before ingestion" : "Hash and ingest mailbox store"}
                      onClick={() =>
                        onIngestPath(
                          s.path,
                          `${s.os_family} ${s.client} (${s.custodian}: ${s.label})`
                        )
                      }
                    >
                      {s.encrypted ? "Locked" : "⚡ Ingest"}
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
