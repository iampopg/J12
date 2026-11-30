import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { AuthProvider } from "./auth";
import { AcquisitionProvider } from "./context/AcquisitionContext";
import { CaseListPage } from "./pages/CaseListPage";
import { CaseWorkspace } from "./pages/CaseWorkspace";

function Routes() {
  const [activeCase, setActiveCase] = useState<string | null>(null);
  const [booting, setBooting] = useState(true);

  useEffect(() => {
    let mounted = true;
    invoke<Array<{ id: string }>>("case_list")
      .then((cases) => {
        if (!mounted) return;
        if (cases && cases.length > 0) {
          const savedId = localStorage.getItem("j12_active_case_id");
          const matched = savedId ? cases.find((c) => c.id === savedId) : null;
          const initialId = matched ? matched.id : cases[0].id;
          localStorage.setItem("j12_active_case_id", initialId);
          setActiveCase(initialId);
        }
      })
      .catch(() => {})
      .finally(() => {
        if (mounted) setBooting(false);
      });
    return () => {
      mounted = false;
    };
  }, []);

  const handleSelectCase = (id: string) => {
    localStorage.setItem("j12_active_case_id", id);
    setActiveCase(id);
  };

  const handleBackToCases = () => {
    setActiveCase(null);
  };

  if (booting) {
    return (
      <div className="app">
        <div className="empty" style={{ height: "100vh", display: "flex", alignItems: "center", justifyContent: "center" }}>
          <span className="spinner" style={{ marginRight: 10 }} /> Opening Forensic Command Dashboard...
        </div>
      </div>
    );
  }

  if (!activeCase) return <CaseListPage onSelectCase={handleSelectCase} />;
  return <CaseWorkspace caseId={activeCase} onBack={handleBackToCases} />;
}

export default function App() {
  return (
    <AuthProvider>
      <AcquisitionProvider>
        <Routes />
      </AcquisitionProvider>
    </AuthProvider>
  );
}
