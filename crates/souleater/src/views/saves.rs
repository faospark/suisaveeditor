use std::collections::HashSet;
use std::path::PathBuf;

use iced::widget::{
    button, checkbox, column, container, image, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Length};

use crate::data::character_name;
use crate::env_detect::{GameEnvStatus, SaveSlotSummary, SavesSortMode, SnapshotInfo};
use crate::gamedata::PortraitCache;
use crate::i18n;
use crate::Message;
use suisave_core::theme;

pub fn view<'a>(
    env: &'a GameEnvStatus,
    saves: &'a [SaveSlotSummary],
    snapshots: &'a [SnapshotInfo],
    active_path: Option<&'a PathBuf>,
    search: &'a str,
    sort_mode: SavesSortMode,
    portraits: &'a PortraitCache,
    selected_snapshot: Option<&'a SnapshotInfo>,
    snapshot_entries: &'a [String],
    selected_restore_entries: &'a HashSet<String>,
) -> Element<'a, Message> {
    let dir_label = env
        .decrypted_saves_dir
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Decrypted gsd1 save folder not detected".to_string());

    let header = row![
        column![
            row![
                text(i18n::tr("saves_title"))
                    .font(theme::FONT_BOLD)
                    .size(22)
                    .color(theme::TEXT_PRIMARY),
                container(
                    text(format!("{} {}", saves.len(), i18n::tr("found_suffix")))
                        .size(11)
                        .color(if saves.is_empty() {
                            theme::TEXT_MUTED
                        } else {
                            theme::ACCENT_CYAN
                        }),
                )
                .padding([3, 8])
                .style(theme::badge_style(if saves.is_empty() {
                    theme::TEXT_MUTED
                } else {
                    theme::ACCENT_CYAN
                })),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            text(dir_label).size(11).color(theme::TEXT_MUTED),
        ]
        .spacing(4),
        Space::with_width(Length::Fill),
        button(
            row![
                theme::icon(theme::icons::ARCHIVE, 14.0),
                text(i18n::tr("create_snapshot")).size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([7, 14])
        .style(theme::secondary_button_style)
        .on_press(Message::CreateSnapshot),
        button(
            row![
                theme::icon(theme::icons::REFRESH, 14.0),
                text(i18n::tr("refresh")).size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([7, 14])
        .style(theme::primary_button_style)
        .on_press(Message::RefreshSaves),
        button(
            row![
                theme::icon(theme::icons::FOLDER_OPEN, 14.0),
                text(i18n::tr("open_single_file")).size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([7, 14])
        .style(theme::secondary_button_style)
        .on_press(Message::OpenFile),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut content = column![header].spacing(14);

    if env.edit_save_enabled == Some(false) {
        content = content.push(
            container(
                row![
                    container(text("CONFIG").size(10).color(theme::ACCENT_GOLD))
                        .padding([2, 7])
                        .style(theme::badge_style(theme::ACCENT_GOLD)),
                    text("EditSave is currently set to false in BepInEx\\config\\SuikodenFix.cfg. Enable EditSave = true in Settings and save in-game to generate decrypted JSON saves.")
                        .size(12)
                        .color(theme::ACCENT_GOLD),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding(12)
            .width(Length::Fill)
            .style(theme::badge_style(theme::ACCENT_GOLD)),
        );
    }

    // Full ZIP Backup Snapshots card (above save files list, matching BrightShield)
    let mut snap_col = column![
        row![
            column![
                text(i18n::tr("snapshots_title"))
                    .font(theme::FONT_BOLD)
                    .size(15)
                    .color(theme::accent()),
                text(i18n::tr("snapshots_desc"))
                    .size(11)
                    .color(theme::TEXT_MUTED),
            ]
            .spacing(2),
            Space::with_width(Length::Fill),
            button(
                row![
                    theme::icon(theme::icons::ARCHIVE, 14.0),
                    text(i18n::tr("create_snapshot")).size(12),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([6, 12])
            .style(theme::primary_button_style)
            .on_press(Message::CreateSnapshot),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(10);

    if snapshots.is_empty() {
        snap_col = snap_col.push(
            text(i18n::tr("no_snapshots_yet"))
                .size(12)
                .color(theme::TEXT_MUTED),
        );
    } else {
        let mut snap_list = column![].spacing(6);
        for snap in snapshots {
            let is_sel = selected_snapshot.is_some_and(|s| s.path == snap.path);
            snap_list = snap_list.push(
                container(
                    row![
                        container(text("ZIP").size(10).color(theme::ACCENT_CYAN))
                            .padding([2, 7])
                            .style(theme::badge_style(theme::ACCENT_CYAN)),
                        column![
                            text(&snap.file_name)
                                .font(theme::FONT_BOLD)
                                .size(13)
                                .color(theme::TEXT_PRIMARY),
                            text(format!("{} • {} file(s)", snap.date_label, snap.file_count))
                                .size(11)
                                .color(theme::TEXT_MUTED),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        button(
                            text(if is_sel { "Selected" } else { "Inspect" })
                                .size(12)
                                .color(theme::TEXT_PRIMARY),
                        )
                        .padding([5, 10])
                        .style(theme::secondary_button_style)
                        .on_press(Message::SelectSnapshot(snap.path.clone())),
                        button(text(i18n::tr("restore_all")).size(12).color(theme::TEXT_PRIMARY))
                            .padding([5, 10])
                            .style(theme::secondary_button_style)
                            .on_press(Message::RestoreSnapshotAll(snap.path.clone())),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([8, 12])
                .style(theme::empty_slot_card_style),
            );
        }
        snap_col = snap_col.push(snap_list);
    }

    if let Some(snap) = selected_snapshot {
        let mut entries_col = column![
            row![
                text(format!("Snapshot Contents: {}", snap.file_name))
                    .font(theme::FONT_BOLD)
                    .size(13)
                    .color(theme::ACCENT_CYAN),
                Space::with_width(Length::Fill),
                button(text(i18n::tr("restore_selected")).size(12).color(theme::TEXT_PRIMARY))
                    .padding([5, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::RestoreSnapshotSelected(snap.path.clone())),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(6);

        for name in snapshot_entries {
            let checked = selected_restore_entries.contains(name);
            let name_clone = name.clone();
            entries_col = entries_col.push(
                checkbox(name, checked)
                    .on_toggle(move |val| Message::ToggleSnapshotEntry(name_clone.clone(), val))
                    .size(15)
                    .text_size(12),
            );
        }

        snap_col = snap_col.push(
            container(entries_col)
                .width(Length::Fill)
                .padding(12)
                .style(theme::empty_slot_card_style),
        );
    }

    content = content.push(
        container(snap_col)
            .width(Length::Fill)
            .padding(14)
            .style(theme::card_style),
    );

    // Filter & sort toolbar (Search + Most Recent / Slot # toggle buttons)
    let toolbar = row![
        text_input(i18n::tr("search_saves_placeholder"), search)
            .on_input(Message::SavesSearchChanged)
            .padding(7)
            .size(12)
            .width(Length::Fixed(340.0))
            .style(theme::input_style),
        Space::with_width(Length::Fill),
        text(i18n::tr("sort")).size(12).color(theme::TEXT_MUTED),
        button(text(i18n::tr("most_recent")).size(12))
            .padding([6, 12])
            .style(if sort_mode == SavesSortMode::MostRecent {
                theme::primary_button_style
            } else {
                theme::secondary_button_style
            })
            .on_press(Message::SavesSortChanged(SavesSortMode::MostRecent)),
        button(text(i18n::tr("slot_num")).size(12))
            .padding([6, 12])
            .style(if sort_mode == SavesSortMode::SlotNumber {
                theme::primary_button_style
            } else {
                theme::secondary_button_style
            })
            .on_press(Message::SavesSortChanged(SavesSortMode::SlotNumber)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    content = content.push(toolbar);

    let q = search.trim().to_ascii_lowercase();
    let mut filtered: Vec<&SaveSlotSummary> = saves
        .iter()
        .filter(|s| {
            if q.is_empty() {
                return true;
            }
            s.file_name.to_ascii_lowercase().contains(&q)
                || s.hero_name.to_ascii_lowercase().contains(&q)
                || s.castle_name.to_ascii_lowercase().contains(&q)
                || s.slot_num
                    .map(|n| n.to_string().contains(&q))
                    .unwrap_or(false)
        })
        .collect();

    match sort_mode {
        SavesSortMode::MostRecent => {
            filtered.sort_by(|a, b| {
                b.modified_secs
                    .cmp(&a.modified_secs)
                    .then_with(|| a.slot_num.cmp(&b.slot_num))
            });
        }
        SavesSortMode::SlotNumber => {
            filtered.sort_by(|a, b| {
                a.slot_num
                    .unwrap_or(u32::MAX)
                    .cmp(&b.slot_num.unwrap_or(u32::MAX))
                    .then_with(|| a.file_name.cmp(&b.file_name))
            });
        }
    }

    if filtered.is_empty() {
        let empty_msg = if saves.is_empty() {
            "No decrypted .json saves were found in SuikodenFix\\Decrypted\\gsd1.\nMake sure EditSave = true in SuikodenFix config and save your game once, or click \"Open Single File...\" to open a standalone JSON save."
        } else {
            "No save files match your current search filter."
        };
        content = content.push(
            container(
                column![
                    text(if saves.is_empty() {
                        "No Decrypted Saves Found"
                    } else {
                        "No Matching Saves"
                    })
                    .size(16)
                    .color(theme::accent()),
                    text(empty_msg).size(12).color(theme::TEXT_MUTED),
                ]
                .spacing(8),
            )
            .padding(24)
            .width(Length::Fill)
            .style(theme::card_style),
        );
    } else {
        let mut grid = column![].spacing(10);
        for chunk in filtered.chunks(2) {
            let mut r = row![].spacing(12);
            for slot in chunk {
                r = r.push(save_slot_card(slot, active_path, portraits));
            }
            if chunk.len() == 1 {
                r = r.push(Space::with_width(Length::FillPortion(1)));
            }
            grid = grid.push(r);
        }
        content = content.push(grid);
    }

    scrollable(content.padding(24))
        .height(Length::Fill)
        .style(theme::scrollable_style)
        .into()
}

fn save_slot_card<'a>(
    slot: &'a SaveSlotSummary,
    active_path: Option<&'a PathBuf>,
    portraits: &'a PortraitCache,
) -> Element<'a, Message> {
    let is_active = active_path.is_some_and(|p| p == &slot.path);
    let accent = theme::accent();

    let slot_badge_txt = match slot.slot_num {
        Some(n) => format!("Slot #{n}"),
        None => "Save".to_string(),
    };

    let mut title_row = row![
        text(&slot.file_name)
            .font(theme::FONT_BOLD)
            .size(14)
            .color(if is_active { accent } else { theme::TEXT_PRIMARY }),
        container(text(slot_badge_txt).size(10).color(theme::ACCENT_CYAN))
            .padding([2, 7])
            .style(theme::badge_style(theme::ACCENT_CYAN)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if is_active {
        title_row = title_row.push(
            container(text(i18n::tr("loaded_badge")).size(10).color(theme::ACCENT_GREEN))
                .padding([2, 7])
                .style(theme::badge_style(theme::ACCENT_GREEN)),
        );
    }

    let subtitle = if !slot.castle_name.trim().is_empty() {
        format!("{}  •  {} HQ", slot.hero_name, slot.castle_name)
    } else {
        slot.hero_name.clone()
    };

    let mut party_strip = row![].spacing(4).align_y(Alignment::Center);
    let mut has_any_portrait = false;
    for &cid in &slot.party_members {
        if cid >= 0 {
            if let Some(handle) = portraits.get(cid) {
                has_any_portrait = true;
                party_strip = party_strip.push(
                    container(image(handle).width(30).height(30))
                        .padding(2)
                        .style(theme::portrait_card_style(false)),
                );
            } else {
                has_any_portrait = true;
                party_strip = party_strip.push(
                    container(
                        text(character_name(cid).chars().take(2).collect::<String>())
                            .size(10)
                            .color(theme::TEXT_MUTED),
                    )
                    .width(34)
                    .height(34)
                    .center_x(Length::Fixed(34.0))
                    .center_y(Length::Fixed(34.0))
                    .style(theme::portrait_card_style(false)),
                );
            }
        }
    }

    let left_info = column![
        title_row,
        text(subtitle).size(12).color(theme::TEXT_PRIMARY),
    ]
    .spacing(4);

    let mut top_section = row![left_info, Space::with_width(Length::Fill)]
        .spacing(8)
        .align_y(Alignment::Center);
    if has_any_portrait {
        top_section = top_section.push(party_strip);
    }

    let stats_row = row![
        text(format!("Time: {}", slot.play_time))
            .size(11)
            .color(theme::TEXT_MUTED),
        text(format!("Potch: {}", format_with_commas(slot.potch)))
            .size(11)
            .color(theme::TEXT_MUTED),
        text(format!("Stars: {}/108", slot.recruited_stars))
            .size(11)
            .color(theme::TEXT_MUTED),
        Space::with_width(Length::Fill),
        text(&slot.date_saved)
            .size(10)
            .color(theme::TEXT_MUTED),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let open_card = button(column![top_section, stats_row].spacing(8))
        .padding([10, 14])
        .width(Length::Fill)
        .style(theme::accent_choice_button_style(is_active, accent))
        .on_press(Message::LoadSavePath(slot.path.clone()));

    let slot_widget: Element<'a, Message> = if slot.has_backup {
        let note_text = if slot.backup_differs {
            "Backup differs from current save"
        } else {
            "Backup matches current save (identical)"
        };
        let note_color = if slot.backup_differs {
            theme::ACCENT_GOLD
        } else {
            theme::TEXT_MUTED
        };
        column![
            open_card,
            row![
                text(note_text).size(11).color(note_color),
                Space::with_width(Length::Fill),
                button(
                    row![
                        theme::icon(theme::icons::RESTORE, 13.0),
                        text(i18n::tr("restore_bak")).size(11),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([4, 10])
                .style(if slot.backup_differs {
                    theme::primary_button_style
                } else {
                    theme::secondary_button_style
                })
                .on_press(Message::OpenRestoreModal(slot.path.clone())),
            ]
            .padding([2, 4])
            .align_y(Alignment::Center),
        ]
        .spacing(4)
        .into()
    } else {
        open_card.into()
    };

    container(slot_widget)
        .width(Length::FillPortion(1))
        .into()
}

fn format_with_commas(n: i64) -> String {
    let neg = n < 0;
    let digits = n.abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if neg {
        out.push('-');
    }
    out.chars().rev().collect()
}
