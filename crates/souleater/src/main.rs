#![cfg_attr(windows, windows_subsystem = "windows")]

mod data;
mod env_detect;
mod gamedata;
mod i18n;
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
use i18n::AppLanguage;
use save_file::SaveDocument;
use suisave_core::backup::{pick_open_file_async, pick_save_as_file_async};
use suisave_core::theme::{self, AccentTheme, BaseTheme};
use views::item_modal::{ItemModalState, ModalTarget};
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
    #[cfg(windows)]
    let _single_instance = match acquire_single_instance() {
        Some(guard) => guard,
        None => return Ok(()),
    };

    std::panic::set_hook(Box::new(|info| {
        let log_dir = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("SoulEater");
        let _ = std::fs::create_dir_all(&log_dir);
        let bt = std::backtrace::Backtrace::force_capture();
        let _ = std::fs::write(
            log_dir.join("crash.log"),
            format!("Panic: {info}\n\nBacktrace:\n{bt}"),
        );
    }));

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
    saves_search: String,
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
    warehouse_show_all: bool,

    // Flags UI state
    flags_search: String,

    // Settings UI state
    game_dir_input: String,

    // Modals
    item_modal: Option<ItemModalState>,
    restore_modal: Option<RestoreModalState>,
    notification_modal: Option<NotificationModalState>,
}

impl Default for App {
    fn default() -> Self {
        let settings = AppSettings::load();
        i18n::set_language(settings.language);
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
            saves_search: String::new(),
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
            warehouse_show_all: false,
            flags_search: String::new(),
            game_dir_input,
            item_modal: None,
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
    SavesSearchChanged(String),
    SavesSortChanged(SavesSortMode),
    CreateSnapshot,
    SelectSnapshot(PathBuf),
    ToggleSnapshotEntry(String, bool),
    RestoreSnapshotAll(PathBuf),
    RestoreSnapshotSelected(PathBuf),

    // Item Selection Modal
    OpenItemModal(ModalTarget, String, Option<ItemCategory>),
    CloseItemModal,
    SetModalSearch(String),
    SetModalCategory(Option<ItemCategory>),
    ApplyModalItem(ModalTarget, i64, i64),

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
    JumpToCombatant(i64),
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
    SetCombatantRunePiece(usize, usize, String),
    SetCombatantRune(usize, i64),
    SetCombatantItem(usize, usize, i64, i64, i64),

    // Inventory & Warehouse Tab
    SetPartyKeyItem(usize, i64),
    WarehouseSearchChanged(String),
    WarehouseCategoryChanged(Option<ItemCategory>),
    WarehouseShowAllChanged(bool),
    SetWarehouseEntry(usize, i64, i64),

    // Castle HQ Tab
    SetCastleLevel(i64),
    ToggleWindowSetBit(usize, bool),
    UnlockAllWindowSets,
    ToggleSoundSetBit(usize, bool),
    UnlockAllSoundSets,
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
    SetLanguage(AppLanguage),
    SetBaseTheme(BaseTheme),
    SetAccentTheme(AccentTheme),

    // Keyboard Shortcuts & Accessibility
    DismissTopModal,
    StepTab(isize),
    SelectTabByIndex(usize),
    FocusNext,
    FocusPrevious,
}

impl App {
    fn theme(&self) -> Theme {
        theme::app_theme()
    }

