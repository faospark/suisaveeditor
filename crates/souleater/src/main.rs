#![cfg_attr(windows, windows_subsystem = "windows")]

mod data;
mod env_detect;
mod gamedata;
mod save_file;
mod views;

use std::collections::HashSet;
use std::path::PathBuf;

use iced::keyboard;
use iced::widget::{
    button, column, container, horizontal_rule, row, stack, text, Space,
};
use iced::window;
use iced::{Alignment, Element, Length, Size, Subscription, Task, Theme};

use data::ItemCategory;
use env_detect::{
    create_saves_snapshot, detect_game_env, list_snapshot_entries, restore_from_backup,
    restore_snapshot_entries, scan_decrypted_saves, scan_snapshots, set_edit_save_enabled,
    AppSettings, GameEnvStatus, SaveSlotSummary, SavesSortMode, SnapshotInfo,
};
use gamedata::PortraitCache;
use save_file::SaveDocument;
use suisave_core::backup::{pick_open_file_async, pick_save_as_file_async};
use suisave_core::theme::{self, AccentTheme, BaseTheme};
use views::notification_modal::NotificationModalState;
use views::restore_modal::RestoreModalState;
use views::stars::StarsFilter;
use views::Tab;

const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");
const NOTO_SANS_TTF: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Variable.ttf");
const NOTO_SANS_CJK_OTF: &[u8] = include_bytes!("../../../assets/fonts/NotoSansCJKjp-Regular.otf");
const MATERIAL_SYMBOLS_TTF: &[u8] =
    include_bytes!("../../../assets/fonts/MaterialSymbolsRounded.ttf");

pub fn main() -> iced::Result {
    let icon = window::icon::from_file_data(APP_ICON_PNG, None).ok();
    iced::application("SoulEater — Suikoden I Save Editor", App::update, App::view)
        .font(NOTO_SANS_CJK_OTF)
        .font(NOTO_SANS_TTF)
        .font(MATERIAL_SYMBOLS_TTF)
        .default_font(iced::Font::with_name("Noto Sans CJK JP"))
        .theme(App::theme)
        .subscription(App::subscription)
        .window(window::Settings {
            size: Size::new(1280.0, 820.0),
            min_size: Some(Size::new(1120.0, 660.0)),
            position: window::Position::Centered,
            icon,
            ..Default::default()
        })
        .run()
}

struct App {
    active_tab: Tab,
    doc: Option<SaveDocument>,
    portraits: PortraitCache,
    settings: AppSettings,
    env: GameEnvStatus,
    saves: Vec<SaveSlotSummary>,
    snapshots: Vec<SnapshotInfo>,
    sort_mode: SavesSortMode,
    last_dir: Option<PathBuf>,
    status_message: Option<(String, bool)>,

    // Snapshot inspector state
    selected_snapshot: Option<SnapshotInfo>,
    snapshot_entries: Vec<String>,
    selected_restore_entries: HashSet<String>,

    // 108 Stars UI state
    stars_search: String,
    stars_filter: StarsFilter,

    // Combatants UI state
    selected_combatant: usize,
    combatant_search: String,

    // Warehouse UI state
    warehouse_search: String,
    warehouse_category: Option<ItemCategory>,

    // Flags UI state
    flags_search: String,

    // Settings UI state
    game_dir_input: String,

    // Modals
    restore_modal: Option<RestoreModalState>,
    notification_modal: Option<NotificationModalState>,
}

