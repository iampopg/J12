//! Local mail client auto-discovery (Outlook, Thunderbird, Apple Mail), multi-file picker,
//! `.zip` archive extractor, and recursive mail directory ingestion.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use serde::Serialize;
use sha2::{Digest, Sha256, Sha512};

use crate::parser::{self, RawEmail};
use crate::pst;

#[derive(Debug, Serialize, Clone)]
pub struct DiscoveredMailStore {
    pub client: String,
    pub label: String,
    pub path: String,
    pub format: String,
    pub size_bytes: u64,
}

#[tauri::command]
pub async fn open_files_dialog() -> Result<Vec<String>, String> {
    let filetypes = &[
        "pst", "ost", "mbox", "mbx", "eml", "emlx", "msg", "olk15message", "olk14message", "db", "sqlite", "zip", "txt",
    ];
    let files = rfd::AsyncFileDialog::new()
        .add_filter(
            "Email Evidence, Mobile DBs & Archives",
            filetypes,
        )
        .set_title("Select One or More Email Evidence Files")
        .pick_files()
        .await
        .unwrap_or_default();

    Ok(files
        .into_iter()
        .map(|f| f.path().to_string_lossy().to_string())
        .collect())
}

fn dir_size_limited(path: &Path, depth: usize) -> u64 {
    if depth == 0 {
        return 0;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                total += meta.len();
            } else if meta.is_dir() {
                total += dir_size_limited(&entry.path(), depth - 1);
            }
        }
    }
    total
}

fn is_thunderbird_mbox_file(path: &Path) -> bool {
    let Ok(meta) = path.metadata() else {
        return false;
    };
    if !meta.is_file() || meta.len() < 64 {
        return false;
    }
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        let lower = ext.to_lowercase();
        if matches!(
            lower.as_str(),
            "msf" | "dat" | "json" | "sqlite" | "ini" | "html" | "txt" | "lock" | "bak"
        ) {
            return false;
        }
    }
    let Ok(mut f) = fs::File::open(path) else {
        return false;
    };
    let mut head = [0u8; 64];
    let n = f.read(&mut head).unwrap_or(0);
    let prefix = String::from_utf8_lossy(&head[..n]);
    prefix.starts_with("From ") || prefix.contains("Return-Path:") || prefix.contains("Received:")
}

fn scan_tree_for_stores(
    root: &Path,
    client: &str,
    depth: usize,
    out: &mut Vec<DiscoveredMailStore>,
) {
    if depth == 0 || !root.exists() || out.len() >= 60 {
        return;
    }
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Store")
            .to_string();
        let lower = name.to_lowercase();

        if path.is_dir() {
            if client == "Apple Mail" && lower.ends_with(".mbox") {
                let sz = dir_size_limited(&path, 5);
                if sz > 0 {
                    out.push(DiscoveredMailStore {
                        client: client.to_string(),
                        label: name,
                        path: path.to_string_lossy().to_string(),
                        format: "folder".to_string(),
                        size_bytes: sz,
                    });
                }
                continue;
            }
            scan_tree_for_stores(&path, client, depth - 1, out);
        } else if let Ok(meta) = path.metadata() {
            if lower.ends_with(".pst") || lower.ends_with(".ost") {
                let fmt = if lower.ends_with(".ost") { "ost" } else { "pst" };
                out.push(DiscoveredMailStore {
                    client: client.to_string(),
                    label: name,
                    path: path.to_string_lossy().to_string(),
                    format: fmt.to_string(),
                    size_bytes: meta.len(),
                });
            } else if client == "Thunderbird" && is_thunderbird_mbox_file(&path) {
                let parent_lbl = path
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|s| s.to_str())
                    .unwrap_or("Mail");
                out.push(DiscoveredMailStore {
                    client: client.to_string(),
                    label: format!("{} / {}", parent_lbl, name),
                    path: path.to_string_lossy().to_string(),
                    format: "mbox".to_string(),
                    size_bytes: meta.len(),
                });
            }
        }
    }
}

/// Auto-discover local Outlook, Thunderbird, and Apple Mail stores across Windows, macOS, and Linux.
#[tauri::command]
pub async fn discover_local_mail_clients() -> Result<Vec<DiscoveredMailStore>, String> {
    let mut stores = Vec::new();
    let home = dirs::home_dir().unwrap_or_default();

    // 1. Microsoft Outlook (Windows + macOS Documents)
    if let Some(docs) = dirs::document_dir() {
        scan_tree_for_stores(&docs.join("Outlook Files"), "Outlook", 3, &mut stores);
    }
    if let Some(local_data) = dirs::data_local_dir() {
        scan_tree_for_stores(&local_data.join("Microsoft").join("Outlook"), "Outlook", 3, &mut stores);
    }
    if !home.as_os_str().is_empty() {
        // 2. Mozilla Thunderbird (Windows AppData\Roaming, macOS Library, Linux ~/.thunderbird)
        if let Some(roaming) = dirs::data_dir() {
            scan_tree_for_stores(&roaming.join("Thunderbird").join("Profiles"), "Thunderbird", 5, &mut stores);
        }
        scan_tree_for_stores(
            &home.join("Library").join("Thunderbird").join("Profiles"),
            "Thunderbird",
            5,
            &mut stores,
        );
        scan_tree_for_stores(&home.join(".thunderbird"), "Thunderbird", 5, &mut stores);

        // 3. Apple Mail (macOS ~/Library/Mail/V*)
        scan_tree_for_stores(&home.join("Library").join("Mail"), "Apple Mail", 5, &mut stores);
    }

    stores.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    stores.dedup_by(|a, b| a.path == b.path);
    Ok(stores)
}

