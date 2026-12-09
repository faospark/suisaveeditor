use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::gamedata::RecruitStatus;
use crate::i18n::AppLanguage;
use crate::save_file::{backup_dir_for, backup_path_for_save, migrate_loose_bak_files};
use suisave_core::theme::{AccentTheme, BaseTheme};

const GAME_FOLDER_NAME: &str = "Suikoden I and II HD Remaster";

#[derive(Debug, Clone)]
pub struct AppSettings {
    pub language: AppLanguage,
    pub custom_game_dir: Option<String>,
    pub base_theme: BaseTheme,
    pub accent_theme: AccentTheme,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: AppLanguage::En,
            custom_game_dir: None,
            base_theme: BaseTheme::DarkNavy,
            accent_theme: AccentTheme::Yellow,
        }
    }
}

impl AppSettings {
    pub fn config_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("SoulEater").join("settings.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        let Ok(raw) = fs::read_to_string(&path) else {
            return Self::default();
        };
        let Ok(val) = serde_json::from_str::<Value>(&raw) else {
            return Self::default();
        };
        let language = val
            .get("language")
            .and_then(|v| v.as_str())
            .map(AppLanguage::from_key)
            .unwrap_or(AppLanguage::En);
        let custom_game_dir = val
            .get("custom_game_dir")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let base_theme = val
            .get("base_theme")
            .and_then(|v| v.as_str())
            .map(BaseTheme::from_key)
            .unwrap_or(BaseTheme::DarkNavy);
        let accent_theme = val
            .get("accent_theme")
            .and_then(|v| v.as_str())
            .map(AccentTheme::from_key)
            .unwrap_or(AccentTheme::Yellow);
        Self {
            language,
            custom_game_dir,
            base_theme,
            accent_theme,
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create settings folder: {e}"))?;
        }
        let val = serde_json::json!({
            "language": self.language.key(),
            "custom_game_dir": self.custom_game_dir,
            "base_theme": self.base_theme.key(),
            "accent_theme": self.accent_theme.key(),
        });
        let json = serde_json::to_string_pretty(&val)
            .map_err(|e| format!("Failed to serialize settings: {e}"))?;
        fs::write(&path, json).map_err(|e| format!("Failed to write settings: {e}"))
    }
}

#[derive(Debug, Clone)]
pub struct GameEnvStatus {
    pub game_dir: Option<PathBuf>,
    pub is_custom_dir: bool,
    pub bepinex_installed: bool,
    pub bepinex_doorstop: bool,
    pub suikodenfix_path: Option<PathBuf>,
    pub decrypted_saves_dir: Option<PathBuf>,
    pub decrypted_saves_exists: bool,
    pub edit_save_enabled: Option<bool>,
}

impl GameEnvStatus {
    pub fn suikodenfix_installed(&self) -> bool {
        self.suikodenfix_path.is_some()
    }

    pub fn is_ready(&self) -> bool {
        self.bepinex_installed && self.suikodenfix_installed()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavesSortMode {
    MostRecent,
    SlotNumber,
}

#[derive(Debug, Clone)]
pub struct SaveSlotSummary {
    pub path: PathBuf,
    pub file_name: String,
    pub slot_num: Option<u32>,
    pub hero_name: String,
    pub castle_name: String,
    pub potch: i64,
    pub play_time: String,
    pub recruited_stars: usize,
    pub date_saved: String,
    pub modified_secs: u64,
    pub party_members: [i64; 6],
    pub has_backup: bool,
    pub backup_differs: bool,
}

#[derive(Debug, Clone)]
pub struct SnapshotInfo {
    pub path: PathBuf,
    pub file_name: String,
    pub date_label: String,
    pub file_count: usize,
    pub modified_secs: u64,
}

pub fn detect_game_env(custom_dir: Option<&Path>) -> GameEnvStatus {
    let (game_dir, is_custom_dir) = if let Some(dir) = custom_dir {
        if dir.is_dir() {
            (Some(dir.to_path_buf()), true)
        } else {
            (auto_detect_game_dir(), false)
        }
    } else {
        (auto_detect_game_dir(), false)
    };

    let Some(dir) = game_dir else {
        return GameEnvStatus {
            game_dir: None,
            is_custom_dir: false,
            bepinex_installed: false,
            bepinex_doorstop: false,
            suikodenfix_path: None,
            decrypted_saves_dir: None,
            decrypted_saves_exists: false,
            edit_save_enabled: None,
        };
    };

    let bepinex_installed = dir.join("BepInEx").join("core").is_dir();
    let bepinex_doorstop =
        dir.join("winhttp.dll").is_file() || dir.join("doorstop_config.ini").is_file();

    let plugins_dir = dir.join("BepInEx").join("plugins");
    let suikodenfix_path = if plugins_dir.is_dir() {
        find_plugin_dll(&plugins_dir, "suikodenfix", 0)
            .or_else(|| find_plugin_dll(&plugins_dir, "suikoden_fix", 0))
    } else {
        None
    };

    let decrypted_saves_dir = Some(dir.join("SuikodenFix").join("Decrypted").join("gsd1"));
    let decrypted_saves_exists = decrypted_saves_dir
        .as_ref()
        .map(|p| p.is_dir())
        .unwrap_or(false);

    let cfg_path = resolve_suikodenfix_cfg_path(&dir);
    let edit_save_enabled = read_cfg_bool(&cfg_path, "EditSave");

    GameEnvStatus {
        game_dir: Some(dir),
        is_custom_dir,
        bepinex_installed,
        bepinex_doorstop,
        suikodenfix_path,
        decrypted_saves_dir,
        decrypted_saves_exists,
        edit_save_enabled,
    }
}

fn find_plugin_dll(dir: &Path, needle_lower: &str, depth: usize) -> Option<PathBuf> {
    if depth > 3 {
        return None;
    }
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();
            if name.contains(needle_lower) && name.ends_with(".dll") {
                return Some(path);
            }
        } else if path.is_dir() {
            if let Some(found) = find_plugin_dll(&path, needle_lower, depth + 1) {
                return Some(found);
            }
        }
    }
    None
}

