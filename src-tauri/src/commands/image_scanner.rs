//! Multi-OS Forensic Target & Mounted Image Mail Client Scanner.
//! Supports:
//! - Live Workstation (`host`)
//! - Mounted Disk Images / KAPE / Forensic Triage Folders (`image`)
//! - Mobile Device Backups, Extractions (UFED / Cellebrite / iLEAPP / ADB) & USB Detection (`mobile`)
//! Covers Windows, macOS, Linux, Android, and iOS email client storage paths.

use std::fs;
use std::path::Path;
#[cfg(target_os = "windows")]
use std::path::PathBuf;
use std::process::Command;
use serde::Serialize;

use crate::os_utils::configure_hidden_command;
use crate::pst::client_formats::{is_sqlite_file, sniff_extensionless_mail_file};

#[derive(Debug, Serialize, Clone)]
pub struct MountedVolumeInfo {
    pub label: String,
    pub path: String,
    pub kind: String, // "volume" | "ios_backup"
    pub encrypted: bool,
}

#[derive(Debug, Serialize, Clone)]
pub struct ConnectedMobileDevice {
    pub platform: String, // "Android" | "iOS"
    pub identifier: String,
    pub model: String,
    pub status: String,
    pub guidance: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct TargetEnvironmentInfo {
    pub host_os: String,
    pub volumes: Vec<MountedVolumeInfo>,
    pub mobile_backups: Vec<MountedVolumeInfo>,
    pub usb_devices: Vec<ConnectedMobileDevice>,
}

#[derive(Debug, Serialize, Clone)]
pub struct ForensicMailStore {
    pub os_family: String,
    pub client: String,
    pub custodian: String,
    pub label: String,
    pub path: String,
    pub format: String,
    pub size_bytes: u64,
    pub encrypted: bool,
}

fn dir_size_quick(path: &Path, depth: usize) -> u64 {
    if depth == 0 { return 0; }
    let Ok(entries) = fs::read_dir(path) else { return 0 };
    entries.flatten().take(400).filter_map(|e| {
        let m = e.metadata().ok()?;
        Some(if m.is_file() { m.len() } else if m.is_dir() { dir_size_quick(&e.path(), depth - 1) } else { 0 })
    }).sum()
}

fn is_ios_backup_encrypted(backup_dir: &Path) -> bool {
    if let Ok(bytes) = fs::read(backup_dir.join("Manifest.plist")) {
        let text = String::from_utf8_lossy(&bytes);
        if let Some(pos) = text.find("IsEncrypted") {
            if text[pos..text.len().min(pos + 120)].contains("<true/>") { return true; }
        }
    }
    let mdb = backup_dir.join("Manifest.db");
    mdb.exists() && !is_sqlite_file(&mdb)
}

fn detect_usb_mobile_devices() -> Vec<ConnectedMobileDevice> {
    let mut devices = Vec::new();

    // 1. Check Android ADB (`adb devices -l`) if available
    let mut adb = Command::new("adb");
    adb.arg("devices").arg("-l");
    configure_hidden_command(&mut adb);
    if let Ok(out) = adb.output() {
        if out.status.success() {
            let stdout = String::from_utf8_lossy(&out.stdout);
            for line in stdout.lines().skip(1) {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('*') {
                    continue;
                }
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    let serial = parts[0].to_string();
                    let state = parts[1].to_string();
                    let model = parts
                        .iter()
                        .find_map(|p| p.strip_prefix("model:"))
                        .unwrap_or("Android Device")
                        .replace('_', " ");
                    devices.push(ConnectedMobileDevice {
                        platform: "Android".to_string(),
                        identifier: serial,
                        model,
                        status: state,
                        guidance: "Connected via USB/ADB. Point scanner at an ADB / Cellebrite / UFED extracted folder (`data/data` or `/sdcard/Download`) to parse Gmail, Samsung Email, Outlook, or K-9 databases.".to_string(),
                    });
                }
            }
        }
    }

    // 2. Check iOS (`idevice_id -l`) if libimobiledevice is installed
    let mut idev = Command::new("idevice_id");
    idev.arg("-l");
    configure_hidden_command(&mut idev);
    if let Ok(out) = idev.output() {
        if out.status.success() {
            for udid in String::from_utf8_lossy(&out.stdout).lines() {
                let u = udid.trim();
                if !u.is_empty() {
                    devices.push(ConnectedMobileDevice {
                        platform: "iOS".to_string(),
                        identifier: u.to_string(),
                        model: "Apple iPhone / iPad".to_string(),
                        status: "connected".to_string(),
                        guidance: "iOS sandboxes live mail over USB. Create an unencrypted local backup in Finder / iTunes (or load a UFED / iLEAPP extraction), then select it below.".to_string(),
                    });
                }
            }
        }
    }

