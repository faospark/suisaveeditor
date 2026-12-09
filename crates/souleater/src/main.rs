#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use iced::widget::{
    button, column, container, horizontal_rule, row, scrollable, text, Space,
};
use iced::{window, Alignment, Element, Font, Length, Size, Task, Theme};
use serde_json::Value;

use suisave_core::backup::{
    pick_open_file_async, pick_save_as_file_async, read_save_json_with_backup,
    write_save_json_with_backup,
};
use suisave_core::theme;

const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/icon.png");
const NOTO_SANS_TTF: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Variable.ttf");
const NOTO_SANS_CJK_OTF: &[u8] = include_bytes!("../../../assets/fonts/NotoSansCJKjp-Regular.otf");
const MATERIAL_SYMBOLS_TTF: &[u8] =
    include_bytes!("../../../assets/fonts/MaterialSymbolsRounded.ttf");

pub fn main() -> iced::Result {
    let icon = window::icon::from_file_data(APP_ICON_PNG, None).ok();

    iced::application(
        "Soul Eater Save Editor — Suikoden I HD Remaster",
        App::update,
        App::view,
    )
    .theme(App::theme)
    .font(NOTO_SANS_TTF)
    .font(NOTO_SANS_CJK_OTF)
    .font(MATERIAL_SYMBOLS_TTF)
    .default_font(Font::with_name("Noto Sans CJK JP"))
    .window(window::Settings {
        size: Size::new(1240.0, 820.0),
        min_size: Some(Size::new(1024.0, 640.0)),
        position: window::Position::Centered,
        icon,
        ..Default::default()
    })
    .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Saves,
    General,
}

#[derive(Debug, Clone)]
struct SaveDoc {
    path: PathBuf,
    file_name: String,
    backup_path: Option<PathBuf>,
    data: Value,
    dirty: bool,
}

struct App {
    active_tab: Tab,
    doc: Option<SaveDoc>,
    gsd1_dir: Option<PathBuf>,
    saves: Vec<PathBuf>,
    last_dir: Option<PathBuf>,
    status: Option<(String, bool)>,
}