fn read_cfg_bool(cfg_path: &Path, key: &str) -> Option<bool> {
    let content = fs::read_to_string(cfg_path).ok()?;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.starts_with('[') || trimmed.is_empty() {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim().eq_ignore_ascii_case(key) {
                return match v.trim().to_lowercase().as_str() {
                    "true" => Some(true),
                    "false" => Some(false),
                    _ => None,
                };
            }
        }
    }
    None
}

fn resolve_suikodenfix_cfg_path(game_dir: &Path) -> PathBuf {
    let config_dir = game_dir.join("BepInEx").join("config");
    let primary = config_dir.join("d3xMachina.suikoden_fix.cfg");
    if primary.is_file() {
        return primary;
    }
    let legacy = config_dir.join("SuikodenFix.cfg");
    if legacy.is_file() {
        return legacy;
    }
    primary
}

pub fn set_edit_save_enabled(game_dir: &Path, enabled: bool) -> Result<(), String> {
    let cfg_path = resolve_suikodenfix_cfg_path(game_dir);
    let content = fs::read_to_string(&cfg_path)
        .map_err(|e| format!("Could not read {}: {e}", cfg_path.display()))?;

    let mut replaced = false;
    let mut out_lines: Vec<String> = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('#') && !trimmed.starts_with('[') {
            if let Some((k, _)) = trimmed.split_once('=') {
                if k.trim().eq_ignore_ascii_case("EditSave") {
                    out_lines.push(format!("EditSave = {}", if enabled { "true" } else { "false" }));
                    replaced = true;
                    continue;
                }
            }
        }
        out_lines.push(line.to_string());
    }

    if !replaced {
        return Err("Could not find 'EditSave =' entry in SuikodenFix.cfg".to_string());
    }

    let sep = if content.contains("\r\n") { "\r\n" } else { "\n" };
    let mut new_content = out_lines.join(sep);
    if content.ends_with('\n') {
        new_content.push_str(sep);
    }

    fs::write(&cfg_path, new_content)
        .map_err(|e| format!("Could not write {}: {e}", cfg_path.display()))
}

fn auto_detect_game_dir() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Some(steam_root) = read_steam_install_path() {
        candidates.push(
            steam_root
                .join("steamapps")
                .join("common")
                .join(GAME_FOLDER_NAME),
        );
        for lib in parse_library_folders(&steam_root.join("steamapps").join("libraryfolders.vdf")) {
            candidates.push(lib.join("steamapps").join("common").join(GAME_FOLDER_NAME));
        }
    }

    for drive in ['C', 'D', 'E', 'F', 'G', 'H'] {
        candidates.push(PathBuf::from(format!(
            "{drive}:\\SteamLibrary\\steamapps\\common\\{GAME_FOLDER_NAME}"
        )));
        candidates.push(PathBuf::from(format!(
            "{drive}:\\Program Files (x86)\\Steam\\steamapps\\common\\{GAME_FOLDER_NAME}"
        )));
        candidates.push(PathBuf::from(format!(
            "{drive}:\\Program Files\\Steam\\steamapps\\common\\{GAME_FOLDER_NAME}"
        )));
        candidates.push(PathBuf::from(format!(
            "{drive}:\\Games\\{GAME_FOLDER_NAME}"
        )));
    }

    candidates.into_iter().find(|p| p.is_dir())
}