    // 3. Fallback macOS USB check for connected iPhone/iPad/Android even without ADB/libimobiledevice
    #[cfg(target_os = "macos")]
    if devices.is_empty() {
        let mut sp = Command::new("system_profiler");
        sp.arg("SPUSBDataType").arg("-detailLevel").arg("mini");
        if let Ok(out) = sp.output() {
            let txt = String::from_utf8_lossy(&out.stdout);
            for keyword in ["iPhone", "iPad", "Android", "Pixel", "Samsung"] {
                if txt.contains(keyword) {
                    let is_ios = keyword == "iPhone" || keyword == "iPad";
                    devices.push(ConnectedMobileDevice {
                        platform: if is_ios { "iOS".to_string() } else { "Android".to_string() },
                        identifier: "USB-Connected".to_string(),
                        model: keyword.to_string(),
                        status: "usb_detected".to_string(),
                        guidance: if is_ios {
                            "USB device detected. Run a local unencrypted Finder/iTunes backup (auto-listed below) or browse an extracted UFED/iLEAPP folder.".to_string()
                        } else {
                            "USB device detected. Export an ADB/UFED extraction folder and browse to it below to parse mobile email SQLite stores.".to_string()
                        },
                    });
                    break;
                }
            }
        }
    }

    devices
}

/// List mounted volumes/disk images, local iOS backups, and USB-connected mobile devices.
#[tauri::command]
pub async fn list_mounted_targets() -> Result<TargetEnvironmentInfo, String> {
    let mut volumes = Vec::new();
    let mut mobile_backups = Vec::new();

    #[cfg(target_os = "macos")]
    {
        if let Ok(entries) = fs::read_dir("/Volumes") {
            for e in entries.flatten() {
                let p = e.path();
                let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
                if !name.is_empty() && name != "Macintosh HD" && p.is_dir() {
                    volumes.push(MountedVolumeInfo {
                        label: name,
                        path: p.to_string_lossy().to_string(),
                        kind: "volume".to_string(),
                        encrypted: false,
                    });
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        for letter in b'D'..=b'Z' {
            let drive = format!("{}:\\", letter as char);
            let p = PathBuf::from(&drive);
            if p.exists() {
                volumes.push(MountedVolumeInfo {
                    label: format!("Drive ({}:)", letter as char),
                    path: drive,
                    kind: "volume".to_string(),
                    encrypted: false,
                });
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        for mount_parent in ["/mnt", "/media", "/run/media"] {
            if let Ok(entries) = fs::read_dir(mount_parent) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        let lbl = p.file_name().and_then(|n| n.to_str()).unwrap_or("Mount").to_string();
                        volumes.push(MountedVolumeInfo {
                            label: lbl,
                            path: p.to_string_lossy().to_string(),
                            kind: "volume".to_string(),
                            encrypted: false,
                        });
                    }
                }
            }
        }
    }

    // Discover local iOS MobileSync backups on macOS & Windows
    let mut backup_roots = Vec::new();
    if let Some(home) = dirs::home_dir() {
        backup_roots.push(home.join("Library/Application Support/MobileSync/Backup"));
        backup_roots.push(home.join("Apple/MobileSync/Backup"));
    }
    if let Some(roaming) = dirs::data_dir() {
        backup_roots.push(roaming.join("Apple Computer/MobileSync/Backup"));
    }
    for broot in backup_roots {
        if let Ok(entries) = fs::read_dir(&broot) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() && (p.join("Manifest.db").exists() || p.join("Manifest.plist").exists()) {
                    let udid = p.file_name().and_then(|n| n.to_str()).unwrap_or("iOS Backup").to_string();
                    let enc = is_ios_backup_encrypted(&p);
                    mobile_backups.push(MountedVolumeInfo {
                        label: format!("iOS Backup ({})", &udid[..udid.len().min(12)]),
                        path: p.to_string_lossy().to_string(),
                        kind: "ios_backup".to_string(),
                        encrypted: enc,
                    });
                }
            }
        }
    }

    Ok(TargetEnvironmentInfo {
        host_os: std::env::consts::OS.to_string(),
        volumes,
        mobile_backups,
        usb_devices: detect_usb_mobile_devices(),
    })
}

