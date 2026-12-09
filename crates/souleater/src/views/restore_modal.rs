use std::path::PathBuf;

use iced::widget::{
    button, column, container, horizontal_rule, mouse_area, row, scrollable, text, text_input,
    Space,
};
use iced::{Alignment, Element, Length};

use crate::env_detect::{compute_backup_diff, DiffEntry};
use crate::i18n;
use crate::Message;
use suisave_core::theme;

#[derive(Debug, Clone)]
pub struct RestoreModalState {
    pub save_path: PathBuf,
    pub file_name: String,
    pub diffs: Vec<DiffEntry>,
    pub search: String,
}

impl RestoreModalState {
    pub fn load(save_path: PathBuf) -> Result<Self, String> {
        let file_name = save_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let diffs = compute_backup_diff(&save_path)?;
        Ok(Self {
            save_path,
            file_name,
            diffs,
            search: String::new(),
        })
    }
}

pub fn view<'a>(modal: &'a RestoreModalState) -> Element<'a, Message> {
    let q = modal.search.trim().to_lowercase();
    let filtered: Vec<&DiffEntry> = modal
        .diffs
        .iter()
        .filter(|d| {
            q.is_empty()
                || d.path.to_lowercase().contains(&q)
                || d.before.to_lowercase().contains(&q)
                || d.after.to_lowercase().contains(&q)
        })
        .collect();

    let header = row![
        text(theme::icons::RESTORE.to_string())
            .font(theme::ICON_FONT)
            .size(18)
            .color(theme::ACCENT_CYAN),
        text(format!("Restore .bak Baseline — {}", modal.file_name))
            .font(theme::FONT_BOLD)
            .size(17)
            .color(theme::TEXT_PRIMARY),
        Space::with_width(Length::Fill),
        button(text(i18n::tr("cancel")).size(13).color(theme::TEXT_PRIMARY))
            .padding([6, 12])
            .style(theme::secondary_button_style)
            .on_press(Message::CloseRestoreModal),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let search_bar = text_input(i18n::tr("filter_json_paths"), &modal.search)
        .on_input(Message::RestoreModalSearchChanged)
        .padding([7, 10])
        .size(13)
        .style(theme::input_style);

    let mut list_col = column![].spacing(6);
    if filtered.is_empty() {
        list_col = list_col.push(
            text(if modal.diffs.is_empty() {
                "No differences detected between current save and .bak baseline."
            } else {
                "No matching differences."
            })
            .size(13)
            .color(theme::TEXT_MUTED),
        );
    } else {
        for entry in filtered.iter().take(250) {
            let row_card = container(
                column![
                    text(&entry.path)
                        .font(theme::FONT_BOLD)
                        .size(12)
                        .color(theme::TEXT_PRIMARY),
                    row![
                        text(format!(".bak: {}", entry.before))
                            .size(12)
                            .color(theme::ACCENT_GREEN),
                        text(" -> ").size(12).color(theme::TEXT_MUTED),
                        text(format!("current: {}", entry.after))
                            .size(12)
                            .color(theme::ACCENT_GOLD),
                    ]
                    .spacing(6),
                ]
                .spacing(3),
            )
            .width(Length::Fill)
            .padding([8, 10])
            .style(theme::card_style);
            list_col = list_col.push(row_card);
        }
    }

    let footer = row![
        text(format!("{} change(s) from .bak", modal.diffs.len()))
            .size(12)
            .color(theme::TEXT_MUTED),
        Space::with_width(Length::Fill),
        button(
            text(i18n::tr("restore_bak"))
                .font(theme::FONT_BOLD)
                .size(13)
                .color(theme::current_accent().button_text_color()),
        )
        .padding([8, 18])
        .style(theme::primary_button_style)
        .on_press(Message::ConfirmRestoreBackup(modal.save_path.clone())),
    ]
    .align_y(Alignment::Center);

    let card = container(
        column![
            header,
            horizontal_rule(1),
            search_bar,
            scrollable(list_col)
                .height(Length::Fixed(340.0))
                .style(theme::scrollable_style),
            horizontal_rule(1),
            footer,
        ]
        .spacing(12),
    )
    .width(Length::Fixed(720.0))
    .padding(20)
    .style(theme::modal_card_style);

    let inner = mouse_area(card).on_press(Message::Noop);
    mouse_area(
        container(inner)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(theme::modal_backdrop_style),
    )
    .on_press(Message::CloseRestoreModal)
    .into()
}