fn read_steam_install_path() -> Option<PathBuf> {
    for candidate in [
        "C:\\Program Files (x86)\\Steam",
        "C:\\Program Files\\Steam",
        "D:\\Steam",
    ] {
        let p = PathBuf::from(candidate);
        if p.is_dir() {
            return Some(p);
        }
    }
    None
}

fn parse_library_folders(vdf_path: &Path) -> Vec<PathBuf> {
    let Ok(text) = fs::read_to_string(vdf_path) else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("\"path\"") {
            let val = rest.trim().trim_matches('"').replace("\\\\", "\\");
            let p = PathBuf::from(val);
            if p.is_dir() {
                paths.push(p);
            }
        }
    }
    paths
}

pub fn scan_decrypted_saves(dir: &Path, sort_mode: SavesSortMode) -> Vec<SaveSlotSummary> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    migrate_loose_bak_files(dir);

    let mut list = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let file_name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if !file_name.to_lowercase().ends_with(".json") {
            continue;
        }
        if let Some(summary) = summarize_save_file(&path, &file_name) {
            list.push(summary);
        }
    }

    match sort_mode {
        SavesSortMode::MostRecent => list.sort_by(|a, b| {
            b.modified_secs
                .cmp(&a.modified_secs)
                .then_with(|| a.slot_num.unwrap_or(u32::MAX).cmp(&b.slot_num.unwrap_or(u32::MAX)))
                .then_with(|| a.file_name.cmp(&b.file_name))
        }),
        SavesSortMode::SlotNumber => list.sort_by(|a, b| {
            a.slot_num
                .unwrap_or(u32::MAX)
                .cmp(&b.slot_num.unwrap_or(u32::MAX))
                .then_with(|| a.file_name.cmp(&b.file_name))
        }),
    }

    list
}

fn summarize_save_file(path: &Path, file_name: &str) -> Option<SaveSlotSummary> {
    let raw = fs::read_to_string(path).ok()?;
    let trimmed = raw.strip_prefix('\u{FEFF}').unwrap_or(&raw);
    let data: Value = serde_json::from_str(trimmed).ok()?;

    let slot_num = file_name
        .strip_prefix("Data")
        .or_else(|| file_name.strip_prefix("data"))
        .and_then(|s| s.strip_suffix(".json").or_else(|| s.strip_suffix(".JSON")))
        .and_then(|num| num.parse::<u32>().ok());

    let hero_name = data
        .get("playerName")
        .and_then(|v| v.as_str())
        .unwrap_or("Tir")
        .to_string();
    let castle_name = data
        .get("playerCName")
        .and_then(|v| v.as_str())
        .unwrap_or("Toran")
        .to_string();
    let potch = data
        .get("party_data")
        .and_then(|v| v.get("mochi_kin"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0);

    let play_secs = data.get("playTime").and_then(|v| v.as_i64()).unwrap_or(0).max(0);
    let play_time = format!(
        "{:02}:{:02}:{:02}",
        play_secs / 3600,
        (play_secs % 3600) / 60,
        play_secs % 60
    );

    let recruited_stars = data
        .get("member_flag")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter(|(idx, v)| {
                    *idx != 108
                        && *idx != 109
                        && RecruitStatus::from_flag(v.as_i64().unwrap_or(0)).is_recruited()
                })
                .count()
        })
        .unwrap_or(0);

    let date_saved = data
        .get("date_time_now")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let mut party_members = [-1; 6];
    if let Some(pd) = data.get("party_data") {
        let active_count = pd
            .get("player_kazu")
            .and_then(|v| v.as_i64())
            .unwrap_or(6)
            .clamp(0, 6) as usize;
        if let Some(arr) = pd.get("chara_code").and_then(|v| v.as_array()) {
            for i in 0..active_count {
                if let Some(v) = arr.get(i).and_then(|x| x.as_i64()) {
                    party_members[i] = v;
                }
            }
        }
    }

    let modified_secs = fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let bak_path = backup_path_for_save(path);
    let has_backup = bak_path.is_file();
    let backup_differs = if has_backup {
        match (fs::read(path), fs::read(&bak_path)) {
            (Ok(cur), Ok(bak)) => cur != bak,
            _ => false,
        }
    } else {
        false
    };

    Some(SaveSlotSummary {
        path: path.to_path_buf(),
        file_name: file_name.to_string(),
        slot_num,
        hero_name,
        castle_name,
        potch,
        play_time,
        recruited_stars,
        date_saved,
        modified_secs,
        party_members,
        has_backup,
        backup_differs,
    })
}

