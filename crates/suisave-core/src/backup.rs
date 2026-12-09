use serde_json::Value;
use std::path::{Path, PathBuf};

/// Returns the dedicated `backups` subfolder inside a save directory.
pub fn backup_dir_for(save_dir: &Path) -> PathBuf {
    save_dir.join("backups")
}

/// Returns the `.bak` backup path for a given save file inside its parent's `backups` subfolder.
pub fn backup_path_for_save(save_path: &Path) -> PathBuf {
    let file_name = save_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
    let parent = save_path.parent().unwrap_or_else(|| Path::new("."));
    backup_dir_for(parent).join(format!("{}.bak", file_name))
}

/// Ensures `backups/` exists in `save_dir` and moves any legacy loose `*.bak` files
/// from `save_dir` root into `save_dir/backups/`.
pub fn migrate_loose_bak_files(save_dir: &Path) -> usize {
    if !save_dir.is_dir() {
        return 0;
    }
    let backups_dir = backup_dir_for(save_dir);
    let _ = std::fs::create_dir_all(&backups_dir);

    let Ok(entries) = std::fs::read_dir(save_dir) else {
        return 0;
    };
    let mut moved = 0usize;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_bak = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("bak"))
            .unwrap_or(false);
        if !is_bak {
            continue;
        }
        let Some(fname) = path.file_name() else {
            continue;
        };
        let dest = backups_dir.join(fname);
        let ok = std::fs::rename(&path, &dest).is_ok()
            || (std::fs::copy(&path, &dest).is_ok() && std::fs::remove_file(&path).is_ok());
        if ok {
            moved += 1;
        }
    }
    moved
}

/// Reads a SuikodenFix decrypted JSON save file (stripping UTF-8 BOM) and creates
/// an immutable `.bak` backup inside `<parent>/backups/` if one does not already exist.
pub fn read_save_json_with_backup(path: &Path) -> Result<(Value, Option<PathBuf>), String> {
    let raw_content = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read '{}': {}", path.display(), e))?;

    // Strip UTF-8 BOM (0xEF 0xBB 0xBF) produced by SuikodenFix / SuikodenSaveDecrypter
    let clean_content = raw_content.trim_start_matches('\u{FEFF}');

    let data: Value = serde_json::from_str(clean_content)
        .map_err(|e| format!("Invalid JSON save file: {}", e))?;

    if let Some(parent) = path.parent() {
        let _ = migrate_loose_bak_files(parent);
    }
    let bak_path = backup_path_for_save(path);
    if let Some(bak_parent) = bak_path.parent() {
        let _ = std::fs::create_dir_all(bak_parent);
    }
    let backup_path = if bak_path.is_file() {
        Some(bak_path)
    } else {
        match std::fs::copy(path, &bak_path) {
            Ok(_) => Some(bak_path),
            Err(_) => None,
        }
    };

    Ok((data, backup_path))
}

/// Writes a JSON save file using SuikodenFix-compatible formatting (UTF-8 BOM, `\uXXXX` escapes, CRLF),
/// preserving any existing immutable `.bak` inside `<parent>/backups/`.
pub fn write_save_json_with_backup(
    data: &Value,
    target: &Path,
) -> Result<Option<PathBuf>, String> {
    let serialized = serde_json::to_string_pretty(data)
        .map_err(|e| format!("Failed to serialize JSON: {}", e))?;

    let mut escaped = String::with_capacity(serialized.len());
    for ch in serialized.chars() {
        if (ch as u32) >= 0x80 {
            let mut buf = [0u16; 2];
            for unit in ch.encode_utf16(&mut buf) {
                escaped.push_str(&format!("\\u{:04X}", unit));
            }
        } else {
            escaped.push(ch);
        }
    }

    let crlf = escaped.replace("\r\n", "\n").replace('\n', "\r\n");

    let mut bytes = Vec::with_capacity(3 + crlf.len());
    bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    bytes.extend_from_slice(crlf.as_bytes());

    let mut created_backup = None;
    if target.is_file() {
        let bak_path = backup_path_for_save(target);
        if !bak_path.is_file() {
            if let Some(bak_parent) = bak_path.parent() {
                let _ = std::fs::create_dir_all(bak_parent);
            }
            if std::fs::copy(target, &bak_path).is_ok() {
                created_backup = Some(bak_path);
            }
        }
    }

    std::fs::write(target, bytes)
        .map_err(|e| format!("Failed to write '{}': {}", target.display(), e))?;

    Ok(created_backup)
}

/// Non-blocking native Open File dialog starting in the previous directory (if any).
pub async fn pick_open_file_async(
    filter_label: &'static str,
    last_dir: Option<PathBuf>,
) -> Option<PathBuf> {
    let mut dialog = rfd::AsyncFileDialog::new()
        .add_filter(filter_label, &["json"])
        .add_filter("All Files (*.*)", &["*"]);

    if let Some(dir) = last_dir {
        if dir.exists() {
            dialog = dialog.set_directory(dir);
        }
    }

    dialog.pick_file().await.map(|h| h.path().to_path_buf())
}

/// Non-blocking native Save As dialog opening directly in the exact source directory.
pub async fn pick_save_as_file_async(
    filter_label: &'static str,
    suggested_name: String,
    source_path: PathBuf,
) -> Option<PathBuf> {
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_file_name(suggested_name)
        .add_filter(filter_label, &["json"])
        .add_filter("All Files (*.*)", &["*"]);

    if let Some(parent) = source_path.parent() {
        if parent.exists() {
            dialog = dialog.set_directory(parent);
        }
    }

    dialog.save_file().await.map(|h| h.path().to_path_buf())
}
