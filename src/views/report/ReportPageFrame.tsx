import React from "react";

interface PageSheetProps {
  pageNumber: number;
  totalPages: number;
  caseNumber: string;
  caseTitle: string;
  sectionTitle: string;
  children: React.ReactNode;
}

export function ReportPageSheet({
  pageNumber,
  totalPages,
  caseNumber,
  caseTitle,
  sectionTitle,
  children,
}: PageSheetProps) {
  return (
    <section
      className="j12-report-page"
      style={{
        background: "linear-gradient(180deg, #111827 0%, #0d1424 100%)",
        border: "1px solid rgba(148, 163, 184, 0.22)",
        borderRadius: "var(--r-md)",
        padding: "32px 40px",
        maxWidth: 1020,
        minHeight: 960,
        margin: "0 auto 28px",
        display: "flex",
        flexDirection: "column",
        justifyContent: "space-between",
        boxShadow: "0 16px 42px rgba(0, 0, 0, 0.45)",
        color: "var(--text-0)",
      }}
    >
      <div>
        {/* Running J12 Logo Header on EVERY Page */}
        <header
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
            borderBottom: "2px solid rgba(59, 130, 246, 0.45)",
            paddingBottom: 12,
            marginBottom: 22,
            gap: 12,
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
            <img
              src="/logo.png"
              alt="J12 Forensic Logo"
              style={{ width: 34, height: 34, objectFit: "contain", flexShrink: 0 }}
            />
            <div>
              <div style={{ fontSize: 13, fontWeight: 800, letterSpacing: "0.06em" }}>
                <span style={{ color: "#22c55e" }}>J</span>
                <span style={{ color: "var(--text-0)" }}>1</span>
                <span style={{ color: "#22c55e" }}>2</span>{" "}
                <span style={{ color: "var(--text-0)" }}>FORENSIC SUITE</span>
              </div>
              <div style={{ fontSize: 9.5, fontWeight: 700, letterSpacing: "0.08em", color: "var(--text-3)" }}>
                OFFICIAL DIGITAL INVESTIGATION DOSSIER
              </div>
            </div>
          </div>

          <div style={{ textAlign: "right", fontSize: 11 }}>
            <div style={{ fontWeight: 700, color: "var(--text-1)" }}>
              Case #{caseNumber} &mdash; {caseTitle}
            </div>
            <div className="mono" style={{ fontSize: 10.5, color: "#93c5fd" }}>
              Page {pageNumber} of {totalPages}
            </div>
          </div>
        </header>

        {/* Section Title */}
        <h2
          style={{
            fontSize: 16.5,
            fontWeight: 800,
            color: "var(--text-0)",
            borderLeft: "4px solid #3b82f6",
            paddingLeft: 10,
            margin: "0 0 16px",
          }}
        >
          {sectionTitle}
        </h2>

        {/* Page Content */}
        <div>{children}</div>
      </div>

      {/* Running J12 Logo Footer on EVERY Page */}
      <footer
        style={{
          marginTop: 28,
          paddingTop: 12,
          borderTop: "1px solid rgba(148, 163, 184, 0.18)",
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          fontSize: 10.5,
          color: "var(--text-3)",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 8, fontWeight: 600 }}>
          <img src="/logo.png" alt="J12" style={{ width: 18, height: 18, objectFit: "contain" }} />
          <span>J12 Email Forensic Suite v0.2.1 &middot; SHA-256 / ISO/IEC 27037 Verified</span>
        </div>
        <div className="mono">
          CONFIDENTIAL &middot; Page {pageNumber} of {totalPages}
        </div>
      </footer>
    </section>
  );
}

interface CoverProps {
  totalPages: number;
  caseInfo: any;
  emailStats: any;
  scopeLabel: string;
  counts: {
    sources: number;
    findings: number;
    artifacts: number;
    entities: number;
    attachments: number;
    notes: number;
  };
  tocTitles: string[];
}