pub fn create_saves_snapshot(saves_dir: &Path) -> Result<(PathBuf, usize), String> {
    if !saves_dir.is_dir() {
        return Err("Decrypted saves folder does not exist.".to_string());
    }

    let backups_dir = backup_dir_for(saves_dir);
    fs::create_dir_all(&backups_dir)
        .map_err(|e| format!("Failed to create backups folder: {e}"))?;

    let mut json_files: Vec<PathBuf> = fs::read_dir(saves_dir)
        .map_err(|e| format!("Failed to read saves directory: {e}"))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("json"))
                    .unwrap_or(false)
        })
        .collect();
    json_files.sort();

    if json_files.is_empty() {
        return Err("No .json save files found to snapshot.".to_string());
    }

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (y, mo, d, h, mi, s) = unix_to_utc_ymdhms(now_secs);
    let zip_name = format!("gsd1_snapshot_{y:04}-{mo:02}-{d:02}_{h:02}{mi:02}{s:02}.zip");
    let zip_path = backups_dir.join(&zip_name);

    let file = fs::File::create(&zip_path)
        .map_err(|e| format!("Failed to create snapshot ZIP: {e}"))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for path in &json_files {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let bytes = fs::read(path)
            .map_err(|e| format!("Failed to read {name} for snapshot: {e}"))?;
        zip.start_file(&name, options)
            .map_err(|e| format!("Failed to add {name} to ZIP: {e}"))?;
        zip.write_all(&bytes)
            .map_err(|e| format!("Failed to write {name} into ZIP: {e}"))?;
    }

    zip.finish()
        .map_err(|e| format!("Failed to finalize snapshot ZIP: {e}"))?;

    Ok((zip_path, json_files.len()))
}

pub fn scan_snapshots(saves_dir: &Path) -> Vec<SnapshotInfo> {
    let backups_dir = backup_dir_for(saves_dir);
    let Ok(entries) = fs::read_dir(&backups_dir) else {
        return Vec::new();
    };

    let mut list = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let file_name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if !file_name.to_lowercase().ends_with(".zip") {
            continue;
        }

        let file_count = fs::File::open(&path)
            .ok()
            .and_then(|f| zip::ZipArchive::new(f).ok())
            .map(|a| a.len())
            .unwrap_or(0);

        let modified_secs = fs::metadata(&path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let (y, mo, d, h, mi, _) = unix_to_utc_ymdhms(modified_secs);
        let date_label = format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02} UTC");

        list.push(SnapshotInfo {
            path,
            file_name,
            date_label,
            file_count,
            modified_secs,
        });
    }

    list.sort_by(|a, b| b.modified_secs.cmp(&a.modified_secs));
    list
}

