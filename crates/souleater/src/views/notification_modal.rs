use iced::widget::{button, column, container, horizontal_rule, mouse_area, row, text, Space};
use iced::{Alignment, Element, Length};

use crate::i18n;
use crate::Message;
use suisave_core::theme;

#[derive(Debug, Clone)]
pub struct NotificationModalState {
    pub title: String,
    pub message: String,
    pub is_error: bool,
}

pub fn view<'a>(modal: &'a NotificationModalState) -> Element<'a, Message> {
    let icon_char = if modal.is_error {
        theme::icons::WARNING
    } else {
        theme::icons::INFO
    };
    let icon_color = if modal.is_error {
        theme::ACCENT_RED
    } else {
        theme::ACCENT_GREEN
    };

    let header = row![
        text(icon_char.to_string())
            .font(theme::ICON_FONT)
            .size(20)
            .color(icon_color),
        text(&modal.title)
            .font(theme::FONT_BOLD)
            .size(18)
            .color(theme::TEXT_PRIMARY),
        Space::with_width(Length::Fill),
        button(
            text(i18n::tr("close"))
                .size(13)
                .color(theme::TEXT_PRIMARY),
        )
        .padding([6, 12])
        .style(theme::secondary_button_style)
        .on_press(Message::CloseNotificationModal),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let card = container(
        column![
            header,
            horizontal_rule(1),
            text(&modal.message)
                .size(13)
                .color(theme::TEXT_PRIMARY),
            row![
                Space::with_width(Length::Fill),
                button(
                    text(i18n::tr("ok"))
                        .font(theme::FONT_BOLD)
                        .size(13)
                        .color(theme::current_accent().button_text_color()),
                )
                .padding([8, 22])
                .style(theme::primary_button_style)
                .on_press(Message::CloseNotificationModal),
            ],
        ]
        .spacing(14),
    )
    .width(Length::Fixed(480.0))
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
    .on_press(Message::CloseNotificationModal)
    .into()
}
