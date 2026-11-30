import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export function IntegrityView({ caseId }: { caseId: string }) {
  const [verification, setVerification] = useState<any>(null);
  const [chainCheck, setChainCheck] = useState<any>(null);
  const [loading, setLoading] = useState(false);
  const [toast, setToast] = useState<string | null>(null);

  const showToast = (msg: string) => {
    setToast(msg);
    setTimeout(() => setToast(null), 4000);
  };

  const verifyHashes = async () => {
    setLoading(true);
    try {
      const result = await invoke<any>("verify_evidence_hashes", { input: { case_id: caseId } });
      setVerification(result);
      showToast(`✓ Verified ${result.verified || 0} evidence seal(s)`);
    } catch (e) {
      console.error(e);
      showToast(`❌ Verification failed: ${e}`);
    }
    setLoading(false);
  };

  const checkChain = async () => {
    setLoading(true);
    try {
      const result = await invoke<any>("check_custody_chain", { input: { case_id: caseId } });
      setChainCheck(result);
    } catch (e) {
      console.error(e);
      showToast(`❌ Custody check failed: ${e}`);
    }
    setLoading(false);
  };

  const exportAudit = async () => {
    try {
      const path = await invoke<string>("export_audit_log", { input: { case_id: caseId } });
      showToast(`📥 Audit log exported to: ${path}`);
    } catch (e) {
      console.error(e);
      showToast(`❌ Export failed: ${e}`);
    }
  };

  return (
    <div>
      {toast && (
        <div
          className="card"
          style={{
            position: "fixed",
            bottom: 24,
            right: 24,
            zIndex: 9999,
            background: "#1e293b",
            border: "1px solid var(--accent)",
            color: "var(--text-0)",
            padding: "10px 18px",
            fontWeight: 600,
            fontSize: 13,
            boxShadow: "0 10px 25px rgba(0,0,0,0.5)",
          }}
        >
          {toast}
        </div>
      )}

      <h2 style={{ fontSize: 22, fontWeight: 700, color: "var(--text-0)", marginBottom: 4 }}>Verify Evidence Integrity</h2>
      <p className="muted mb-4">Validate cryptographic SHA-256 evidence seals and export immutable audit logs</p>

      <div className="row gap-2 mb-4">
        <button className="btn btn-primary" onClick={verifyHashes} disabled={loading}>
          {loading ? "Verifying..." : "🔍 Verify Evidence Hashes"}
        </button>
        <button className="btn btn-ghost" onClick={checkChain} disabled={loading}>🔗 Check Custody Chain</button>
        <button className="btn btn-ghost" onClick={exportAudit}>📥 Export Audit Log</button>
      </div>

      {verification && (
        <div className="card mb-4">
          <h3 style={{ fontSize: 15, fontWeight: 600, marginBottom: 16 }}>Hash Verification Results</h3>
          <div className="grid-3 mb-4">
            <div className="card mb-0" style={{ textAlign: "center", padding: 16 }}>
              <div style={{ fontSize: 24, fontWeight: 700, color: "var(--success)", fontFamily: "var(--mono)" }}>{verification.verified}</div>
              <div className="muted text-xs">Verified Match</div>
            </div>
            <div className="card mb-0" style={{ textAlign: "center", padding: 16 }}>
              <div style={{ fontSize: 24, fontWeight: 700, color: "var(--danger)", fontFamily: "var(--mono)" }}>{verification.failed}</div>
              <div className="muted text-xs">Modified / Alert</div>
            </div>
            <div className="card mb-0" style={{ textAlign: "center", padding: 16 }}>
              <div style={{ fontSize: 24, fontWeight: 700, color: "var(--text-2)", fontFamily: "var(--mono)" }}>{verification.missing}</div>
              <div className="muted text-xs">Missing on Disk</div>
            </div>
          </div>
          {(verification.results || []).length === 0 ? (
            <div className="empty" style={{ padding: 24 }}>No evidence containers ingested in this case yet.</div>
          ) : (
            <table>
              <thead>
                <tr>
                  <th className="th">Evidence Container</th>
                  <th className="th">Original SHA-256</th>
                  <th className="th">Computed SHA-256</th>
                  <th className="th">Status</th>
                </tr>
              </thead>
              <tbody>
                {verification.results.map((r: any, i: number) => (
                  <tr key={i}>
                    <td className="td" style={{ fontWeight: 600 }}>{r.filename}</td>
                    <td className="td mono muted">{r.original_sha256 ? `${r.original_sha256.slice(0, 16)}…` : "—"}</td>
                    <td className="td mono muted">{r.current_sha256 ? `${r.current_sha256.slice(0, 16)}…` : "—"}</td>
                    <td className="td">
                      <span className={`badge ${r.status === "verified" ? "badge-green" : r.status === "modified" ? "badge-red" : "badge-gray"}`}>
                        {r.status}
                      </span>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      )}

      {chainCheck && (
        <div className="card">
          <h3 style={{ fontSize: 15, fontWeight: 600, marginBottom: 16 }}>Custody Chain Check</h3>
          <p>
            Chain Intact:{" "}
            <span className={`badge ${chainCheck.chain_intact || chainCheck.is_valid ? "badge-green" : "badge-red"}`}>
              {chainCheck.chain_intact || chainCheck.is_valid ? "YES — INTACT" : "ALERT — GAPS FOUND"}
            </span>
          </p>
          {chainCheck.events_count !== undefined && (
            <p className="muted" style={{ marginTop: 6, fontSize: 12 }}>Custody Events Logged: {chainCheck.events_count}</p>
          )}
          {Array.isArray(chainCheck.gaps) && chainCheck.gaps.length > 0 && (
            <div style={{ marginTop: 12 }}>
              <strong>Gaps Found:</strong>
              <ul style={{ paddingLeft: 20, marginTop: 8 }}>
                {chainCheck.gaps.map((g: any, i: number) => (
                  <li key={i}>{g.evidence}: {g.issue}</li>
                ))}
              </ul>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
