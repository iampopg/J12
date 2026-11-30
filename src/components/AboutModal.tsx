import { invoke } from "@tauri-apps/api/core";
import { J12Logo } from "./J12Logo";

interface Props {
  isOpen: boolean;
  onClose: () => void;
}

export function AboutModal({ isOpen, onClose }: Props) {
  if (!isOpen) return null;

  const openUrl = (url: string) => {
    invoke("open_external_url", { url }).catch((err) => console.error("Failed to open URL:", err));
  };

  return (
    <div
      style={{
        position: "fixed",
        inset: 0,
        background: "rgba(3, 7, 18, 0.82)",
        backdropFilter: "blur(8px)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        zIndex: 10050,
        padding: 20,
      }}
      onClick={onClose}
    >
      <div
        className="card mb-0"
        style={{
          width: "100%",
          maxWidth: 540,
          padding: "24px 26px",
          background: "linear-gradient(165deg, #131c2e 0%, #0b1120 100%)",
          border: "1px solid rgba(148, 163, 184, 0.2)",
          boxShadow: "0 24px 60px rgba(0, 0, 0, 0.7)",
          position: "relative",
        }}
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div className="row between" style={{ alignItems: "flex-start", marginBottom: 16 }}>
          <div className="row gap-3" style={{ alignItems: "center" }}>
            <J12Logo size={42} showText={false} />
            <div>
              <div className="row gap-2" style={{ alignItems: "center" }}>
                <h2 style={{ fontSize: 19, fontWeight: 800, margin: 0, color: "var(--text-0)" }}>
                  J12 Forensic Suite
                </h2>
                <span className="badge badge-blue mono" style={{ fontSize: 10.5 }}>
                  v0.2.1
                </span>
              </div>
              <div className="muted" style={{ fontSize: 12, marginTop: 2 }}>
                Open-Source Digital Email Forensics, BEC Triage &amp; eDiscovery Workstation
              </div>
            </div>
          </div>

          <button
            type="button"
            className="btn btn-ghost btn-xs"
            onClick={onClose}
            aria-label="Close About dialog"
          >
            ✕
          </button>
        </div>

        {/* Technical Stack & Capabilities */}
        <div
          style={{
            padding: "12px 14px",
            borderRadius: "var(--r-sm)",
            background: "rgba(15, 23, 42, 0.72)",
            border: "1px solid rgba(148, 163, 184, 0.14)",
            marginBottom: 16,
            display: "grid",
            gridTemplateColumns: "1fr 1fr",
            gap: 10,
            fontSize: 11.5,
          }}
        >
          <div>
            <div className="muted" style={{ fontSize: 10, textTransform: "uppercase", letterSpacing: "0.05em" }}>
              Core Runtime
            </div>
            <div style={{ fontWeight: 600, color: "var(--text-0)", marginTop: 2 }}>
              Rust + Tauri v2 + SQLite FTS5
            </div>
          </div>
          <div>
            <div className="muted" style={{ fontSize: 10, textTransform: "uppercase", letterSpacing: "0.05em" }}>
              Platforms
            </div>
            <div style={{ fontWeight: 600, color: "var(--text-0)", marginTop: 2 }}>
              Windows (.exe/.msi) · macOS · Linux
            </div>
          </div>
          <div>
            <div className="muted" style={{ fontSize: 10, textTransform: "uppercase", letterSpacing: "0.05em" }}>
              Supported Evidence
            </div>
            <div style={{ fontWeight: 600, color: "var(--text-0)", marginTop: 2 }}>
              PST, OST, MSG, MBOX, EML/EMLX, Mobile DBs, IMAP/POP3
            </div>
          </div>
          <div>
            <div className="muted" style={{ fontSize: 10, textTransform: "uppercase", letterSpacing: "0.05em" }}>
              Evidentiary Integrity
            </div>
            <div style={{ fontWeight: 600, color: "var(--text-0)", marginTop: 2 }}>
              SHA-256 / SHA-512 · ISO/IEC 27037
            </div>
          </div>
        </div>

        {/* Open-Source Contribution Callout */}
        <div
          style={{
            padding: "14px 16px",
            borderRadius: "var(--r-sm)",
            background: "linear-gradient(135deg, rgba(37, 99, 235, 0.14) 0%, rgba(15, 23, 42, 0.8) 100%)",
            border: "1px solid rgba(59, 130, 246, 0.3)",
            marginBottom: 18,
          }}
        >
          <div style={{ fontSize: 13, fontWeight: 700, color: "var(--text-0)", marginBottom: 4 }}>
            Open Source &amp; Community Driven
          </div>
          <p style={{ fontSize: 12, color: "var(--text-2)", lineHeight: 1.55, margin: "0 0 12px" }}>
            J12 was built to give DFIR analysts, SOC teams, and researchers a fast, offline-first open-source email forensics tool. Contributors are welcome — help add mail parsers, BEC/threat rules, UI improvements, or report bugs on GitHub.
          </p>

          <div className="row gap-2" style={{ flexWrap: "wrap" }}>
            <button
              type="button"
              className="btn btn-primary btn-sm"
              onClick={() => openUrl("https://github.com/iampopg/J12")}
            >
              ★ Star &amp; View on GitHub
            </button>
            <button
              type="button"
              className="btn btn-ghost btn-sm"
              onClick={() => openUrl("https://github.com/iampopg/J12/issues")}
            >
              Contribute / Report Issue
            </button>
            <button
              type="button"
              className="btn btn-ghost btn-sm"
              onClick={() => openUrl("https://youtu.be/aDJ2EOdxdNY")}
            >
              ▶ Video Guide
            </button>
          </div>
        </div>

        {/* Footer */}
        <div className="row between" style={{ fontSize: 11, color: "var(--text-3)" }}>
          <span>github.com/iampopg/J12</span>
          <button
            type="button"
            className="btn btn-ghost btn-xs"
            onClick={() => openUrl("https://github.com/iampopg/J12/releases")}
          >
            Check Releases (v0.2.1) ↗
          </button>
        </div>
      </div>
    </div>
  );
}