fn push_store(
    out: &mut Vec<ForensicMailStore>, os_family: &str, client: &str, custodian: &str,
    label: String, path: &Path, format: &str, size_bytes: u64, encrypted: bool,
) {
    if size_bytes == 0 || out.len() >= 150 { return; }
    let path_str = path.to_string_lossy().to_string();
    if out.iter().any(|x| x.path == path_str) { return; }
    out.push(ForensicMailStore {
        os_family: os_family.to_string(), client: client.to_string(), custodian: custodian.to_string(),
        label, path: path_str, format: format.to_string(), size_bytes, encrypted,
    });
}

#[allow(clippy::too_many_arguments)]
fn walk_for_stores(
    dir: &Path,
    os_hint: &str,
    client_hint: &str,
    custodian: &str,
    depth: usize,
    out: &mut Vec<ForensicMailStore>,
) {
    if depth == 0 || !dir.exists() || out.len() >= 150 {
        return;
    }
    // Check iOS Backup root (`Manifest.db` / `Manifest.plist`)
    if dir.join("Manifest.db").exists() || dir.join("Manifest.plist").exists() {
        let enc = is_ios_backup_encrypted(dir);
        let mdb = dir.join("Manifest.db");
        let sz = dir_size_quick(dir, 2);
        let target = if mdb.exists() { mdb } else { dir.to_path_buf() };
        push_store(
            out,
            "iOS",
            "iOS Finder/iTunes Backup",
            custodian,
            format!("MobileSync Backup ({})", if enc { "Encrypted" } else { "Unencrypted" }),
            &target,
            "sqlite_mail",
            sz.max(1024),
            enc,
        );
        return;
    }

    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        let lower = name.to_lowercase();

        if p.is_dir() {
            // Skip massive non-mail system trees when scanning broad image roots
            if matches!(
                lower.as_str(),
                "windows" | "program files" | "program files (x86)" | "$recycle.bin" | "system volume information"
                | "node_modules" | ".git" | "applications" | "system" | "caches" | "steam"
            ) {
                continue;
            }
            // Apple Mail `.mbox` directory bundle
            if lower.ends_with(".mbox") {
                let sz = dir_size_quick(&p, 5);
                push_store(out, "macOS", "Apple Mail", custodian, name, &p, "folder", sz, false);
                continue;
            }
            // Linux / BSD Maildir (`cur` + `new` subdirectories)
            if p.join("cur").is_dir() && p.join("new").is_dir() {
                let sz = dir_size_quick(&p, 3);
                let client = if client_hint.is_empty() { "Maildir (Evolution / KMail / Mutt)" } else { client_hint };
                push_store(out, if os_hint.is_empty() { "Linux" } else { os_hint }, client, custodian, format!("Maildir: {}", name), &p, "folder", sz, false);
                continue;
            }
            // Outlook for Mac Messages folder containing `.olk15Message` / `.olk14Message`
            if lower == "messages" && p.to_string_lossy().contains("Outlook") {
                let sz = dir_size_quick(&p, 4);
                push_store(out, "macOS", "Outlook for Mac", custodian, "Outlook Profile Messages (.olk15Message)".to_string(), &p, "folder", sz, false);
                continue;
            }
            walk_for_stores(&p, os_hint, client_hint, custodian, depth - 1, out);
        } else if let Ok(meta) = p.metadata() {
            let sz = meta.len();
            if sz < 64 {
                continue;
            }
            if lower.ends_with(".pst") || lower.ends_with(".ost") {
                let fmt = if lower.ends_with(".ost") { "ost" } else { "pst" };
                let os_f = if os_hint.is_empty() { "Windows" } else { os_hint };
                push_store(out, os_f, "Microsoft Outlook", custodian, name, &p, fmt, sz, false);
            } else if lower.starts_with("mailstore.") && lower.ends_with(".db") && is_sqlite_file(&p) {
                push_store(out, "Android", "Gmail (Android)", custodian, name, &p, "sqlite_mail", sz, false);
            } else if lower == "emailprovider.db" && is_sqlite_file(&p) {
                push_store(out, "Android", "Samsung / AOSP Email", custodian, name, &p, "sqlite_mail", sz, false);
            } else if lower == "envelope index" && is_sqlite_file(&p) {
                let os_f = if p.to_string_lossy().contains("mobile") { "iOS" } else { "macOS" };
                push_store(out, os_f, "Apple Mail Index", custodian, "Envelope Index (SQLite)".to_string(), &p, "sqlite_mail", sz, false);
            } else if (lower == "mail_data.dat" || lower == "mail_index.dat" || lower == "store.db") && is_sqlite_file(&p) {
                let cl = if p.to_string_lossy().to_lowercase().contains("mailbird") { "Mailbird" } else { "eM Client / SQLite Mail" };
                push_store(out, if os_hint.is_empty() { "Windows" } else { os_hint }, cl, custodian, name, &p, "sqlite_mail", sz, false);
            } else if (lower.ends_with(".db") || lower.ends_with(".sqlite"))
                && (p.to_string_lossy().contains("k9") || p.to_string_lossy().contains("thunderbird.android") || lower == "global-messages-db.sqlite")
                && is_sqlite_file(&p)
            {
                let cl = if lower == "global-messages-db.sqlite" { "Thunderbird Gloda DB" } else { "K-9 / Thunderbird Mobile" };
                push_store(out, if os_hint.is_empty() { "Android" } else { os_hint }, cl, custodian, name, &p, "sqlite_mail", sz, false);
            } else if lower.ends_with(".mbox") || lower.ends_with(".mbx") {
                let cl = if client_hint.is_empty() { "MBOX Store" } else { client_hint };
                push_store(out, if os_hint.is_empty() { "Cross-Platform" } else { os_hint }, cl, custodian, name, &p, "mbox", sz, false);
            } else if p.extension().is_none() {
                if let Some(kind) = sniff_extensionless_mail_file(&p) {
                    if kind == "mbox" {
                        let parent_lbl = p.parent().and_then(|x| x.file_name()).and_then(|s| s.to_str()).unwrap_or("Mail");
                        let cl = if client_hint.is_empty() { "Thunderbird / Unix MBOX" } else { client_hint };
                        push_store(out, if os_hint.is_empty() { "Cross-Platform" } else { os_hint }, cl, custodian, format!("{} / {}", parent_lbl, name), &p, "mbox", sz, false);
                    }
                }
            }
        }
    }
}