pub fn list_snapshot_entries(zip_path: &Path) -> Result<Vec<String>, String> {
    let file = fs::File::open(zip_path)
        .map_err(|e| format!("Failed to open snapshot {}: {e}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("Invalid ZIP archive: {e}"))?;
    let mut names = Vec::with_capacity(archive.len());
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            if !entry.is_dir() {
                names.push(entry.name().to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

pub fn restore_snapshot_entries(
    zip_path: &Path,
    saves_dir: &Path,
    selected: Option<&HashSet<String>>,
) -> Result<usize, String> {
    let file = fs::File::open(zip_path)
        .map_err(|e| format!("Failed to open snapshot {}: {e}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("Invalid ZIP archive: {e}"))?;

    let mut restored = 0usize;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed to read ZIP entry: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let Some(name) = Path::new(entry.name()).file_name().map(|n| n.to_string_lossy().to_string()) else {
            continue;
        };
        if let Some(filter) = selected {
            if !filter.contains(&name) && !filter.contains(entry.name()) {
                continue;
            }
        }
        let mut buf = Vec::new();
        entry
            .read_to_end(&mut buf)
            .map_err(|e| format!("Failed to decompress {name}: {e}"))?;
        let dest = saves_dir.join(&name);
        fs::write(&dest, &buf)
            .map_err(|e| format!("Failed to write restored file {name}: {e}"))?;
        restored += 1;
    }

    Ok(restored)
}

#[derive(Debug, Clone)]
pub struct DiffEntry {
    pub path: String,
    pub before: String,
    pub after: String,
}

pub fn compute_backup_diff(save_path: &Path) -> Result<Vec<DiffEntry>, String> {
    let bak_path = backup_path_for_save(save_path);
    if !bak_path.is_file() {
        return Err("No .bak baseline file exists for this save yet.".to_string());
    }

    let cur_raw = fs::read_to_string(save_path)
        .map_err(|e| format!("Failed to read current save: {e}"))?;
    let bak_raw = fs::read_to_string(&bak_path)
        .map_err(|e| format!("Failed to read .bak file: {e}"))?;

    let cur_val: Value = serde_json::from_str(cur_raw.strip_prefix('\u{FEFF}').unwrap_or(&cur_raw))
        .map_err(|e| format!("Invalid current JSON: {e}"))?;
    let bak_val: Value = serde_json::from_str(bak_raw.strip_prefix('\u{FEFF}').unwrap_or(&bak_raw))
        .map_err(|e| format!("Invalid .bak JSON: {e}"))?;

    let mut diffs = Vec::new();
    diff_json_values("", &bak_val, &cur_val, &mut diffs);
    Ok(diffs)
}

fn diff_json_values(prefix: &str, before: &Value, after: &Value, out: &mut Vec<DiffEntry>) {
    if before == after || out.len() >= 500 {
        return;
    }
    match (before, after) {
        (Value::Object(bmap), Value::Object(amap)) => {
            for (k, bv) in bmap {
                let p = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}")
                };
                if let Some(av) = amap.get(k) {
                    diff_json_values(&p, bv, av, out);
                } else {
                    out.push(DiffEntry {
                        path: p,
                        before: compact_val(bv),
                        after: "<removed>".to_string(),
                    });
                }
            }
            for (k, av) in amap {
                if !bmap.contains_key(k) {
                    let p = if prefix.is_empty() {
                        k.clone()
                    } else {
                        format!("{prefix}.{k}")
                    };
                    out.push(DiffEntry {
                        path: p,
                        before: "<missing>".to_string(),
                        after: compact_val(av),
                    });
                }
            }
        }
        (Value::Array(barr), Value::Array(aarr)) => {
            let max_len = barr.len().max(aarr.len());
            for i in 0..max_len {
                let p = format!("{prefix}[{i}]");
                match (barr.get(i), aarr.get(i)) {
                    (Some(bv), Some(av)) => diff_json_values(&p, bv, av, out),
                    (Some(bv), None) => out.push(DiffEntry {
                        path: p,
                        before: compact_val(bv),
                        after: "<removed>".to_string(),
                    }),
                    (None, Some(av)) => out.push(DiffEntry {
                        path: p,
                        before: "<missing>".to_string(),
                        after: compact_val(av),
                    }),
                    (None, None) => {}
                }
            }
        }
        _ => {
            out.push(DiffEntry {
                path: prefix.to_string(),
                before: compact_val(before),
                after: compact_val(after),
            });
        }
    }
}

fn compact_val(v: &Value) -> String {
    match v {
        Value::String(s) => format!("\"{s}\""),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        _ => serde_json::to_string(v).unwrap_or_else(|_| "...".to_string()),
    }
}

pub fn restore_from_backup(save_path: &Path) -> Result<(), String> {
    let bak_path = backup_path_for_save(save_path);
    if !bak_path.is_file() {
        return Err("No .bak backup exists for this save.".to_string());
    }
    fs::copy(&bak_path, save_path)
        .map_err(|e| format!("Failed to restore from .bak: {e}"))?;
    Ok(())
}

fn unix_to_utc_ymdhms(secs: u64) -> (u64, u64, u64, u64, u64, u64) {
    let s = secs % 60;
    let total_mins = secs / 60;
    let mi = total_mins % 60;
    let total_hours = total_mins / 60;
    let h = total_hours % 24;
    let mut days = total_hours / 24;

    let mut y = 1970u64;
    loop {
        let leap = (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0);
        let yd = if leap { 366 } else { 365 };
        if days < yd {
            break;
        }
        days -= yd;
        y += 1;
    }

    let leap = (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0);
    let month_days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut mo = 1u64;
    for md in month_days {
        if days < md {
            break;
        }
        days -= md;
        mo += 1;
    }
    let d = days + 1;
    (y, mo, d, h, mi, s)
}