impl Default for App {
    fn default() -> Self {
        let gsd1_dir = detect_gsd1_dir();
        let saves = gsd1_dir
            .as_deref()
            .map(scan_json_saves)
            .unwrap_or_default();
        Self {
            active_tab: Tab::Saves,
            doc: None,
            gsd1_dir,
            saves,
            last_dir: None,
            status: None,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    SelectTab(Tab),
    RefreshSaves,
    OpenFile,
    FileOpened(Option<PathBuf>),
    LoadSave(PathBuf),
    SaveFile,
    SaveFileAs,
    SaveAsPicked(Option<PathBuf>),
}

impl App {
    fn theme(&self) -> Theme {
        theme::app_theme()
    }

    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::SelectTab(tab) => {
                self.active_tab = tab;
            }
            Message::RefreshSaves => {
                self.gsd1_dir = detect_gsd1_dir();
                self.saves = self
                    .gsd1_dir
                    .as_deref()
                    .map(scan_json_saves)
                    .unwrap_or_default();
            }
            Message::OpenFile => {
                let start = self.last_dir.clone().or_else(|| self.gsd1_dir.clone());
                return Task::perform(
                    pick_open_file_async("Suikoden I Save File (*.json)", start),
                    Message::FileOpened,
                );
            }
            Message::FileOpened(Some(path)) | Message::LoadSave(path) => {
                if let Some(parent) = path.parent() {
                    self.last_dir = Some(parent.to_path_buf());
                }
                match read_save_json_with_backup(&path) {
                    Ok((data, backup_path)) => {
                        let file_name = path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string();
                        let bak_note = if backup_path.is_some() {
                            " (.bak created silently)"
                        } else {
                            ""
                        };
                        self.status = Some((format!("Loaded {}{}", file_name, bak_note), false));
                        self.doc = Some(SaveDoc {
                            path,
                            file_name,
                            backup_path,
                            data,
                            dirty: false,
                        });
                        self.active_tab = Tab::General;
                    }
                    Err(e) => {
                        self.status = Some((e, true));
                    }
                }
            }
            Message::FileOpened(None) => {}
            Message::SaveFile => {
                if let Some(doc) = self.doc.as_mut() {
                    let target = doc.path.clone();
                    match write_save_json_with_backup(&doc.data, &target) {
                        Ok(new_bak) => {
                            if let Some(b) = new_bak {
                                doc.backup_path = Some(b);
                            }
                            doc.dirty = false;
                            self.status = Some((format!("Saved {}", doc.file_name), false));
                        }
                        Err(e) => self.status = Some((e, true)),
                    }
                }
            }
            Message::SaveFileAs => {
                if let Some(doc) = &self.doc {
                    return Task::perform(
                        pick_save_as_file_async(
                            "Suikoden I Save File (*.json)",
                            doc.file_name.clone(),
                            doc.path.clone(),
                        ),
                        Message::SaveAsPicked,
                    );
                }
            }
            Message::SaveAsPicked(Some(target)) => {
                if let Some(doc) = self.doc.as_mut() {
                    match write_save_json_with_backup(&doc.data, &target) {
                        Ok(new_bak) => {
                            if let Some(b) = new_bak {
                                doc.backup_path = Some(b);
                            }
                            doc.path = target.clone();
                            doc.file_name = target
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string();
                            doc.dirty = false;
                            self.status = Some((format!("Saved as {}", doc.file_name), false));
                        }
                        Err(e) => self.status = Some((e, true)),
                    }
                }
            }
            Message::SaveAsPicked(None) => {}
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let mut top_bar = row![
            text("Soul Eater Save Editor")
                .size(18)
                .color(theme::accent()),
            Space::with_width(Length::Fill),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        if let Some(doc) = &self.doc {
            top_bar = top_bar
                .push(
                    container(
                        text(&doc.file_name)
                            .size(12)
                            .color(theme::ACCENT_GREEN),
                    )
                    .padding([5, 10])
                    .style(theme::badge_style(theme::ACCENT_GREEN)),
                )
                .push(
                    button(text("Save").size(13))
                        .padding([7, 14])
                        .style(theme::primary_button_style)
                        .on_press(Message::SaveFile),
                )
                .push(
                    button(text("Save As...").size(13))
                        .padding([7, 14])
                        .style(theme::secondary_button_style)
                        .on_press(Message::SaveFileAs),
                );
        }

        top_bar = top_bar.push(
            button(text("Open Save...").size(13))
                .padding([7, 14])
                .style(theme::secondary_button_style)
                .on_press(Message::OpenFile),
        );

        let header = container(top_bar)
            .padding([12, 18])
            .width(Length::Fill)
            .style(theme::footer_bar_style);

        let sidebar = container(
            column![
                button(text("Saves (gsd1)").size(13))
                    .width(Length::Fill)
                    .padding([9, 12])
                    .style(theme::nav_button_style(self.active_tab == Tab::Saves))
                    .on_press(Message::SelectTab(Tab::Saves)),
                button(text("General").size(13))
                    .width(Length::Fill)
                    .padding([9, 12])
                    .style(theme::nav_button_style(self.active_tab == Tab::General))
                    .on_press(Message::SelectTab(Tab::General)),
            ]
            .spacing(6),
        )
        .padding(12)
        .width(Length::Fixed(210.0))
        .height(Length::Fill)
        .style(theme::sidebar_style);

        let body: Element<'_, Message> = match self.active_tab {
            Tab::Saves => self.view_saves(),
            Tab::General => self.view_general(),
        };

        let mut footer_row = row![].align_y(Alignment::Center);
        if let Some((msg, is_err)) = &self.status {
            footer_row = footer_row.push(text(msg).size(11).color(if *is_err {
                theme::ACCENT_RED
            } else {
                theme::ACCENT_GREEN
            }));
        }
        footer_row = footer_row
            .push(Space::with_width(Length::Fill))
            .push(
                text(concat!(
                    "Soul Eater Save Editor v",
                    env!("CARGO_PKG_VERSION")
                ))
                .size(11)
                .color(theme::TEXT_MUTED),
            );

        let footer = container(footer_row)
            .padding([5, 14])
            .width(Length::Fill)
            .style(theme::footer_bar_style);

        column![
            header,
            row![sidebar, container(body).width(Length::Fill).height(Length::Fill)]
                .height(Length::Fill),
            footer,
        ]
        .height(Length::Fill)
        .into()
    }

    fn view_saves(&self) -> Element<'_, Message> {
        let mut col = column![
            row![
                text("Suikoden I Decrypted Saves (gsd1)")
                    .size(20)
                    .color(theme::TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                button(text("Refresh").size(12))
                    .padding([6, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::RefreshSaves),
            ]
            .align_y(Alignment::Center),
            text(
                self.gsd1_dir
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "SuikodenFix\\Decrypted\\gsd1 not detected — use Open Save...".to_string()),
            )
            .size(12)
            .color(theme::TEXT_MUTED),
            horizontal_rule(1),
        ]
        .spacing(12);

        if self.saves.is_empty() {
            col = col.push(
                container(
                    text("No decrypted gsd1 .json saves found.")
                        .size(13)
                        .color(theme::TEXT_MUTED),
                )
                .padding(16)
                .width(Length::Fill)
                .style(theme::card_style),
            );
        } else {
            for path in &self.saves {
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let p_clone = path.clone();
                col = col.push(
                    button(text(name).size(13).color(theme::TEXT_PRIMARY))
                        .padding([10, 14])
                        .width(Length::Fill)
                        .style(theme::secondary_button_style)
                        .on_press(Message::LoadSave(p_clone)),
                );
            }
        }

        scrollable(col.padding(24))
            .height(Length::Fill)
            .style(theme::scrollable_style)
            .into()
    }

    fn view_general(&self) -> Element<'_, Message> {
        let content: Element<'_, Message> = if let Some(doc) = &self.doc {
            let keys: Vec<String> = doc
                .data
                .as_object()
                .map(|m| m.keys().cloned().collect())
                .unwrap_or_default();
            column![
                text(format!("Loaded: {}", doc.file_name))
                    .size(20)
                    .color(theme::ACCENT_GOLD),
                text(format!("Top-level JSON sections: {}", keys.join(", ")))
                    .size(12)
                    .color(theme::TEXT_MUTED),
                container(
                    text("Soul Eater scaffolding is ready for Suikoden I save schema fields.")
                        .size(13)
                        .color(theme::TEXT_PRIMARY),
                )
                .padding(16)
                .width(Length::Fill)
                .style(theme::card_style),
            ]
            .spacing(12)
            .into()
        } else {
            container(
                text("Open a Suikoden I decrypted .json save from the Saves tab or Open Save...")
                    .size(13)
                    .color(theme::TEXT_MUTED),
            )
            .padding(20)
            .style(theme::card_style)
            .into()
        };

        scrollable(column![content].padding(24))
            .height(Length::Fill)
            .style(theme::scrollable_style)
            .into()
    }
}

fn detect_gsd1_dir() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(r"D:\SteamLibrary\steamapps\common\Suikoden I and II HD Remaster\SuikodenFix\Decrypted\gsd1"),
        PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\common\Suikoden I and II HD Remaster\SuikodenFix\Decrypted\gsd1"),
    ];
    candidates.into_iter().find(|p| p.is_dir())
}

fn scan_json_saves(dir: &std::path::Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = entries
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
    out.sort();
    out
}
