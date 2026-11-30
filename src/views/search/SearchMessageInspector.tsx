import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { SearchEmail } from "./types";
import { BookmarkButton } from "../../components/BookmarkButton";
import { RichEmailBodyViewer, CaseAttachmentItem } from "../../components/RichEmailBodyViewer";
import { EmailDetailModal, EmailModalData } from "../../components/EmailDetailModal";

interface Props {
  caseId: string;
  selectedEmail: SearchEmail;
  onClose: () => void;
}

export function SearchMessageInspector({ caseId, selectedEmail, onClose }: Props) {
  const [fullEmail, setFullEmail] = useState<SearchEmail>(selectedEmail);
  const [attachments, setAttachments] = useState<CaseAttachmentItem[]>([]);
  const [loadingBody, setLoadingBody] = useState(false);
  const [showFullModal, setShowFullModal] = useState(false);

  useEffect(() => {
    let mounted = true;
    setFullEmail(selectedEmail);
    setAttachments([]);

    if (!selectedEmail.body_text && !selectedEmail.body_html) {
      setLoadingBody(true);
    }

    invoke<SearchEmail | null>("email_get", { input: { id: selectedEmail.id } })
      .then((res) => {
        if (mounted && res) {
          setFullEmail((prev) => ({ ...prev, ...res }));
        }
      })
      .catch((err) => console.error("Failed to fetch full email in Search:", err))
      .finally(() => {
        if (mounted) setLoadingBody(false);
      });

    invoke<CaseAttachmentItem[]>("email_attachments", { input: { email_id: selectedEmail.id } })
      .then((atts) => {
        if (mounted) setAttachments(atts || []);
      })
      .catch(() => {});

    return () => {
      mounted = false;
    };
  }, [selectedEmail.id]);

  return (
    <>
      <div
        className="card mb-0"
        style={{
          padding: 16,
          maxHeight: "76vh",
          overflowY: "auto",
          borderLeft: "4px solid var(--accent)",
        }}
      >
        <div className="row between mb-3" style={{ alignItems: "flex-start", gap: 8 }}>
          <strong style={{ fontSize: 14.5, color: "var(--text-0)", lineHeight: 1.35, flex: 1 }}>
            {fullEmail.subject || "(no subject)"}
          </strong>
          <div className="row gap-1" style={{ alignItems: "center", flexShrink: 0 }}>
            <button
              type="button"
              className="btn btn-primary btn-xs"
              onClick={() => setShowFullModal(true)}
              title="Open full-screen forensic inspector with tags & attachment export"
            >
              ⤢ Full View
            </button>
            <BookmarkButton
              caseId={caseId}
              itemId={fullEmail.id}
              itemType="email"
              compact={true}
            />
            <button
              type="button"
              className="btn btn-ghost btn-xs"
              onClick={onClose}
              title="Close inspector"
            >
              ✕
            </button>
          </div>
        </div>

        {/* Metadata Grid */}
        <div
          style={{
            background: "var(--bg-3)",
            padding: 12,
            borderRadius: "var(--r-md)",
            display: "flex",
            flexDirection: "column",
            gap: 6,
            fontSize: 12,
            marginBottom: 12,
          }}
        >
          <div>
            <span className="muted">From: </span>
            <strong style={{ color: "var(--accent)" }}>
              {fullEmail.from_display
                ? `${fullEmail.from_display} <${fullEmail.from_addr}>`
                : fullEmail.from_addr}
            </strong>
          </div>

          <div>
            <span className="muted">To: </span>
            <span style={{ fontFamily: "var(--mono)", fontSize: 11, wordBreak: "break-word" }}>
              {fullEmail.to_addrs}
            </span>
          </div>

          {fullEmail.cc_addrs && fullEmail.cc_addrs !== "[]" && (
            <div>
              <span className="muted">CC: </span>
              <span style={{ fontFamily: "var(--mono)", fontSize: 11, wordBreak: "break-word" }}>
                {fullEmail.cc_addrs}
              </span>
            </div>
          )}

          <div className="row between" style={{ marginTop: 4 }}>
            <div>
              <span className="muted">Date: </span>
              {fullEmail.date_sent_utc
                ? new Date(fullEmail.date_sent_utc).toLocaleString()
                : fullEmail.date_sent || "—"}
            </div>
            <div>
              <span className="muted">Risk: </span>
              <span
                className={`badge ${
                  fullEmail.risk_score >= 50
                    ? "badge-red"
                    : fullEmail.risk_score >= 25
                    ? "badge-orange"
                    : "badge-green"
                }`}
              >
                {fullEmail.risk_score}
              </span>
            </div>
          </div>
        </div>

        {/* Email Body Content */}
        <div>
          <div className="row between" style={{ marginBottom: 6 }}>
            <span className="muted" style={{ fontSize: 11, fontWeight: 700, letterSpacing: "0.04em" }}>
              MESSAGE CONTENT
            </span>
            {attachments.length > 0 && (
              <span className="badge badge-blue" style={{ fontSize: 10 }}>
                📎 {attachments.length} attachment{attachments.length === 1 ? "" : "s"}
              </span>
            )}
          </div>

          {loadingBody ? (
            <div className="empty" style={{ padding: 24, fontSize: 12 }}>
              <span className="spinner" style={{ marginRight: 8 }} /> Loading full message body...
            </div>
          ) : (
            <RichEmailBodyViewer
              bodyText={fullEmail.body_text}
              bodyHtml={fullEmail.body_html}
              emailId={fullEmail.id}
              defaultMode="rendered"
              attachments={attachments}
            />
          )}
        </div>

        {/* Collapsible Transport Headers */}
        {fullEmail.headers_raw && (
          <details style={{ marginTop: 12 }}>
            <summary
              style={{
                cursor: "pointer",
                fontSize: 11,
                fontWeight: 600,
                color: "var(--text-3)",
              }}
            >
              View Raw Transport Headers
            </summary>
            <pre
              style={{
                background: "var(--bg-1)",
                border: "1px solid var(--border)",
                borderRadius: "var(--r-sm)",
                padding: 10,
                fontSize: 10,
                fontFamily: "var(--mono)",
                maxHeight: 180,
                overflow: "auto",
                whiteSpace: "pre-wrap",
                marginTop: 6,
                color: "var(--text-2)",
              }}
            >
              {fullEmail.headers_raw.slice(0, 4000)}
            </pre>
          </details>
        )}
      </div>

      {showFullModal && (
        <EmailDetailModal
          email={fullEmail as unknown as EmailModalData}
          onClose={() => setShowFullModal(false)}
          titleSuffix="Back to Search"
        />
      )}
    </>
  );
}
