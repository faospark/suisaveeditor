use std::collections::HashSet;
use std::path::PathBuf;

use iced::widget::{
    button, checkbox, column, container, horizontal_rule, image, pick_list, row, scrollable, text,
    Space,
};
use iced::{Alignment, Element, Length};

use crate::data::character_name;
use crate::env_detect::{GameEnvStatus, SaveSlotSummary, SavesSortMode, SnapshotInfo};
use crate::gamedata::PortraitCache;
use crate::Message;
use suisave_core::theme;

pub fn view<'a>(
    env: &'a GameEnvStatus,
    saves: &'a [SaveSlotSummary],
    snapshots: &'a [SnapshotInfo],
    active_path: Option<&'a PathBuf>,
    sort_mode: SavesSortMode,
    portraits: &'a PortraitCache,
    selected_snapshot: Option<&'a SnapshotInfo>,
    snapshot_entries: &'a [String],
    selected_restore_entries: &'a HashSet<String>,
) -> Element<'a, Message> {
    let sort_options = ["Most Recent", "Slot Number"];
    let current_sort = match sort_mode {
        SavesSortMode::MostRecent => "Most Recent",
        SavesSortMode::SlotNumber => "Slot Number",
    };

    let env_badge = if env.is_ready() {
        container(
            text(if env.edit_save_enabled == Some(true) {
                "SuikodenFix Ready (EditSave = true)"
            } else {
                "SuikodenFix Found (EditSave = false)"
            })
            .size(12)
            .color(if env.edit_save_enabled == Some(true) {
                theme::ACCENT_GREEN
            } else {
                theme::ACCENT_GOLD
            }),
        )
        .padding([4, 10])
        .style(theme::badge_style(if env.edit_save_enabled == Some(true) {
            theme::ACCENT_GREEN
        } else {
            theme::ACCENT_GOLD
        }))
    } else {
        container(
            text("Game folder not detected — check Settings")
                .size(12)
                .color(theme::ACCENT_RED),
        )
        .padding([4, 10])
        .style(theme::badge_style(theme::ACCENT_RED))
    };

    let header = row![
        column![
            text("Suikoden I Save Slots (gsd1)")
                .font(theme::FONT_BOLD)
                .size(20)
                .color(theme::TEXT_PRIMARY),
            text(
                env.decrypted_saves_dir
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "No gsd1 decrypted folder detected".to_string())
            )
            .size(12)
            .color(theme::TEXT_MUTED),
        ]
        .spacing(4),
        Space::with_width(Length::Fill),
        env_badge,
    ]
    .align_y(Alignment::Center);

    let toolbar = row![
        button(text("Open File...").size(13).color(theme::TEXT_PRIMARY))
            .padding([7, 14])
            .style(theme::secondary_button_style)
            .on_press(Message::OpenFile),
        button(text("Refresh").size(13).color(theme::TEXT_PRIMARY))
            .padding([7, 14])
            .style(theme::secondary_button_style)
            .on_press(Message::RefreshSaves),
        button(text("Create ZIP Snapshot").size(13).color(theme::TEXT_PRIMARY))
            .padding([7, 14])
            .style(theme::secondary_button_style)
            .on_press(Message::CreateSnapshot),
        Space::with_width(Length::Fill),
        text("Sort:").size(13).color(theme::TEXT_MUTED),
        pick_list(sort_options, Some(current_sort), |choice| {
            let mode = if choice == "Slot Number" {
                SavesSortMode::SlotNumber
            } else {
                SavesSortMode::MostRecent
            };
            Message::SavesSortChanged(mode)
        })
        .padding([6, 10])
        .text_size(13)
        .style(theme::pick_list_style)
        .menu_style(theme::pick_list_menu_style),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut saves_col = column![].spacing(8);
    if saves.is_empty() {
        saves_col = saves_col.push(
            container(
                text("No decrypted gsd1 save files found. Enable EditSave in Settings or open a JSON save manually.")
                    .size(13)
                    .color(theme::TEXT_MUTED),
            )
            .width(Length::Fill)
            .padding(20)
            .style(theme::empty_slot_card_style),
        );
    } else {
        for slot in saves {
            let is_active = active_path.is_some_and(|p| p == &slot.path);
            let mut party_row = row![].spacing(4);
            for &cid in &slot.party_members {
                if cid >= 0 {
                    if let Some(handle) = portraits.get(cid) {
                        party_row = party_row.push(
                            image(handle)
                                .width(Length::Fixed(34.0))
                                .height(Length::Fixed(34.0)),
                        );
                    } else {
                        party_row = party_row.push(
                            container(
                                text(character_name(cid).chars().take(2).collect::<String>())
                                    .size(11)
                                    .color(theme::TEXT_MUTED),
                            )
                            .width(Length::Fixed(34.0))
                            .height(Length::Fixed(34.0))
                            .center_x(Length::Fill)
                            .center_y(Length::Fill)
                            .style(theme::badge_style(theme::border_subtle())),
                        );
                    }
                }
            }

            let mut actions = row![].spacing(6).align_y(Alignment::Center);
            if slot.has_backup {
                let restore_label = if slot.backup_differs {
                    "Diff / Restore .bak"
                } else {
                    "View .bak"
                };
                actions = actions.push(
                    button(text(restore_label).size(12).color(theme::TEXT_PRIMARY))
                        .padding([6, 10])
                        .style(theme::secondary_button_style)
                        .on_press(Message::OpenRestoreModal(slot.path.clone())),
                );
            }
            actions = actions.push(
                button(
                    text(if is_active { "Loaded" } else { "Load" })
                        .font(theme::FONT_BOLD)
                        .size(12)
                        .color(if is_active {
                            theme::TEXT_PRIMARY
                        } else {
                            theme::current_accent().button_text_color()
                        }),
                )
                .padding([6, 14])
                .style(if is_active {
                    theme::secondary_button_style
                } else {
                    theme::primary_button_style
                })
                .on_press(Message::LoadSavePath(slot.path.clone())),
            );

            let card = container(
                row![
                    column![
                        row![
                            text(&slot.file_name)
                                .font(theme::FONT_BOLD)
                                .size(15)
                                .color(if is_active {
                                    theme::accent()
                                } else {
                                    theme::TEXT_PRIMARY
                                }),
                            text(format!("{} ({})", slot.hero_name, slot.castle_name))
                                .size(14)
                                .color(theme::TEXT_PRIMARY),
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center),
                        row![
                            text(format!("Time: {}", slot.play_time))
                                .size(12)
                                .color(theme::TEXT_MUTED),
                            text(format!("Potch: {}", slot.potch))
                                .size(12)
                                .color(theme::ACCENT_GOLD),
                            text(format!("Stars: {}/108", slot.recruited_stars))
                                .size(12)
                                .color(theme::ACCENT_CYAN),
                            text(&slot.date_saved)
                                .size(12)
                                .color(theme::TEXT_MUTED),
                        ]
                        .spacing(14),
                    ]
                    .spacing(5),
                    Space::with_width(Length::Fill),
                    party_row,
                    actions,
                ]
                .spacing(14)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([12, 14])
            .style(theme::card_style);

            saves_col = saves_col.push(card);
        }
    }

    let mut snap_col = column![
        text("ZIP Snapshots (backups/)")
            .font(theme::FONT_BOLD)
            .size(15)
            .color(theme::TEXT_PRIMARY),
    ]
    .spacing(8);

    if snapshots.is_empty() {
        snap_col = snap_col.push(
            text("No ZIP snapshots yet.")
                .size(12)
                .color(theme::TEXT_MUTED),
        );
    } else {
        for snap in snapshots {
            let is_sel = selected_snapshot.is_some_and(|s| s.path == snap.path);
            snap_col = snap_col.push(
                container(
                    row![
                        column![
                            text(&snap.file_name)
                                .font(theme::FONT_BOLD)
                                .size(13)
                                .color(theme::TEXT_PRIMARY),
                            text(format!("{} • {} file(s)", snap.date_label, snap.file_count))
                                .size(12)
                                .color(theme::TEXT_MUTED),
                        ]
                        .spacing(2),
                        Space::with_width(Length::Fill),
                        button(
                            text(if is_sel { "Selected" } else { "Inspect" })
                                .size(12)
                                .color(theme::TEXT_PRIMARY),
                        )
                        .padding([5, 10])
                        .style(theme::secondary_button_style)
                        .on_press(Message::SelectSnapshot(snap.path.clone())),
                        button(
                            text("Restore All")
                                .size(12)
                                .color(theme::TEXT_PRIMARY),
                        )
                        .padding([5, 10])
                        .style(theme::secondary_button_style)
                        .on_press(Message::RestoreSnapshotAll(snap.path.clone())),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([8, 12])
                .style(theme::card_style),
            );
        }
    }

    if let Some(snap) = selected_snapshot {
        let mut entries_col = column![
            row![
                text(format!("Snapshot Contents: {}", snap.file_name))
                    .font(theme::FONT_BOLD)
                    .size(13)
                    .color(theme::ACCENT_CYAN),
                Space::with_width(Length::Fill),
                button(text("Restore Selected").size(12).color(theme::TEXT_PRIMARY))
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
                .style(theme::card_style),
        );
    }

    column![
        header,
        toolbar,
        horizontal_rule(1),
        scrollable(column![saves_col, horizontal_rule(1), snap_col].spacing(16))
            .height(Length::Fill)
            .style(theme::scrollable_style),
    ]
    .spacing(12)
    .into()
}