export function ReportCoverSheet({
  totalPages,
  caseInfo,
  emailStats,
  scopeLabel,
  counts,
  tocTitles,
}: CoverProps) {
  const title = caseInfo?.title || "Forensic Email Investigation";
  const caseNum = caseInfo?.case_number || "J12-001";
  const examiner = caseInfo?.examiner_name || "Assigned Investigator";
  const badge = caseInfo?.examiner_badge || "N/A";
  const agency = caseInfo?.examiner_agency || "Digital Forensics Unit";
  const target = caseInfo?.target_name || "Primary Mailbox Subject";
  const targetEmail = caseInfo?.target_email || "—";

  return (
    <section
      className="j12-report-page"
      style={{
        background: "linear-gradient(170deg, #131d31 0%, #0b1120 100%)",
        border: "1px solid rgba(59, 130, 246, 0.35)",
        borderRadius: "var(--r-md)",
        padding: "36px 44px",
        maxWidth: 1020,
        minHeight: 980,
        margin: "0 auto 28px",
        display: "flex",
        flexDirection: "column",
        justifyContent: "space-between",
        boxShadow: "0 20px 50px rgba(0, 0, 0, 0.55)",
      }}
    >
      {/* Top Classification Ribbon */}
      <div
        style={{
          textAlign: "center",
          fontSize: 10.5,
          fontWeight: 800,
          letterSpacing: "0.14em",
          color: "#93c5fd",
          background: "rgba(37, 99, 235, 0.14)",
          border: "1px solid rgba(59, 130, 246, 0.32)",
          padding: "7px 14px",
          borderRadius: 6,
        }}
      >
        CONFIDENTIAL &middot; LAW ENFORCEMENT &amp; LEGAL PRIVILEGED FORENSIC DOSSIER
      </div>

      {/* Center Cover Emblem & Metadata */}
      <div style={{ textAlign: "center", margin: "24px 0" }}>
        <img
          src="/logo.png"
          alt="J12 Forensic Suite Logo"
          style={{ width: 88, height: 88, objectFit: "contain", marginBottom: 12 }}
        />
        <div style={{ fontSize: 22, fontWeight: 900, letterSpacing: "0.08em" }}>
          <span style={{ color: "#22c55e" }}>J</span>
          <span style={{ color: "#ffffff" }}>1</span>
          <span style={{ color: "#22c55e" }}>2</span>{" "}
          <span style={{ color: "var(--text-0)" }}>FORENSIC SUITE</span>
        </div>
        <div style={{ fontSize: 11, fontWeight: 700, letterSpacing: "0.15em", color: "var(--text-3)", marginBottom: 24 }}>
          COMPLETE INVESTIGATION &amp; EVIDENTIARY REPORT
        </div>

        <h1 style={{ fontSize: 29, fontWeight: 900, color: "var(--text-0)", margin: "0 0 8px", lineHeight: 1.2 }}>
          {title}
        </h1>
        <div className="mono" style={{ fontSize: 13, color: "#93c5fd", marginBottom: 22 }}>
          Case Reference: #{caseNum} &middot; Scope: {scopeLabel}
        </div>

        {/* Attribution Grid */}
        <div
          style={{
            display: "grid",
            gridTemplateColumns: "1fr 1fr",
            gap: 12,
            textAlign: "left",
            background: "rgba(15, 23, 42, 0.72)",
            border: "1px solid rgba(148, 163, 184, 0.18)",
            borderRadius: 8,
            padding: "16px 20px",
            marginBottom: 18,
          }}
        >
          <div>
            <div style={{ fontSize: 10, fontWeight: 700, color: "var(--text-3)", textTransform: "uppercase" }}>
              Assigned Investigator / Examiner
            </div>
            <div style={{ fontSize: 13, fontWeight: 700, color: "var(--text-0)", marginTop: 2 }}>
              {examiner} <span className="mono muted">({badge})</span>
            </div>
          </div>
          <div>
            <div style={{ fontSize: 10, fontWeight: 700, color: "var(--text-3)", textTransform: "uppercase" }}>
              Forensic Unit / Agency
            </div>
            <div style={{ fontSize: 13, fontWeight: 700, color: "var(--text-0)", marginTop: 2 }}>{agency}</div>
          </div>
          <div>
            <div style={{ fontSize: 10, fontWeight: 700, color: "var(--text-3)", textTransform: "uppercase" }}>
              Primary Investigation Subject
            </div>
            <div style={{ fontSize: 13, fontWeight: 700, color: "var(--text-0)", marginTop: 2 }}>
              {target} <span className="mono" style={{ color: "#93c5fd", fontSize: 11.5 }}>({targetEmail})</span>
            </div>
          </div>
          <div>
            <div style={{ fontSize: 10, fontWeight: 700, color: "var(--text-3)", textTransform: "uppercase" }}>
              Examination Timestamp (UTC)
            </div>
            <div className="mono" style={{ fontSize: 12, fontWeight: 600, color: "var(--text-0)", marginTop: 2 }}>
              {new Date().toISOString().replace("T", " ").slice(0, 19)} UTC
            </div>
          </div>
        </div>

        {/* Belkasoft-style Investigation Inventory Summary */}
        <div
          style={{
            display: "grid",
            gridTemplateColumns: "repeat(6, 1fr)",
            gap: 8,
            marginBottom: 20,
          }}
        >
          {[
            ["Messages", emailStats?.total || 0],
            ["Sources", counts.sources],
            ["Findings", counts.findings],
            ["Artifacts", counts.artifacts],
            ["Attachments", counts.attachments],
            ["Entities", counts.entities],
          ].map(([lbl, val]) => (
            <div
              key={String(lbl)}
              style={{
                background: "rgba(15, 23, 42, 0.72)",
                border: "1px solid rgba(148, 163, 184, 0.16)",
                borderRadius: 6,
                padding: "9px 6px",
              }}
            >
              <div className="mono" style={{ fontSize: 17, fontWeight: 800, color: "var(--text-0)" }}>
                {Number(val).toLocaleString()}
              </div>
              <div style={{ fontSize: 9.5, fontWeight: 700, color: "var(--text-3)", textTransform: "uppercase" }}>
                {lbl}
              </div>
            </div>
          ))}
        </div>

        {/* Table of Contents */}
        <div
          style={{
            textAlign: "left",
            background: "rgba(15, 23, 42, 0.55)",
            border: "1px solid rgba(148, 163, 184, 0.16)",
            borderRadius: 8,
            padding: "14px 18px",
          }}
        >
          <div style={{ fontSize: 10.5, fontWeight: 800, letterSpacing: "0.08em", color: "var(--text-2)", marginBottom: 8 }}>
            REPORT TABLE OF CONTENTS
          </div>
          {tocTitles.map((t, idx) => (
            <div
              key={t}
              style={{
                display: "flex",
                justifyContent: "space-between",
                padding: "5px 0",
                borderBottom: idx < tocTitles.length - 1 ? "1px dashed rgba(148,163,184,0.16)" : "none",
                fontSize: 12,
                color: "var(--text-1)",
              }}
            >
              <span>{t}</span>
              <span className="mono muted">Page {idx + 2}</span>
            </div>
          ))}
        </div>
      </div>

      {/* Page 1 Footer with J12 Logo */}
      <footer
        style={{
          paddingTop: 12,
          borderTop: "1px solid rgba(148, 163, 184, 0.18)",
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          fontSize: 10.5,
          color: "var(--text-3)",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 8, fontWeight: 600 }}>
          <img src="/logo.png" alt="J12" style={{ width: 18, height: 18, objectFit: "contain" }} />
          <span>J12 Email Forensic Suite v0.2.1 &middot; Official Cover Page</span>
        </div>
        <div className="mono">Page 1 of {totalPages}</div>
      </footer>
    </section>
  );
}
