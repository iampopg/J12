export interface SearchEmail {
  id: string;
  evidence_id: string;
  message_id: string | null;
  from_addr: string;
  from_display: string | null;
  to_addrs: string;
  cc_addrs: string;
  subject: string | null;
  date_sent: string | null;
  date_sent_utc: string;
  folder_name?: string | null;
  folder_category: string;
  is_deleted: boolean;
  deleted_recovered: boolean;
  risk_score: number;
  flags: string | null;
  body_text?: string | null;
  body_html?: string | null;
  headers_raw?: string | null;
  snippet?: string | null;
  match_rank?: number;
}

export type SortField = "date" | "from" | "subject" | "risk" | "rank";

export interface SearchProps {
  caseId: string;
  evidenceFilter?: string | null;
  onSelectEmail?: (email: SearchEmail) => void;
  onViewEntity?: (email: string) => void;
}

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

export const quickPresets = [
  {
    label: "💸 BEC Wire & Bank Change",
    query: '"wire transfer" OR "bank details" OR "routing number" OR iban OR swift OR remittance',
  },
  {
    label: "🎭 Urgency / Secrecy Lures",
    query: '(urgent OR immediately OR "do not call") AND (wire OR payment OR invoice)',
  },
  {
    label: "🔑 Credential / MFA Phishing",
    query: '"verify your account" OR "password reset" OR mfa OR credentials OR "security notice"',
  },
  {
    label: "📤 Data Exfiltration",
    query: '"strictly confidential" OR "trade secret" OR mega OR dropbox OR "personal email"',
  },
  { label: "🚨 High-Risk Flagged", query: "risk:high" },
  { label: "🗑️ Deleted / Trash", query: "is:deleted" },
  { label: "📎 With Attachments", query: "has:attachment" },
];

export const operatorChips = [
  { op: "from:", desc: "Filter by sender email or name" },
  { op: "to:", desc: "Filter by recipient or CC" },
  { op: "subject:", desc: "Filter subject line" },
  { op: "risk:high", desc: "High-risk / BEC / spoofed items" },
  { op: "is:deleted", desc: "Soft-deleted & recovered items" },
  { op: "has:attachment", desc: "Messages containing files" },
  { op: "AND", desc: "Both terms required (fraud AND wire)" },
  { op: "OR", desc: "Either term matches (iban OR swift)" },
  { op: "NOT", desc: "Exclude noise (wire NOT newsletter)" },
  { op: 'NEAR("", 5)', desc: "Terms within 5 words of each other" },
];