fn scan_user_home(user_dir: &Path, custodian: &str, target_os: &str, out: &mut Vec<ForensicMailStore>) {
    let want_win = target_os == "auto" || target_os == "windows";
    let want_mac = target_os == "auto" || target_os == "macos";
    let want_lin = target_os == "auto" || target_os == "linux";

    if want_win {
        walk_for_stores(&user_dir.join("Documents/Outlook Files"), "Windows", "Microsoft Outlook", custodian, 3, out);
        walk_for_stores(&user_dir.join("My Documents/Outlook Files"), "Windows", "Microsoft Outlook", custodian, 3, out);
        walk_for_stores(&user_dir.join("AppData/Local/Microsoft/Outlook"), "Windows", "Microsoft Outlook", custodian, 3, out);
        walk_for_stores(&user_dir.join("AppData/Local/Packages/microsoft.windowscommunicationsapps_8wekyb3d8bbwe"), "Windows", "Windows Mail / New Outlook", custodian, 5, out);
        walk_for_stores(&user_dir.join("AppData/Roaming/Thunderbird/Profiles"), "Windows", "Mozilla Thunderbird", custodian, 5, out);
        walk_for_stores(&user_dir.join("AppData/Roaming/PostboxApp/Profiles"), "Windows", "Postbox", custodian, 5, out);
        walk_for_stores(&user_dir.join("AppData/Roaming/eM Client"), "Windows", "eM Client", custodian, 4, out);
        walk_for_stores(&user_dir.join("AppData/Local/Mailbird"), "Windows", "Mailbird", custodian, 4, out);
        walk_for_stores(&user_dir.join("AppData/Roaming/Claws-mail"), "Windows", "Claws Mail", custodian, 4, out);
        walk_for_stores(&user_dir.join("AppData/Roaming/The Bat!"), "Windows", "The Bat!", custodian, 4, out);
    }
    if want_mac {
        walk_for_stores(&user_dir.join("Library/Mail"), "macOS", "Apple Mail", custodian, 5, out);
        walk_for_stores(&user_dir.join("Library/Group Containers/UBF8T346G9.Office/Outlook"), "macOS", "Outlook for Mac", custodian, 6, out);
        walk_for_stores(&user_dir.join("Library/Thunderbird/Profiles"), "macOS", "Mozilla Thunderbird", custodian, 5, out);
        walk_for_stores(&user_dir.join("Library/Application Support/PostboxApp/Profiles"), "macOS", "Postbox", custodian, 5, out);
        walk_for_stores(&user_dir.join("Library/Application Support/Mailspring"), "macOS", "Mailspring", custodian, 4, out);
    }
    if want_lin {
        walk_for_stores(&user_dir.join(".thunderbird"), "Linux", "Mozilla Thunderbird", custodian, 5, out);
        walk_for_stores(&user_dir.join(".var/app/org.mozilla.Thunderbird/.thunderbird"), "Linux", "Thunderbird (Flatpak)", custodian, 5, out);
        walk_for_stores(&user_dir.join("snap/thunderbird/common/.thunderbird"), "Linux", "Thunderbird (Snap)", custodian, 5, out);
        walk_for_stores(&user_dir.join(".local/share/evolution/mail"), "Linux", "GNOME Evolution", custodian, 5, out);
        walk_for_stores(&user_dir.join(".local/share/local-mail"), "Linux", "KDE KMail", custodian, 5, out);
        walk_for_stores(&user_dir.join("Mail"), "Linux", "Unix Mail / Mutt", custodian, 4, out);
        walk_for_stores(&user_dir.join("Maildir"), "Linux", "Maildir", custodian, 4, out);
    }
}