    fn subscription(&self) -> Subscription<Message> {
        iced::event::listen_with(|event, status, _id| match event {
            iced::Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                ..
            }) => {
                use keyboard::key::{Code, Named, Physical};
                if matches!(key.as_ref(), keyboard::Key::Named(Named::Escape)) {
                    return Some(Message::DismissTopModal);
                }

                let ctrl = modifiers.control() || modifiers.command();
                let alt = modifiers.alt();

                if ctrl {
                    match key.as_ref() {
                        keyboard::Key::Named(Named::Tab) => {
                            return Some(Message::StepTab(if modifiers.shift() { -1 } else { 1 }));
                        }
                        keyboard::Key::Named(Named::PageUp)
                        | keyboard::Key::Named(Named::ArrowUp) => {
                            return Some(Message::StepTab(-1));
                        }
                        keyboard::Key::Named(Named::PageDown)
                        | keyboard::Key::Named(Named::ArrowDown) => {
                            return Some(Message::StepTab(1));
                        }
                        _ => {}
                    }
                    match physical_key {
                        Physical::Code(Code::KeyO) => return Some(Message::OpenFile),
                        Physical::Code(Code::KeyS) => {
                            return Some(if modifiers.shift() {
                                Message::SaveAs
                            } else {
                                Message::Save
                            });
                        }
                        Physical::Code(Code::Digit1) => return Some(Message::SelectTabByIndex(0)),
                        Physical::Code(Code::Digit2) => return Some(Message::SelectTabByIndex(1)),
                        Physical::Code(Code::Digit3) => return Some(Message::SelectTabByIndex(2)),
                        Physical::Code(Code::Digit4) => return Some(Message::SelectTabByIndex(3)),
                        Physical::Code(Code::Digit5) => return Some(Message::SelectTabByIndex(4)),
                        Physical::Code(Code::Digit6) => return Some(Message::SelectTabByIndex(5)),
                        Physical::Code(Code::Digit7) => return Some(Message::SelectTabByIndex(6)),
                        Physical::Code(Code::Digit8) => return Some(Message::SelectTabByIndex(7)),
                        _ => {}
                    }
                    if let keyboard::Key::Character(c) = key.as_ref() {
                        if c.eq_ignore_ascii_case("o") || c == "\u{000F}" {
                            return Some(Message::OpenFile);
                        }
                        if c.eq_ignore_ascii_case("s") || c == "\u{0013}" {
                            return Some(if modifiers.shift() {
                                Message::SaveAs
                            } else {
                                Message::Save
                            });
                        }
                    }
                    return None;
                }

                if alt {
                    match key.as_ref() {
                        keyboard::Key::Named(Named::ArrowUp) => return Some(Message::StepTab(-1)),
                        keyboard::Key::Named(Named::ArrowDown) => return Some(Message::StepTab(1)),
                        _ => {}
                    }
                    return None;
                }

                if matches!(key.as_ref(), keyboard::Key::Named(Named::Tab)) {
                    return Some(if modifiers.shift() {
                        Message::FocusPrevious
                    } else {
                        Message::FocusNext
                    });
                }

                if status == iced::event::Status::Ignored {
                    match key.as_ref() {
                        keyboard::Key::Named(Named::ArrowUp) => return Some(Message::FocusPrevious),
                        keyboard::Key::Named(Named::ArrowDown) => return Some(Message::FocusNext),
                        _ => {}
                    }
                }
                None
            }
            iced::Event::Window(window::Event::FileDropped(path)) => {
                if path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("json"))
                {
                    Some(Message::FilePicked(Some(path)))
                } else {
                    None
                }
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
                self.status_message = Some((format!("Loaded {file_name}"), false));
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
        let short = message.lines().next().unwrap_or(title).to_string();
        self.status_message = Some((short, is_error));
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
                            self.notify(
                                "Save File Updated",
                                format!("Successfully saved changes to {name}."),
                                false,
                            );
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
                            self.notify(
                                "Save File Created",
                                format!("Successfully saved as {name}."),
                                false,
                            );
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
            Message::SavesSearchChanged(s) => {
                self.saves_search = s;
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
            Message::OpenItemModal(target, title, category) => {
                self.item_modal = Some(ItemModalState {
                    target,
                    title,
                    category,
                    search: String::new(),
                });
            }
            Message::CloseItemModal => {
                self.item_modal = None;
                self.restore_modal = None;
            }
            Message::SetModalSearch(s) => {
                if let Some(m) = self.item_modal.as_mut() {
                    m.search = s;
                }
            }
            Message::SetModalCategory(cat) => {
                if let Some(m) = self.item_modal.as_mut() {
                    m.category = cat;
                }
            }
            Message::ApplyModalItem(target, item_id, default_data) => {
                if let Some(doc) = self.doc.as_mut() {
                    match target {
                        ModalTarget::CombatantItem { pb_idx, slot } => {
                            let (_, cur_soubi, _) = doc.player_base_item(pb_idx, slot);
                            let next_soubi = if item_id <= 0 {
                                0
                            } else if cur_soubi == 0 {
                                data::item_category(item_id).default_soubi()
                            } else {
                                cur_soubi
                            };
                            doc.set_player_base_item(
                                pb_idx,
                                slot,
                                item_id,
                                next_soubi,
                                default_data,
                            );
                        }
                        ModalTarget::PartyKeyItem { slot } => {
                            doc.set_party_item(slot, item_id);
                        }
                        ModalTarget::WarehouseItem => {
                            if item_id > 0 {
                                let (norm, unapp) = doc.warehouse_entry(item_id as usize);
                                doc.set_warehouse_entry(
                                    item_id as usize,
                                    (norm + 1).min(99),
                                    unapp,
                                );
                            }
                        }
                        ModalTarget::WarehouseSwap { old_item_id } => {
                            let (old_norm, old_unapp) = doc.warehouse_entry(old_item_id);
                            if item_id <= 0 {
                                doc.set_warehouse_entry(old_item_id, 0, 0);
                            } else if item_id as usize != old_item_id {
                                let (dst_norm, dst_unapp) = doc.warehouse_entry(item_id as usize);
                                let move_norm = if old_norm == 0 && old_unapp == 0 {
                                    1
                                } else {
                                    old_norm
                                };
                                doc.set_warehouse_entry(old_item_id, 0, 0);
                                doc.set_warehouse_entry(
                                    item_id as usize,
                                    (dst_norm + move_norm).min(99),
                                    (dst_unapp + old_unapp).min(99),
                                );
                            }
                        }
                    }
                }
                self.item_modal = None;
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
            Message::JumpToCombatant(cid) => {
                if let Some(doc) = self.doc.as_ref() {
                    let len = doc.player_base_len();
                    if let Some(idx) = (0..len).find(|&i| doc.player_base_chara_no(i) == cid) {
                        self.selected_combatant = idx;
                        self.combatant_search.clear();
                        self.active_tab = Tab::Combatants;
                    }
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
            Message::SetCombatantRunePiece(idx, piece_idx, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let parsed = val.trim().parse::<i64>().unwrap_or(0);
                    doc.set_player_base_rune_piece(idx, piece_idx, parsed);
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
            Message::WarehouseShowAllChanged(b) => self.warehouse_show_all = b,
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
            Message::ToggleWindowSetBit(bit, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let cur = doc.window_set();
                    let next = if val { cur | (1 << bit) } else { cur & !(1 << bit) };
                    doc.set_window_set(next);
                }
            }
            Message::UnlockAllWindowSets => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_window_set(0x0F);
                }
            }
            Message::ToggleSoundSetBit(bit, val) => {
                if let Some(doc) = self.doc.as_mut() {
                    let cur = doc.sound_set();
                    let next = if val { cur | (1 << bit) } else { cur & !(1 << bit) };
                    doc.set_sound_set(next);
                }
            }
            Message::UnlockAllSoundSets => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.set_sound_set(0x0F);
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
            Message::SetLanguage(lang) => {
                self.settings.language = lang;
                i18n::set_language(lang);
                let _ = self.settings.save();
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
            Message::DismissTopModal => {
                if self.notification_modal.is_some() {
                    self.notification_modal = None;
                } else if self.item_modal.is_some() {
                    self.item_modal = None;
                } else if self.restore_modal.is_some() {
                    self.restore_modal = None;
                }
            }
            Message::StepTab(delta) => {
                let has_save = self.doc.is_some();
                let enabled: Vec<Tab> = Tab::ALL
                    .iter()
                    .copied()
                    .filter(|t| !t.requires_save() || has_save)
                    .collect();
                if let Some(pos) = enabled.iter().position(|&t| t == self.active_tab) {
                    let len = enabled.len() as isize;
                    let next = ((pos as isize + delta).rem_euclid(len)) as usize;
                    self.active_tab = enabled[next];
                }
            }
            Message::SelectTabByIndex(idx) => {
                if let Some(&tab) = Tab::ALL.get(idx) {
                    if !tab.requires_save() || self.doc.is_some() {
                        self.active_tab = tab;
                    }
                }
            }
            Message::FocusNext => return iced::widget::focus_next(),
            Message::FocusPrevious => return iced::widget::focus_previous(),
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let has_save = self.doc.is_some();

        let status_badge = if let Some(doc) = &self.doc {
            let mut label = doc.file_name.clone();
            if doc.dirty {
                label.push_str(" • ");
                label.push_str(i18n::tr("unsaved_changes"));
            }
            let badge_color = if doc.dirty {
                theme::ACCENT_GOLD
            } else {
                theme::ACCENT_GREEN
            };
            container(text(label).size(12).color(badge_color))
                .padding([5, 10])
                .style(theme::badge_style(badge_color))
        } else {
            container(text(i18n::tr("no_file_loaded")).size(12).color(theme::TEXT_MUTED))
                .padding([5, 10])
                .style(theme::badge_style(theme::TEXT_MUTED))
        };

        let mut bar_row = row![
            text(i18n::tr("app_title"))
                .size(20)
                .color(theme::accent()),
            Space::with_width(Length::Fixed(12.0)),
            status_badge,
            Space::with_width(Length::Fill),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        if let Some((msg, is_err)) = &self.status_message {
            bar_row = bar_row.push(
                container(
                    text(msg)
                        .size(12)
                        .color(if *is_err {
                            theme::ACCENT_RED
                        } else {
                            theme::TEXT_MUTED
                        }),
                )
                .padding([0, 8]),
            );
        }

        if self.active_tab != Tab::Saves {
            let open_btn = button(
                row![
                    theme::icon(theme::icons::FOLDER_OPEN, 15.0),
                    text(i18n::tr("open_save")).size(13),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([7, 14])
            .style(theme::secondary_button_style)
            .on_press(Message::OpenFile);

            let mut save_btn = button(
                row![
                    theme::icon(theme::icons::SAVE, 15.0),
                    text(i18n::tr("save")).size(13),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([7, 14])
            .style(if self.doc.as_ref().is_some_and(|d| d.dirty) {
                theme::primary_button_style
            } else {
                theme::secondary_button_style
            });

            let mut save_as_btn = button(
                row![
                    theme::icon(theme::icons::SAVE_AS, 15.0),
                    text(i18n::tr("save_as")).size(13),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([7, 14])
            .style(theme::secondary_button_style);

            if has_save {
                save_btn = save_btn.on_press(Message::Save);
                save_as_btn = save_as_btn.on_press(Message::SaveAs);
            }

            bar_row = bar_row.push(open_btn).push(save_btn).push(save_as_btn);
        }

        let top_bar = container(bar_row)
            .padding([10, 18])
            .width(Length::Fill)
            .style(theme::top_bar_style);

        let mut nav_col = column![text(i18n::tr("editors")).size(11).color(theme::TEXT_MUTED)].spacing(4);

        for tab in Tab::ALL {
            if tab == Tab::Settings {
                nav_col = nav_col
                    .push(Space::with_height(Length::Fixed(10.0)))
                    .push(horizontal_rule(1))
                    .push(Space::with_height(Length::Fixed(10.0)))
                    .push(text(i18n::tr("tools")).size(11).color(theme::TEXT_MUTED));
            }
            let disabled = tab.requires_save() && !has_save;
            let active = self.active_tab == tab;
            let btn = button(
                row![
                    theme::icon(tab.icon_char(), 16.0),
                    theme::active_text(tab.label(), 13.0, active),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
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
            iced::widget::scrollable(nav_col.padding(12)).style(theme::scrollable_style),
        )
        .width(Length::Fixed(235.0))
        .height(Length::Fill)
        .style(theme::sidebar_style);

        let body: Element<'_, Message> = match self.active_tab {
            Tab::Saves => views::saves::view(
                &self.env,
                &self.saves,
                &self.snapshots,
                self.doc.as_ref().map(|d| &d.path),
                &self.saves_search,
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
                Some(doc) => views::inventory::view(
                    doc,
                    &self.warehouse_search,
                    self.warehouse_category,
                    self.warehouse_show_all,
                ),
                None => empty_placeholder(),
            },
            Tab::Castle => match self.doc.as_ref() {
                Some(doc) => views::castle::view(doc, &self.portraits),
                None => empty_placeholder(),
            },
            Tab::Flags => match self.doc.as_ref() {
                Some(doc) => views::flags::view(doc, &self.flags_search),
                None => empty_placeholder(),
            },
        };

        let main_area = container(body)
            .width(Length::Fill)
            .height(Length::Fill);

        let base_layout: Element<'_, Message> = column![
            top_bar,
            row![sidebar, main_area]
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into();

        if let Some(modal) = self.notification_modal.as_ref() {
            stack![base_layout, views::notification_modal::view(modal)].into()
        } else if let Some(modal) = self.item_modal.as_ref() {
            stack![base_layout, views::item_modal::view(modal)].into()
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

#[cfg(windows)]
struct SingleInstanceGuard(*mut std::ffi::c_void);

#[cfg(windows)]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            #[link(name = "kernel32")]
            extern "system" {
                fn CloseHandle(hObject: *mut std::ffi::c_void) -> i32;
            }
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

#[cfg(windows)]
fn acquire_single_instance() -> Option<SingleInstanceGuard> {
    use std::ffi::c_void;

    const ERROR_ALREADY_EXISTS: u32 = 183;
    const SW_RESTORE: i32 = 9;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(
            lpMutexAttributes: *mut c_void,
            bInitialOwner: i32,
            lpName: *const u16,
        ) -> *mut c_void;
        fn GetLastError() -> u32;
        fn CloseHandle(hObject: *mut c_void) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> *mut c_void;
        fn IsIconic(hWnd: *mut c_void) -> i32;
        fn ShowWindow(hWnd: *mut c_void, nCmdShow: i32) -> i32;
        fn SetForegroundWindow(hWnd: *mut c_void) -> i32;
    }

    let mutex_name: Vec<u16> = "Local\\SoulEater_SingleInstance_Mutex\0"
        .encode_utf16()
        .collect();
    let title_w: Vec<u16> = "SoulEater — Suikoden I Save Editor\0"
        .encode_utf16()
        .collect();

    unsafe {
        let handle = CreateMutexW(std::ptr::null_mut(), 0, mutex_name.as_ptr());
        if handle.is_null() {
            return Some(SingleInstanceGuard(std::ptr::null_mut()));
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(handle);
            let hwnd = FindWindowW(std::ptr::null(), title_w.as_ptr());
            if !hwnd.is_null() {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                SetForegroundWindow(hwnd);
            }
            return None;
        }
        Some(SingleInstanceGuard(handle))
    }
}