impl Default for App {
    fn default() -> Self {
        let settings = AppSettings::load();
        theme::set_base_theme(settings.base_theme);
        theme::set_accent(settings.accent_theme);

        let custom_path = settings.custom_game_dir.as_deref().map(PathBuf::from);
        let env = detect_game_env(custom_path.as_deref());
        let game_dir_input = settings
            .custom_game_dir
            .clone()
            .or_else(|| env.game_dir.as_ref().map(|p| p.display().to_string()))
            .unwrap_or_default();

        let sort_mode = SavesSortMode::MostRecent;
        let (saves, snapshots, last_dir) = if let Some(dir) = env.decrypted_saves_dir.as_ref() {
            if dir.is_dir() {
                (
                    scan_decrypted_saves(dir, sort_mode),
                    scan_snapshots(dir),
                    Some(dir.clone()),
                )
            } else {
                (Vec::new(), Vec::new(), None)
            }
        } else {
            (Vec::new(), Vec::new(), None)
        };

        Self {
            active_tab: Tab::Saves,
            doc: None,
            portraits: PortraitCache::load(),
            settings,
            env,
            saves,
            snapshots,
            sort_mode,
            last_dir,
            status_message: None,
            selected_snapshot: None,
            snapshot_entries: Vec::new(),
            selected_restore_entries: HashSet::new(),
            stars_search: String::new(),
            stars_filter: StarsFilter::All,
            selected_combatant: 0,
            combatant_search: String::new(),
            warehouse_search: String::new(),
            warehouse_category: None,
            flags_search: String::new(),
            game_dir_input,
            restore_modal: None,
            notification_modal: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Noop,
    SelectTab(Tab),

    // File & Saves
    OpenFile,
    FilePicked(Option<PathBuf>),
    LoadSavePath(PathBuf),
    Save,
    SaveAs,
    SaveAsPicked(Option<PathBuf>),
    RefreshSaves,
    SavesSortChanged(SavesSortMode),
    CreateSnapshot,
    SelectSnapshot(PathBuf),
    ToggleSnapshotEntry(String, bool),
    RestoreSnapshotAll(PathBuf),
    RestoreSnapshotSelected(PathBuf),

    // Restore / Diff Modal & Notification Modal
    OpenRestoreModal(PathBuf),
    CloseRestoreModal,
    RestoreModalSearchChanged(String),
    ConfirmRestoreBackup(PathBuf),
    CloseNotificationModal,

    // General Tab
    SetHeroName(String),
    SetCastleName(String),
    SetPotch(String),
    SetPlayTimePart(usize, String),
    SetPartyMember(usize, i64),
    SetPartyI64(&'static str, String),

    // 108 Stars Tab
    StarsSearchChanged(String),
    StarsFilterChanged(StarsFilter),
    SetMemberFlag(usize, i64),
    RecruitAllMissingStars,

    // Combatants Tab
    SelectCombatant(usize),
    CombatantSearchChanged(String),
    HealCombatant(usize),
    MaxCombatantStats(usize),
    SetCombatantI64(usize, &'static str, String),
    SetCombatantStat(usize, usize, String),
    SetCombatantMp(usize, usize, String),
    SetCombatantWeaponLevel(usize, String),
    SetCombatantWeaponElement(usize, i64),
    SetCombatantRune(usize, i64),
    SetCombatantItem(usize, usize, i64, i64, i64),

    // Inventory & Warehouse Tab
    SetPartyKeyItem(usize, i64),
    WarehouseSearchChanged(String),
    WarehouseCategoryChanged(Option<ItemCategory>),
    SetWarehouseEntry(usize, i64, i64),

    // Castle HQ Tab
    SetCastleLevel(i64),
    SetWindowSet(i64),
    SetSoundSet(i64),
    ToggleOldBook(usize, bool),
    UnlockAllOldBooks,
    ToggleHekigaBit(usize, usize, bool),
    CompleteMural,
    SetFuroSlot(usize, i64),

    // Flags Tab
    FlagsSearchChanged(String),
    ToggleTmpEventFlagBit(usize, usize),
    SetTmpEventFlag(usize, String),

    // Settings Tab
    SettingsGameDirInputChanged(String),
    BrowseGameDir,
    GameDirPicked(Option<PathBuf>),
    ApplyCustomGameDir,
    ResetCustomGameDir,
    ToggleEditSave(bool),
    SetBaseTheme(BaseTheme),
    SetAccentTheme(AccentTheme),
}

impl App {
    fn theme(&self) -> Theme {
        theme::app_theme()
    }

    fn subscription(&self) -> Subscription<Message> {
        keyboard::on_key_press(|key, modifiers| match key.as_ref() {
            keyboard::Key::Character("o") if modifiers.control() => Some(Message::OpenFile),
            keyboard::Key::Character("s") if modifiers.control() && modifiers.shift() => {
                Some(Message::SaveAs)
            }
            keyboard::Key::Character("s") if modifiers.control() => Some(Message::Save),
            keyboard::Key::Named(keyboard::key::Named::Escape) => {
                Some(Message::CloseRestoreModal)
            }
            _ => None,
        })
    }

    fn refresh_env_and_saves(&mut self) {
        let custom_path = self.settings.custom_game_dir.as_deref().map(PathBuf::from);
        self.env = detect_game_env(custom_path.as_deref());
        if let Some(dir) = self.env.decrypted_saves_dir.as_ref() {
            if dir.is_dir() {
                self.saves = scan_decrypted_saves(dir, self.sort_mode);
                self.snapshots = scan_snapshots(dir);
                if self.last_dir.is_none() {
                    self.last_dir = Some(dir.clone());
                }
                return;
            }
        }
        self.saves.clear();
        self.snapshots.clear();
    }

    fn load_save(&mut self, path: PathBuf) {
        match SaveDocument::open_and_backup(path.clone()) {
            Ok(doc) => {
                if let Some(parent) = path.parent() {
                    self.last_dir = Some(parent.to_path_buf());
                }
                let file_name = doc.file_name.clone();
                self.doc = Some(doc);
                self.selected_combatant = 0;
                if self.active_tab == Tab::Saves {
                    self.active_tab = Tab::General;
                }
                self.refresh_env_and_saves();
                self.status_message = Some((format!("Loaded {file_name} (.bak verified)"), false));
            }
            Err(err) => {
                self.status_message = Some((err.clone(), true));
                self.notification_modal = Some(NotificationModalState {
                    title: "Failed to Open Save".to_string(),
                    message: err,
                    is_error: true,
                });
            }
        }
    }

    fn notify(&mut self, title: &str, message: String, is_error: bool) {
        self.status_message = Some((message.clone(), is_error));
        self.notification_modal = Some(NotificationModalState {
            title: title.to_string(),
            message,
            is_error,
        });
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Noop => {}
            Message::SelectTab(tab) => {
                if !tab.requires_save() || self.doc.is_some() {
                    self.active_tab = tab;
                }
            }
            Message::OpenFile => {
                let start_dir = self.last_dir.clone();
                return Task::perform(
                    pick_open_file_async("Suikoden I Save JSON", start_dir),
                    Message::FilePicked,
                );
            }
            Message::FilePicked(Some(path)) => {
                self.load_save(path);
            }
            Message::FilePicked(None) => {}
            Message::LoadSavePath(path) => {
                self.load_save(path);
            }
            Message::Save => {
                if let Some(doc) = self.doc.as_mut() {
                    let target = doc.path.clone();
                    match doc.save_to(&target) {
                        Ok(()) => {
                            let name = doc.file_name.clone();
                            self.refresh_env_and_saves();
                            self.status_message = Some((format!("Saved {name}"), false));
                        }
                        Err(err) => {
                            self.notify("Save Failed", err, true);
                        }
                    }
                }
            }
            Message::SaveAs => {
                if let Some(doc) = self.doc.as_ref() {
                    let source = doc.path.clone();
                    let name = doc.file_name.clone();
                    return Task::perform(
                        pick_save_as_file_async("Suikoden I Save JSON", name, source),
                        Message::SaveAsPicked,
                    );
                }
            }
            Message::SaveAsPicked(Some(target)) => {
                if let Some(doc) = self.doc.as_mut() {
                    match doc.save_to(&target) {
                        Ok(()) => {
                            let name = doc.file_name.clone();
                            self.refresh_env_and_saves();
                            self.status_message = Some((format!("Saved as {name}"), false));
                        }
                        Err(err) => {
                            self.notify("Save As Failed", err, true);
                        }
                    }
                }
            }
            Message::SaveAsPicked(None) => {}
            Message::RefreshSaves => {
                self.refresh_env_and_saves();
                self.status_message = Some(("Refreshed gsd1 save list".to_string(), false));
            }
            Message::SavesSortChanged(mode) => {
                self.sort_mode = mode;
                self.refresh_env_and_saves();
            }
            Message::CreateSnapshot => {
                if let Some(dir) = self.env.decrypted_saves_dir.as_ref() {
                    match create_saves_snapshot(dir) {
                        Ok((zip_path, count)) => {
                            self.refresh_env_and_saves();
                            self.notify(
                                "Snapshot Created",
                                format!(
                                    "Backed up {count} save file(s) to {}",
                                    zip_path.file_name().unwrap_or_default().to_string_lossy()
                                ),
                                false,
                            );
                        }
                        Err(err) => self.notify("Snapshot Failed", err, true),
                    }
                } else {
                    self.notify(
                        "No Saves Folder",
                        "Decrypted gsd1 folder is not configured.".to_string(),
                        true,
                    );
                }
            }
            Message::SelectSnapshot(path) => {
                if let Some(snap) = self.snapshots.iter().find(|s| s.path == path).cloned() {
                    match list_snapshot_entries(&path) {
                        Ok(entries) => {
                            self.selected_restore_entries = entries.iter().cloned().collect();
                            self.snapshot_entries = entries;
                            self.selected_snapshot = Some(snap);
                        }
                        Err(err) => self.notify("Snapshot Error", err, true),
                    }
                }
            }
            Message::ToggleSnapshotEntry(name, checked) => {
                if checked {
                    self.selected_restore_entries.insert(name);
                } else {
                    self.selected_restore_entries.remove(&name);
                }
            }
            Message::RestoreSnapshotAll(zip_path) => {
                if let Some(dir) = self.env.decrypted_saves_dir.clone() {
                    match restore_snapshot_entries(&zip_path, &dir, None) {
                        Ok(count) => {
                            self.refresh_env_and_saves();
                            self.notify(
                                "Snapshot Restored",
                                format!("Restored {count} file(s) from snapshot."),
                                false,
                            );
                        }
                        Err(err) => self.notify("Restore Failed", err, true),
                    }
                }
            }
            Message::RestoreSnapshotSelected(zip_path) => {
                if let Some(dir) = self.env.decrypted_saves_dir.clone() {
                    match restore_snapshot_entries(
                        &zip_path,
                        &dir,
                        Some(&self.selected_restore_entries),
                    ) {
                        Ok(count) => {
                            self.refresh_env_and_saves();
                            self.notify(
                                "Selected Files Restored",
                                format!("Restored {count} selected file(s)."),
                                false,
                            );
                        }
                        Err(err) => self.notify("Restore Failed", err, true),
                    }
                }
            }
            Message::OpenRestoreModal(path) => match RestoreModalState::load(path) {
                Ok(modal) => self.restore_modal = Some(modal),
                Err(err) => self.notify("Backup Diff Unavailable", err, true),
            },
            Message::CloseRestoreModal => {
                self.restore_modal = None;
            }
            Message::RestoreModalSearchChanged(s) => {
                if let Some(m) = self.restore_modal.as_mut() {
                    m.search = s;
                }
            }
            Message::ConfirmRestoreBackup(path) => {
                match restore_from_backup(&path) {
                    Ok(()) => {
                        self.restore_modal = None;
                        let reload_active =
                            self.doc.as_ref().is_some_and(|d| d.path == path);
                        if reload_active {
                            self.load_save(path);
                        } else {
                            self.refresh_env_and_saves();
                        }
                        self.notify(
                            "Backup Restored",
                            "Save file was restored from its .bak baseline.".to_string(),
                            false,
                        );
                    }
                    Err(err) => self.notify("Restore Failed", err, true),
                }
            }
            Message::CloseNotificationModal => {
                self.notification_modal = None;
            }

            // ---- General ----
            Message::SetHeroName(val) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_hero_name(val);
                }
            }
            Message::SetCastleName(val) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_castle_name(val);
                }
            }
            Message::SetPotch(val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let parsed = val.trim().parse::<i64>().unwrap_or(0);
                    doc.set_potch(parsed);
                }
            }
            Message::SetPlayTimePart(part, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let (mut h, mut m, mut s) = doc.play_time_hms();
                    let parsed = val.trim().parse::<i64>().unwrap_or(0).max(0);
                    match part {
                        0 => h = parsed.min(999),
                        1 => m = parsed.min(59),
                        _ => s = parsed.min(59),
                    }
                    doc.set_play_time_secs(h * 3600 + m * 60 + s);
                }
            }
            Message::SetPartyMember(slot, cid) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_party_member(slot, cid);
                }
            }
            Message::SetPartyI64(key, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let parsed = val.trim().parse::<i64>().unwrap_or(0);
                    doc.set_i64(Some("party_data"), key, parsed);
                }
            }

            // ---- 108 Stars ----
            Message::StarsSearchChanged(s) => self.stars_search = s,
            Message::StarsFilterChanged(f) => self.stars_filter = f,
            Message::SetMemberFlag(cid, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_member_flag(cid, val);
                }
            }
            Message::RecruitAllMissingStars => {
                if let Some(doc) = self.doc.as_mut() {
                    let len = doc.member_flag_len().min(110);
                    for cid in 0..len {
                        if doc.member_flag(cid) == 0 {
                            doc.set_member_flag(cid, 9);
                        }
                    }
                    self.status_message =
                        Some(("Recruited all missing Stars (0 -> 9)".to_string(), false));
                }
            }

            // ---- Combatants ----
            Message::SelectCombatant(idx) => self.selected_combatant = idx,
            Message::CombatantSearchChanged(s) => self.combatant_search = s,
            Message::HealCombatant(idx) => {
                if let Some(doc) = self.doc.as_mut() {
                    let max_hp = doc.player_base_i64(idx, "max_hp");
                    doc.set_player_base_i64(idx, "hp", max_hp);
                    for mp_idx in 1..=4 {
                        doc.set_player_base_mp(idx, mp_idx, 9);
                    }
                }
            }
            Message::MaxCombatantStats(idx) => {
                if let Some(doc) = self.doc.as_mut() {
                    for s_idx in 0..6 {
                        doc.set_player_base_stat(idx, s_idx, 999);
                    }
                }
            }
            Message::SetCombatantI64(idx, key, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let parsed = val.trim().parse::<i64>().unwrap_or(0);
                    doc.set_player_base_i64(idx, key, parsed);
                }
            }
            Message::SetCombatantStat(idx, stat_idx, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let parsed = val.trim().parse::<i64>().unwrap_or(0);
                    doc.set_player_base_stat(idx, stat_idx, parsed);
                }
            }
            Message::SetCombatantMp(idx, mp_idx, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let parsed = val.trim().parse::<i64>().unwrap_or(0);
                    doc.set_player_base_mp(idx, mp_idx, parsed);
                }
            }
            Message::SetCombatantWeaponLevel(idx, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let parsed = val.trim().parse::<i64>().unwrap_or(1);
                    doc.set_player_base_weapon_level(idx, parsed);
                }
            }
            Message::SetCombatantWeaponElement(idx, elem_id) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_player_base_weapon_element(idx, elem_id);
                }
            }
            Message::SetCombatantRune(idx, rune_id) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_player_base_rune(idx, rune_id);
                }
            }
            Message::SetCombatantItem(idx, slot, item_id, soubi, data_val) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_player_base_item(idx, slot, item_id, soubi, data_val);
                }
            }

            // ---- Inventory & Warehouse ----
            Message::SetPartyKeyItem(slot, item_id) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_party_item(slot, item_id);
                }
            }
            Message::WarehouseSearchChanged(s) => self.warehouse_search = s,
            Message::WarehouseCategoryChanged(c) => self.warehouse_category = c,
            Message::SetWarehouseEntry(item_id, normal, unappraised) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_warehouse_entry(item_id, normal, unappraised);
                }
            }

            // ---- Castle HQ ----
            Message::SetCastleLevel(lvl) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_castle_level(lvl);
                }
            }
            Message::SetWindowSet(id) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_window_set(id);
                }
            }
            Message::SetSoundSet(id) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_sound_set(id);
                }
            }
            Message::ToggleOldBook(bit, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let cur = doc.tosyokan();
                    let next = if val { cur | (1 << bit) } else { cur & !(1 << bit) };
                    doc.set_tosyokan(next);
                }
            }
            Message::UnlockAllOldBooks => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_tosyokan(255);
                }
            }
            Message::ToggleHekigaBit(idx, bit, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let cur = doc.hekiga(idx);
                    let next = if val { cur | (1 << bit) } else { cur & !(1 << bit) };
                    doc.set_hekiga(idx, next);
                }
            }
            Message::CompleteMural => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_hekiga(0, 255);
                    doc.set_hekiga(1, 255);
                }
            }
            Message::SetFuroSlot(slot, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_furo(slot, val);
                }
            }

            // ---- Flags ----
            Message::FlagsSearchChanged(s) => self.flags_search = s,
            Message::ToggleTmpEventFlagBit(idx, bit) => {
                if let Some(doc) = self.doc.as_mut() {
                    let cur = doc.tmp_event_flag(idx);
                    doc.set_tmp_event_flag(idx, cur ^ (1 << bit));
                }
            }
            Message::SetTmpEventFlag(idx, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let parsed = val.trim().parse::<i64>().unwrap_or(0);
                    doc.set_tmp_event_flag(idx, parsed);
                }
            }

            // ---- Settings ----
            Message::SettingsGameDirInputChanged(s) => self.game_dir_input = s,
            Message::BrowseGameDir => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .set_title("Select Suikoden I & II HD Remaster Folder")
                            .pick_folder()
                            .await
                            .map(|h| h.path().to_path_buf())
                    },
                    Message::GameDirPicked,
                );
            }
            Message::GameDirPicked(Some(dir)) => {
                self.game_dir_input = dir.display().to_string();
                self.settings.custom_game_dir = Some(self.game_dir_input.clone());
                let _ = self.settings.save();
                self.refresh_env_and_saves();
            }
            Message::GameDirPicked(None) => {}
            Message::ApplyCustomGameDir => {
                let trimmed = self.game_dir_input.trim().to_string();
                self.settings.custom_game_dir = if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed)
                };
                let _ = self.settings.save();
                self.refresh_env_and_saves();
            }
            Message::ResetCustomGameDir => {
                self.settings.custom_game_dir = None;
                let _ = self.settings.save();
                self.refresh_env_and_saves();
                self.game_dir_input = self
                    .env
                    .game_dir
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
            }
            Message::ToggleEditSave(enabled) => {
                if let Some(dir) = self.env.game_dir.as_ref() {
                    match set_edit_save_enabled(dir, enabled) {
                        Ok(()) => {
                            self.refresh_env_and_saves();
                            self.status_message = Some((
                                format!("Set SuikodenFix EditSave = {enabled}"),
                                false,
                            ));
                        }
                        Err(err) => self.notify("SuikodenFix Config Error", err, true),
                    }
                }
            }
            Message::SetBaseTheme(base) => {
                self.settings.base_theme = base;
                theme::set_base_theme(base);
                let _ = self.settings.save();
            }
            Message::SetAccentTheme(acc) => {
                self.settings.accent_theme = acc;
                theme::set_accent(acc);
                let _ = self.settings.save();
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let has_save = self.doc.is_some();

        let mut nav_col = column![
            column![
                text("SOUL EATER")
                    .font(theme::FONT_BOLD)
                    .size(18)
                    .color(theme::accent()),
                text("Suikoden I Save Editor")
                    .size(11)
                    .color(theme::TEXT_MUTED),
            ]
            .spacing(2)
            .padding([6, 8]),
            horizontal_rule(1),
        ]
        .spacing(6);

        for tab in Tab::ALL {
            let disabled = tab.requires_save() && !has_save;
            let active = self.active_tab == tab;
            let btn = button(
                text(tab.label())
                    .size(13)
                    .color(if active {
                        theme::current_accent().button_text_color()
                    } else if disabled {
                        theme::TEXT_MUTED
                    } else {
                        theme::TEXT_PRIMARY
                    }),
            )
            .width(Length::Fill)
            .padding([9, 12])
            .style(theme::nav_button_style(active));

            nav_col = nav_col.push(if disabled {
                btn
            } else {
                btn.on_press(Message::SelectTab(tab))
            });
        }

        let sidebar = container(
            column![
                nav_col,
                Space::with_height(Length::Fill),
                horizontal_rule(1),
                text(
                    self.doc
                        .as_ref()
                        .map(|d| format!("File: {}", d.file_name))
                        .unwrap_or_else(|| "No save loaded".to_string())
                )
                .size(11)
                .color(theme::TEXT_MUTED),
            ]
            .spacing(10),
        )
        .width(Length::Fixed(210.0))
        .height(Length::Fill)
        .padding(12)
        .style(theme::sidebar_style);

        let top_bar = container(
            row![
                text(self.active_tab.label())
                    .font(theme::FONT_BOLD)
                    .size(14)
                    .color(theme::TEXT_PRIMARY),
                if self.doc.as_ref().is_some_and(|d| d.dirty) {
                    text(" • Unsaved changes")
                        .size(12)
                        .color(theme::ACCENT_GOLD)
                } else {
                    text("").size(12)
                },
                Space::with_width(Length::Fill),
                button(text("Open...").size(12).color(theme::TEXT_PRIMARY))
                    .padding([6, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::OpenFile),
                if has_save {
                    button(
                        text("Save")
                            .font(theme::FONT_BOLD)
                            .size(12)
                            .color(theme::current_accent().button_text_color()),
                    )
                    .padding([6, 14])
                    .style(theme::primary_button_style)
                    .on_press(Message::Save)
                } else {
                    button(text("Save").size(12).color(theme::TEXT_MUTED))
                        .padding([6, 14])
                        .style(theme::secondary_button_style)
                },
                if has_save {
                    button(text("Save As...").size(12).color(theme::TEXT_PRIMARY))
                        .padding([6, 12])
                        .style(theme::secondary_button_style)
                        .on_press(Message::SaveAs)
                } else {
                    button(text("Save As...").size(12).color(theme::TEXT_MUTED))
                        .padding([6, 12])
                        .style(theme::secondary_button_style)
                },
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([10, 16])
        .style(theme::footer_bar_style);

        let body: Element<'_, Message> = match self.active_tab {
            Tab::Saves => views::saves::view(
                &self.env,
                &self.saves,
                &self.snapshots,
                self.doc.as_ref().map(|d| &d.path),
                self.sort_mode,
                &self.portraits,
                self.selected_snapshot.as_ref(),
                &self.snapshot_entries,
                &self.selected_restore_entries,
            ),
            Tab::Settings => {
                views::settings::view(&self.settings, &self.env, &self.game_dir_input)
            }
            Tab::General => match self.doc.as_ref() {
                Some(doc) => views::general::view(doc, &self.portraits),
                None => empty_placeholder(),
            },
            Tab::Stars => match self.doc.as_ref() {
                Some(doc) => {
                    views::stars::view(doc, &self.portraits, &self.stars_search, self.stars_filter)
                }
                None => empty_placeholder(),
            },
            Tab::Combatants => match self.doc.as_ref() {
                Some(doc) => views::combatants::view(
                    doc,
                    &self.portraits,
                    self.selected_combatant,
                    &self.combatant_search,
                ),
                None => empty_placeholder(),
            },
            Tab::Inventory => match self.doc.as_ref() {
                Some(doc) => {
                    views::inventory::view(doc, &self.warehouse_search, self.warehouse_category)
                }
                None => empty_placeholder(),
            },
            Tab::Castle => match self.doc.as_ref() {
                Some(doc) => views::castle::view(doc),
                None => empty_placeholder(),
            },
            Tab::Flags => match self.doc.as_ref() {
                Some(doc) => views::flags::view(doc, &self.flags_search),
                None => empty_placeholder(),
            },
        };

        let status_bar = container(
            row![
                text(
                    self.status_message
                        .as_ref()
                        .map(|(m, _)| m.as_str())
                        .unwrap_or("Ready — .bak backups are created silently in backups/")
                )
                .size(12)
                .color(
                    self.status_message
                        .as_ref()
                        .filter(|(_, err)| *err)
                        .map(|_| theme::ACCENT_RED)
                        .unwrap_or(theme::TEXT_MUTED)
                ),
                Space::with_width(Length::Fill),
                text("Ctrl+O Open • Ctrl+S Save • Ctrl+Shift+S Save As")
                    .size(11)
                    .color(theme::TEXT_MUTED),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([7, 16])
        .style(theme::footer_bar_style);

        let main_area = column![
            top_bar,
            container(body)
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(16),
            status_bar,
        ]
        .width(Length::Fill)
        .height(Length::Fill);

        let base_layout: Element<'_, Message> = row![sidebar, main_area]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        if let Some(modal) = self.notification_modal.as_ref() {
            stack![base_layout, views::notification_modal::view(modal)].into()
        } else if let Some(modal) = self.restore_modal.as_ref() {
            stack![base_layout, views::restore_modal::view(modal)].into()
        } else {
            base_layout
        }
    }
}

fn empty_placeholder<'a>() -> Element<'a, Message> {
    container(
        text("Load a Suikoden I save file from the Saves tab or Open File.")
            .size(14)
            .color(theme::TEXT_MUTED),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .into()
}
