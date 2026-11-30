# J12 Forensic Investigation Platform

**A vendor-agnostic, court-admissible, open-source desktop email forensic investigation platform.**

![J12 Logo](j12-logo-v3.png)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Tauri](https://img.shields.io/badge/Tauri-2.0-blue.svg)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-1.82+-orange.svg)](https://www.rust-lang.org)
[![React](https://img.shields.io/badge/React-18-blue.svg)](https://react.dev)
[![Downloads](https://img.shields.io/github/v/release/iampopg/J12?label=Download%20Installers&color=22c55e)](https://github.com/iampopg/J12/releases/latest)
[![YouTube Guide](https://img.shields.io/badge/YouTube-Video%20Guide-FF0000?style=flat&logo=youtube&logoColor=white)](https://youtu.be/aDJ2EOdxdNY)

## 💻 Download Desktop Installers (Windows, macOS & Linux)

Pre-built native installers are available on the **[GitHub Releases Page](https://github.com/iampopg/J12/releases/latest)**:

| Platform | Installer Formats | Notes |
| :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | `.exe` (NSIS Setup) · `.msi` | Includes automatic WebView2 bootstrapper & native Outlook `.pst` / `.ost` / `.msg` support. *(If Windows SmartScreen appears, click **More info → Run anyway**).* |
| **macOS (Apple Silicon & Intel)** | `.dmg` (Universal) | Single Universal binary for M1–M4 and Intel Macs. |
| **Linux (Ubuntu / Debian)** | `.AppImage` · `.deb` | Standalone portable AppImage and Debian package. |

## 📺 Video Walkthrough & Demo Guide

Watch the complete hands-on walkthrough showing how to investigate email evidence from case setup to court-ready verification:

[![Watch How to Use J12 Forensic](https://img.youtube.com/vi/aDJ2EOdxdNY/maxresdefault.jpg)](https://youtu.be/aDJ2EOdxdNY)

▶️ **[Watch "How to Use J12 Forensic" on YouTube](https://youtu.be/aDJ2EOdxdNY)**

**What's covered in the video:**
- **0:00** — Introduction to J12 Forensic Platform
- **0:15** — Case Creation & Directory Settings
- **0:45** — Case Dashboard & Primary Target Dossier
- **1:25** — Evidence Ingestion Hub (File Import, Live IMAP & OAuth 2.0)
- **2:05** — Forensic Artifact Taxonomy Hub (Credentials, Crypto, Banking, Phone Numbers)
- **2:50** — Evidence Attachments Gallery & Email Detail Viewer
- **3:35** — Tagging Evidence & Adding Investigator Notes
- **4:20** — Email Messages & Advanced Search (Boolean & Piping)
- **4:45** — Communication Network Graph & Organic Force Mapping
- **5:15** — Entity Profiles & Person Resolution (Inspecting `swhite@enron.com` & 733 Recovered Deleted Emails)
- **5:50** — Incident Timeline & Activity Chronology
- **6:05** — Case Management, Chain of Custody & Evidence Integrity Verification

## Overview

J12 is a desktop application for email forensic investigation. It ingests mailbox data (EML/MBOX/PST/OST/MSG) and provides timeline-first investigation workflow with communication graph, fraud/anomaly detection, and court-ready reporting.

**Key Principles:**
- **Local-first:** All data stored locally, no cloud dependency
- **Forensic integrity:** SHA-256 hashing, chain of custody, audit logging
- **AI as assistant:** AI provides suggestions, not determinations
- **Open source:** MIT licensed, community-driven

## Features

### Evidence Acquisition & Extraction
- **Container & Archive Import:** Native pure-Rust `.PST`, `.OST`, `.MSG`, `.MBOX`, `.EML`, `.EMLX`, `.OLK15Message` (Outlook for Mac), Maildir (`cur`/`new`), and `.ZIP` archives (multi-file select, folder batch import, and OS drag-and-drop)
- **Workstation, Mounted Disk Image & Mobile Scanner:** Scans live workstations, mounted `.E01`/`.DD`/`.VHD` drives & KAPE triage folders (`Users/<custodian>`), and mobile extractions/backups across **Windows, macOS, Linux, Android, and iOS** (Outlook, Thunderbird, Apple Mail, Evolution, KMail, eM Client, Android Gmail/Samsung/K-9 SQLite, and unencrypted iOS `Manifest.db` backups)
- **Live Cloud / Server Streaming:** Incremental IMAP & POP3 TLS streaming with automatic deduplication

### Forensic & BEC Threat Analysis
- **BEC & Payment Diversion Engine:** Typosquat / homoglyph cousin-domain detection (even when SPF/DKIM pass), Reply-To financial thread hijacking, wire/IBAN urgency lures, and auto-forwarding rule header detection
- **Header & Auth Forensics:** `Received` hop chain reconstruction, clock-skew anomalies, and SPF/DKIM/DMARC/ARC verification
- **OPSEC Safe Viewer:** Sandboxed HTML email viewer blocking remote tracking pixels by default

### Investigation Workbenches
- **Command Dashboard:** Real-time message velocity & high-risk timeline chart, proportional folder distribution, and BEC threat radar
- **Advanced Search (`⌘K` / `Ctrl+K`):** Sub-millisecond SQLite FTS5 inverted index with 1-click BEC/Phishing playbooks and structured DFIR operators (`risk:critical`, `risk:high`, `is:deleted`, `has:attachment`, `from:`, `to:`, `subject:`)
- **Entity Dive, Network Graph & Timeline:** Counterparty communication mapping, temporal spike analysis, and recovered deleted-mail inspection
- **Artifacts & Attachments:** 12 artifact domains (IPs, URLs, crypto, banking, credentials, contacts), real binary MIME carving, and local OCR

### Multi-Page Forensic Dossier Reporting
- **Belkasoft-Style Paginated Reports:** Dedicated J12 Cover Page (Page 1) with numbered Table of Contents and J12 seal on every page
- **Complete Investigation Scope:** Per-case Investigator attribution, SHA-256 container provenance, folder hierarchy, BEC/security findings, extracted artifacts, entity network, carved attachment manifest, communications ledger, marked court exhibits, investigator notes, chain of custody, and sworn certification
- **Offline Export:** Print/Save as PDF and standalone self-contained HTML dossier export

## Quick Start (Build from Source)

### Prerequisites

- **Node.js** 20+ and npm 10+
- **Rust** stable toolchain (install via [rustup](https://rustup.rs/))

### Development Setup

```bash
# Clone the repository
git clone https://github.com/iampopg/J12.git
cd J12

# Install dependencies
npm install

# Launch the native desktop application in development mode
npm run app:dev

# Build production installers (.exe / .msi / .dmg / .AppImage / .deb)
npm run app:build
```

### Default Credentials

- **Username:** `admin`
- **Password:** `admin123`

**⚠️ Change default credentials in production!**

### Production Build

```bash
cd frontend && cargo tauri build
```

## Documentation

| Document | Description |
|----------|-------------|
| [README](README.md) | Project overview and quick start |
| [Installation](docs/INSTALLATION.md) | Detailed setup guide |
| [User Guide](docs/USER_GUIDE.md) | How to use the application |
| [Contributing](docs/CONTRIBUTING.md) | How to contribute |
| [Architecture](docs/ARCHITECTURE.md) | System architecture |
| [API Reference](docs/API_REFERENCE.md) | Backend API documentation |
| [Database Reference](docs/DATABASE_REFERENCE.md) | Complete database schema |
| [System Audit](docs/SYSTEM_AUDIT.md) | Complete system audit |
| [AI Architecture](docs/AI_ARCHITECTURE.md) | AI investigation engine design |
| [Security](docs/SECURITY.md) | Security policy |
| [Changelog](docs/CHANGELOG.md) | Version history |
| [Roadmap](docs/ROADMAP.md) | Planned features |

## Project Structure

```
J12/
├── frontend/              # React frontend
│   ├── src/
│   │   ├── components/    # Reusable UI components
│   │   ├── views/         # Page-level views
│   │   ├── pages/         # Top-level pages
│   │   └── utils/         # Utility functions
│   └── package.json
├── src-tauri/             # Rust backend
│   ├── src/
│   │   ├── commands/      # Tauri command handlers
│   │   ├── ai.rs          # AI integration
│   │   ├── analysis.rs    # Analysis engines
│   │   ├── db.rs          # Database layer
│   │   ├── models.rs      # Data structures
│   │   └── main.rs        # Application entry
│   └── Cargo.toml
├── docs/                  # Documentation
└── LICENSE                # MIT License
```

## Architecture

```
┌─────────────────────────────────────────────┐
│           Frontend (React + TypeScript)      │
│  Components → Views → Pages → Utils         │
└─────────────────────────────────────────────┘
                      │
              Tauri IPC Bridge
                      │
┌─────────────────────────────────────────────┐
│              Backend (Rust)                  │
│  Commands → Analysis → AI → Parser          │
└─────────────────────────────────────────────┘
                      │
┌─────────────────────────────────────────────┐
│            Database (SQLite)                 │
│  25 tables, 38 indexes, WAL mode            │
└─────────────────────────────────────────────┘
```

See [Architecture](docs/ARCHITECTURE.md) for detailed information.

## Database

- **25 tables** with full relationships
- **38 indexes** for performance optimization
- **WAL mode** for concurrent read/write
- **Migration system** for schema updates

See [Database Reference](docs/DATABASE_REFERENCE.md) for complete schema.

## AI Integration

J12 supports multiple AI providers:

| Provider | Type | Privacy |
|----------|------|---------|
| **Ollama** | Local | ✅ Fully private |
| **OpenAI** | Cloud | ⚠️ Data shared |
| **Anthropic** | Cloud | ⚠️ Data shared |
| **OpenRouter** | Cloud | ⚠️ Data shared |
| **kilo.ai** | Cloud | ⚠️ Data shared |

**Recommendation:** Use Ollama for sensitive investigations.

## Security

- All data stored locally
- No telemetry or tracking
- SHA-256/SHA-512 evidence hashing
- Chain of custody tracking
- Audit logging for all actions

See [Security Policy](docs/SECURITY.md) for more information.

## Contributing

We welcome contributions! See [Contributing Guide](docs/CONTRIBUTING.md) for:

- Development setup
- Coding standards
- Pull request process
- Code review guidelines

## Roadmap

See [Roadmap](docs/ROADMAP.md) for planned features:

- **v1.1:** Stability & polish
- **v1.2:** Enhanced analysis
- **v1.3:** Collaboration features
- **v2.0:** Database encryption
- **v2.1:** Advanced AI
- **v3.0:** Enterprise features

## License

This project is licensed under the MIT License - see [LICENSE](LICENSE) for details.

## Credits

Inspired by Abiola June 12 — Branding is green J + white 12.

## Support

- **Documentation:** See `docs/` directory
- **Issues:** Open a GitHub issue
- **Discussions:** Use GitHub discussions

---

*Built with Tauri, React, and Rust*
