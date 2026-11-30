use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Suppress flashing console windows when spawning helper processes on Windows.
pub fn configure_hidden_command(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
}

/// Expand leading `~` or `%USERPROFILE%` into the real OS home directory.
pub fn expand_user_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if trimmed == "~" {
        if let Some(home) = dirs::home_dir() {
            return home;
        }
    }
    if let Some(rest) = trimmed.strip_prefix("~/").or_else(|| trimmed.strip_prefix("~\\")) {
        if let Some(home) = dirs::home_dir() {
            let normalized = rest.replace(['/', '\\'], std::path::MAIN_SEPARATOR_STR);
            return home.join(normalized);
        }
    }
    if let Some(rest) = trimmed
        .strip_prefix("%USERPROFILE%/")
        .or_else(|| trimmed.strip_prefix("%USERPROFILE%\\"))
    {
        if let Some(home) = dirs::home_dir() {
            let normalized = rest.replace(['/', '\\'], std::path::MAIN_SEPARATOR_STR);
            return home.join(normalized);
        }
    }
    PathBuf::from(trimmed)
}

/// Sanitize an untrusted attachment or export filename against path traversal and Windows NTFS rules.
pub fn sanitize_filename(raw: &str) -> String {
    let base = raw
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("exported_file")
        .trim();

    let mut cleaned: String = base
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            other => other,
        })
        .collect();

    cleaned = cleaned.trim_matches(|c: char| c == '.' || c.is_whitespace()).to_string();
    if cleaned.is_empty() {
        cleaned = "exported_file".to_string();
    }

    let stem = cleaned
        .split('.')
        .next()
        .unwrap_or(&cleaned)
        .to_ascii_uppercase();
    let reserved = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
        "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    if reserved.contains(&stem.as_str()) {
        cleaned = format!("_{}", cleaned);
    }

    if cleaned.len() > 200 {
        if let Some((name_part, ext_part)) = cleaned.rsplit_once('.') {
            let keep: String = name_part.chars().take(180).collect();
            let ext_keep: String = ext_part.chars().take(16).collect();
            cleaned = format!("{}.{}", keep, ext_keep);
        } else {
            cleaned = cleaned.chars().take(200).collect();
        }
    }

    cleaned
}

/// Cross-platform Downloads directory fallback.
pub fn default_downloads_dir() -> PathBuf {
    dirs::download_dir()
        .or_else(dirs::document_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
}

/// Safely open an external http(s) URL without shell metacharacter injection.
pub fn open_url_safe(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("Only http:// and https:// URLs are permitted".to_string());
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("Malformed URL".to_string());
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("Failed to open URL: {}", e))?;
    }

    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("rundll32.exe");
        cmd.arg("url.dll,FileProtocolHandler").arg(trimmed);
        configure_hidden_command(&mut cmd);
        cmd.spawn()
            .map_err(|e| format!("Failed to open URL: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("Failed to open URL: {}", e))?;
    }

    Ok(())
}

/// Open a file or directory in the native OS viewer/explorer.
pub fn open_path_in_os(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to open path: {}", e))?;
    }

    #[cfg(target_os = "windows")]
    {
        let win_path = path
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .replace('/', "\\");
        let mut cmd = Command::new("explorer.exe");
        cmd.arg(win_path);
        configure_hidden_command(&mut cmd);
        cmd.spawn()
            .map_err(|e| format!("Failed to open path: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to open path: {}", e))?;
    }

    Ok(())
}

/// Reveal and highlight a file inside Finder (macOS), File Explorer (Windows), or File Manager (Linux).
pub fn reveal_path_in_file_manager(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to reveal file: {}", e))?;
    }

    #[cfg(target_os = "windows")]
    {
        let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let win_path = resolved
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .replace('/', "\\");
        let mut cmd = Command::new("explorer.exe");
        cmd.arg(format!("/select,{}", win_path));
        configure_hidden_command(&mut cmd);
        cmd.spawn()
            .map_err(|e| format!("Failed to reveal file in Explorer: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        let target = path.parent().unwrap_or(path);
        Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|e| format!("Failed to reveal file: {}", e))?;
    }

    Ok(())
}

/// Return real OS folder paths for UI presets and platform-aware labels.
#[tauri::command]
pub fn get_system_folders() -> serde_json::Value {
    let home = dirs::home_dir().map(|p| p.to_string_lossy().to_string());
    let documents = dirs::document_dir().map(|p| p.to_string_lossy().to_string());
    let desktop = dirs::desktop_dir().map(|p| p.to_string_lossy().to_string());
    let downloads = dirs::download_dir().map(|p| p.to_string_lossy().to_string());
    let platform = std::env::consts::OS;
    let sep = std::path::MAIN_SEPARATOR_STR;

    serde_json::json!({
        "home": home,
        "documents": documents,
        "desktop": desktop,
        "downloads": downloads,
        "platform": platform,
        "sep": sep
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename_blocks_traversal_and_ntfs_chars() {
        assert_eq!(sanitize_filename("../../etc/passwd"), "passwd");
        assert_eq!(sanitize_filename(r"..\..\Windows\System32\cmd.exe"), "cmd.exe");
        assert_eq!(sanitize_filename("invoice:2026*final?.pdf "), "invoice_2026_final_.pdf");
        assert_eq!(sanitize_filename("CON.txt"), "_CON.txt");
    }

    #[test]
    fn test_expand_user_path_tilde() {
        let p = expand_user_path("~/Documents/J12_Cases/CASE-1");
        assert!(!p.to_string_lossy().starts_with("~/"));
    }
}
