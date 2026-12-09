use iced::widget::{
    button, column, container, horizontal_rule, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Length};

use crate::env_detect::{AppSettings, GameEnvStatus};
use crate::Message;
use suisave_core::theme::{self, AccentTheme, BaseTheme};

pub fn view<'a>(
    settings: &'a AppSettings,
    env: &'a GameEnvStatus,
    game_dir_input: &'a str,
) -> Element<'a, Message> {
    let path_card = container(
        column![
            text("Game Installation & SuikodenFix")
                .font(theme::FONT_BOLD)
                .size(16)
                .color(theme::TEXT_PRIMARY),
            row![
                text_input(
                    "Auto-detected Suikoden I & II HD Remaster path...",
                    game_dir_input
                )
                .on_input(Message::SettingsGameDirInputChanged)
                .padding([7, 10])
                .size(13)
                .style(theme::input_style),
                button(text("Browse...").size(13).color(theme::TEXT_PRIMARY))
                    .padding([7, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::BrowseGameDir),
                button(text("Apply").size(13).color(theme::TEXT_PRIMARY))
                    .padding([7, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::ApplyCustomGameDir),
                button(text("Auto").size(13).color(theme::TEXT_PRIMARY))
                    .padding([7, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::ResetCustomGameDir),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                text(format!(
                    "BepInEx: {}   |   SuikodenFix: {}   |   EditSave: {}",
                    if env.bepinex_installed { "OK" } else { "Missing" },
                    if env.suikodenfix_installed() { "OK" } else { "Missing" },
                    match env.edit_save_enabled {
                        Some(true) => "true",
                        Some(false) => "false",
                        None => "unknown",
                    }
                ))
                .size(12)
                .color(theme::TEXT_MUTED),
                Space::with_width(Length::Fill),
                button(
                    text(if env.edit_save_enabled == Some(true) {
                        "Disable EditSave"
                    } else {
                        "Enable EditSave"
                    })
                    .size(12)
                    .color(theme::TEXT_PRIMARY),
                )
                .padding([6, 12])
                .style(theme::secondary_button_style)
                .on_press(Message::ToggleEditSave(env.edit_save_enabled != Some(true))),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(16)
    .style(theme::card_style);

    let mut base_row = row![].spacing(8);
    for base in BaseTheme::ALL {
        let active = settings.base_theme == *base;
        base_row = base_row.push(
            button(
                text(base.label())
                    .size(12)
                    .color(if active {
                        theme::current_accent().button_text_color()
                    } else {
                        theme::TEXT_PRIMARY
                    }),
            )
            .padding([6, 12])
            .style(if active {
                theme::primary_button_style
            } else {
                theme::secondary_button_style
            })
            .on_press(Message::SetBaseTheme(*base)),
        );
    }

    let mut accent_row = row![].spacing(8);
    for acc in AccentTheme::ALL {
        let active = settings.accent_theme == *acc;
        accent_row = accent_row.push(
            button(
                text(acc.label())
                    .size(12)
                    .color(if active {
                        acc.button_text_color()
                    } else {
                        theme::TEXT_PRIMARY
                    }),
            )
            .padding([6, 12])
            .style(if active {
                theme::primary_button_style
            } else {
                theme::secondary_button_style
            })
            .on_press(Message::SetAccentTheme(*acc)),
        );
    }

    let theme_card = container(
        column![
            text("Appearance")
                .font(theme::FONT_BOLD)
                .size(16)
                .color(theme::TEXT_PRIMARY),
            text("Base Theme").size(13).color(theme::TEXT_MUTED),
            base_row,
            text("Accent Color").size(13).color(theme::TEXT_MUTED),
            accent_row,
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(16)
    .style(theme::card_style);

    scrollable(
        column![
            text("SoulEater Settings")
                .font(theme::FONT_BOLD)
                .size(20)
                .color(theme::TEXT_PRIMARY),
            horizontal_rule(1),
            path_card,
            theme_card,
        ]
        .spacing(14),
    )
    .height(Length::Fill)
    .style(theme::scrollable_style)
    .into()
}