fn collect_supported_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth == 0 || out.len() >= 25_000 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            collect_supported_files(&p, depth - 1, out);
        } else {
            let fname_lower = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
            if fname_lower == "envelope index" || fname_lower == "manifest.db" {
                out.push(p);
                continue;
            }
            if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                let lower = ext.to_lowercase();
                if matches!(
                    lower.as_str(),
                    "eml" | "emlx" | "msg" | "mbox" | "mbx" | "pst" | "ost" | "olk15message" | "olk14message" | "db" | "sqlite" | "sqlite3"
                ) {
                    out.push(p);
                } else if p.parent().and_then(|d| d.file_name()).and_then(|n| n.to_str()).map(|n| n == "cur" || n == "new").unwrap_or(false) {
                    // Maildir filenames often contain `:2,S` which Path::extension treats as an extension
                    if pst::client_formats::sniff_extensionless_mail_file(&p).is_some() {
                        out.push(p);
                    }
                }
            } else if pst::client_formats::sniff_extensionless_mail_file(&p).is_some() {
                out.push(p);
            }
        }
    }
}

/// Compute deterministic SHA-256, SHA-512, and total byte size across all mail files in a directory.
pub fn compute_directory_hashes(dir: &Path) -> Result<(String, String, u64), String> {
    let mut files = Vec::new();
    collect_supported_files(dir, 8, &mut files);
    if files.is_empty() {
        return Err("No supported email files (.eml, .emlx, .msg, .mbox, .pst, .ost) found in folder".to_string());
    }
    let mut h256 = Sha256::new();
    let mut h512 = Sha512::new();
    let mut total_bytes = 0u64;
    let mut buf = [0u8; 8192];

    for fpath in files {
        if let Ok(mut f) = fs::File::open(&fpath) {
            loop {
                let n = f.read(&mut buf).unwrap_or(0);
                if n == 0 {
                    break;
                }
                h256.update(&buf[..n]);
                h512.update(&buf[..n]);
                total_bytes += n as u64;
            }
        }
    }

    Ok((
        format!("{:x}", h256.finalize()),
        format!("{:x}", h512.finalize()),
        total_bytes,
    ))
}

/// Parse all supported mail files inside a directory (e.g., Apple Mail `.mbox` bundle or EML batch folder).
pub fn parse_mail_directory(dir: &Path) -> Result<Vec<RawEmail>, String> {
    let mut files = Vec::new();
    collect_supported_files(dir, 8, &mut files);
    if files.is_empty() {
        return Err("No supported email files found in directory".to_string());
    }

    let mut all_emails = Vec::new();
    for fpath in files {
        let fname_lower = fpath.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
        let ext = fpath.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let parsed = if fname_lower == "envelope index" || fname_lower == "manifest.db" {
            pst::parse_sqlite_mail_store(&fpath)
        } else {
            match ext.as_str() {
                "emlx" => pst::parse_emlx(&fpath),
                "eml" => parser::parse_eml(&fpath),
                "msg" => pst::parse_msg(&fpath),
                "mbox" | "mbx" => parser::parse_mbox(&fpath),
                "pst" | "ost" => pst::PstParser::parse(&fpath),
                "olk15message" | "olk14message" => pst::parse_olk_message(&fpath),
                "db" | "sqlite" | "sqlite3" => pst::parse_sqlite_mail_store(&fpath),
                _ => match pst::client_formats::sniff_extensionless_mail_file(&fpath) {
                    Some("mbox") => parser::parse_mbox(&fpath),
                    Some("eml") => parser::parse_eml(&fpath),
                    Some("sqlite_mail") => pst::parse_sqlite_mail_store(&fpath),
                    _ => continue,
                },
            }
        };
        if let Ok(mut batch) = parsed {
            let parent_folder = fpath
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("Folder Import")
                .to_string();
            for em in &mut batch {
                if em.folder_name.is_none() {
                    let (cat, rec) = pst::classify_folder(&parent_folder);
                    em.folder_name = Some(parent_folder.clone());
                    if em.folder_category == "other" {
                        em.folder_category = cat;
                        em.recovery_status = rec;
                    }
                }
            }
            all_emails.extend(batch);
        }
    }
    Ok(all_emails)
}

/// Extract and parse `.eml`, `.emlx`, `.msg`, or `.mbox` files from a `.zip` archive (e.g. Google Takeout / Quarantine).
pub fn parse_zip_archive(path: &Path) -> Result<Vec<RawEmail>, String> {
    let file = fs::File::open(path).map_err(|e| format!("Failed to open ZIP archive: {}", e))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Invalid ZIP archive: {}", e))?;

    let tmp_root = std::env::temp_dir().join(format!("j12_zip_{}", crate::db::generate_id()));
    fs::create_dir_all(&tmp_root).map_err(|e| e.to_string())?;

    for idx in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(idx) else { continue };
        if entry.is_dir() {
            continue;
        }
        let raw_name = entry.name().to_string();
        let ext = Path::new(&raw_name)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if !matches!(ext.as_str(), "eml" | "emlx" | "msg" | "mbox" | "mbx" | "pst" | "ost") {
            continue;
        }
        let safe_name = format!("{}_{}", idx, crate::os_utils::sanitize_filename(&raw_name));
        let out_file = tmp_root.join(safe_name);
        if let Ok(mut dest) = fs::File::create(&out_file) {
            let _ = std::io::copy(&mut entry, &mut dest);
        }
    }

    let result = parse_mail_directory(&tmp_root);
    let _ = fs::remove_dir_all(&tmp_root);
    result
}