/// Scan the live workstation, a mounted forensic disk image / triage directory, or a mobile extraction.
#[tauri::command]
pub async fn scan_target_for_mail_clients(
    target_mode: String,
    target_os: String,
    custom_path: Option<String>,
) -> Result<Vec<ForensicMailStore>, String> {
    let mut stores = Vec::new();
    let os_norm = target_os.trim().to_lowercase();

    if target_mode == "host" && custom_path.as_deref().unwrap_or("").trim().is_empty() {
        if let Some(home) = dirs::home_dir() {
            let user = home.file_name().and_then(|n| n.to_str()).unwrap_or("CurrentUser");
            scan_user_home(&home, user, &os_norm, &mut stores);
        }
        walk_for_stores(Path::new("/var/mail"), "Linux", "Unix Mail Spool", "system", 2, &mut stores);
    } else {
        let raw = custom_path.unwrap_or_default();
        if raw.trim().is_empty() {
            return Ok(stores);
        }
        let root = crate::os_utils::expand_user_path(&raw);
        if !root.exists() {
            return Err(format!("Target path does not exist: {}", root.display()));
        }

        // 1. Enumerate multi-user directories on mounted Windows / macOS / Linux / KAPE images
        for users_rel in ["Users", "C/Users", "Documents and Settings", "home"] {
            let users_dir = root.join(users_rel);
            if let Ok(entries) = fs::read_dir(&users_dir) {
                for e in entries.flatten() {
                    let u_path = e.path();
                    if !u_path.is_dir() {
                        continue;
                    }
                    let u_name = u_path.file_name().and_then(|n| n.to_str()).unwrap_or("User").to_string();
                    if matches!(u_name.to_lowercase().as_str(), "public" | "default" | "default user" | "all users" | "shared") {
                        continue;
                    }
                    scan_user_home(&u_path, &u_name, &os_norm, &mut stores);
                }
            }
        }

        // 2. Check if the examiner pointed directly at a single user's home folder
        let root_name = root.file_name().and_then(|n| n.to_str()).unwrap_or("Target");
        scan_user_home(&root, root_name, &os_norm, &mut stores);

        // 3. Linux spool & Mobile (Android `data/data` / UFED / iOS `HomeDomain` / `MobileSync`)
        walk_for_stores(&root.join("var/mail"), "Linux", "Unix Mail Spool", "root", 2, &mut stores);
        walk_for_stores(&root.join("data/data"), "Android", "Android App Sandbox", "device", 4, &mut stores);
        walk_for_stores(&root.join("data/user/0"), "Android", "Android App Sandbox", "device", 4, &mut stores);
        walk_for_stores(&root.join("private/var/mobile/Library/Mail"), "iOS", "iOS Apple Mail", "device", 5, &mut stores);
        walk_for_stores(&root.join("HomeDomain/Library/Mail"), "iOS", "iOS Extraction", "device", 5, &mut stores);

        // 4. Bounded deep scan from `root` itself (in case examiner picked a subfolder like `Outlook`, `Backup`, or `adb_dump`)
        let os_label = match os_norm.as_str() {
            "windows" => "Windows",
            "macos" => "macOS",
            "linux" => "Linux",
            "android" => "Android",
            "ios" => "iOS",
            _ => "",
        };
        walk_for_stores(&root, os_label, "", root_name, 5, &mut stores);
    }

    stores.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    Ok(stores)
}
