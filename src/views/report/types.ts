export interface ReportSection {
  id: string;
  title: string;
  description: string;
  enabled: boolean;
}

export interface Exhibit {
  id: string;
  exhibit_number: string;
  email_id: string;
  from_addr: string;
  from_display: string | null;
  subject: string;
  date_sent: string;
  sha256: string;
  notes: string;
}

export interface ReportData {
  case_info: any;
  executive_summary?: string;
  methodology?: any;
  custody_chain: any[];
  evidence_inventory: any[];
  findings: any[];
  entities?: any[];
  artifacts?: any[];
  case_notes?: any[];
  tagged_emails?: any[];
  email_stats?: any;
  hash_manifest?: any[];
  target_profile?: any;
  folder_breakdown?: any[];
  attachments_manifest?: any[];
  key_messages_ledger?: any[];
  generated_at?: string;
}

export const REPORT_SECTIONS: ReportSection[] = [
  { id: "case_info", title: "1. Executive Summary & Case Overview", description: "Case metadata, investigator attribution, subject identity, and volume metrics", enabled: true },
  { id: "sources", title: "2. Evidence Sources & Folder Structure", description: "Cryptographic SHA-256 containers and complete mailbox folder hierarchy", enabled: true },
  { id: "findings", title: "3. Security Findings, BEC & Spoofing Matrix", description: "All flagged BEC, cousin domain, authentication, and payload threats", enabled: true },
  { id: "artifacts", title: "4. Extracted Artifacts & Entity Network", description: "IOCs, IPs, URLs, financial identifiers, and top correspondent graph", enabled: true },
  { id: "attachments", title: "5. Carved Attachments & File Manifest", description: "Complete inventory of extracted files, MIME types, sizes, and SHA-256 hashes", enabled: true },
  { id: "key_ledger", title: "6. Communications Ledger, Exhibits & Tags", description: "Evidentiary email ledger, court exhibits, and investigator-tagged messages", enabled: true },
  { id: "custody", title: "7. Case Notes, Chain of Custody & Certification", description: "Investigator notes, immutable custody log, and sworn signature block", enabled: true },
];

export function cleanDisplayName(name: string | null): string {
  if (!name) return "";
  let cleaned = name
    .replace(/@ENRON.*$/g, "")
    .replace(/IMCEANOTES-[^<]*/g, "")
    .replace(/<[^>]*>/g, "")
    .replace(/"/g, "")
    .replace(/\s+/g, " ")
    .trim();
  if (cleaned.includes("@")) {
    return cleaned.split("@")[0].trim() || cleaned;
  }
  return cleaned;
}
