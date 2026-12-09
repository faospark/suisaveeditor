use iced::widget::{
    button, column, container, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Length};

use crate::i18n;
use crate::save_file::SaveDocument;
use crate::Message;
use suisave_core::theme;

pub fn view<'a>(doc: &'a SaveDocument, search: &'a str) -> Element<'a, Message> {
    let len = doc.tmp_event_flag_len();
    let q = search.trim().to_lowercase();

    let header = row![
        column![
            text(i18n::tr("flags_header"))
                .font(theme::FONT_BOLD)
                .size(20)
                .color(theme::TEXT_PRIMARY),
            text(format!("{len} flag bytes (index 36 stores Window/Sound sets)"))
                .size(12)
                .color(theme::TEXT_MUTED),
        ]
        .spacing(4),
        Space::with_width(Length::Fill),
        text_input(i18n::tr("flags_filter_placeholder"), search)
            .on_input(Message::FlagsSearchChanged)
            .width(Length::Fixed(220.0))
            .padding([7, 10])
            .size(13)
            .style(theme::input_style),
    ]
    .align_y(Alignment::Center);

    let mut rows_col = column![].spacing(6);
    for idx in 0..len {
        let note = match idx {
            36 => "Window Set (low nibble) + Sound Set (high nibble)",
            _ => "",
        };
        if !q.is_empty()
            && !idx.to_string().contains(&q)
            && !note.to_lowercase().contains(&q)
        {
            continue;
        }

        let val = doc.tmp_event_flag(idx);
        let mut bits_row = row![].spacing(4);
        for bit in (0..8).rev() {
            let is_on = (val & (1 << bit)) != 0;
            bits_row = bits_row.push(
                button(
                    text(format!("b{bit}"))
                        .size(11)
                        .color(if is_on {
                            theme::current_accent().button_text_color()
                        } else {
                            theme::TEXT_MUTED
                        }),
                )
                .padding([4, 7])
                .style(if is_on {
                    theme::primary_button_style
                } else {
                    theme::secondary_button_style
                })
                .on_press(Message::ToggleTmpEventFlagBit(idx, bit)),
            );
        }

        rows_col = rows_col.push(
            container(
                row![
                    column![
                        text(format!("Byte [{idx:02}] = {val} (0x{val:02X})"))
                            .font(theme::FONT_BOLD)
                            .size(13)
                            .color(theme::TEXT_PRIMARY),
                        if note.is_empty() {
                            text(i18n::tr("raw_event_bitfield")).size(11).color(theme::TEXT_MUTED)
                        } else {
                            text(note).size(11).color(theme::ACCENT_CYAN)
                        },
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    bits_row,
                    text_input("0", &val.to_string())
                        .on_input(move |v| Message::SetTmpEventFlag(idx, v))
                        .width(Length::Fixed(58.0))
                        .padding([5, 8])
                        .size(12)
                        .style(theme::input_style),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(theme::card_style),
        );
    }

    column![
        header,
        scrollable(rows_col.padding(iced::Padding { top: 0.0, right: 14.0, bottom: 0.0, left: 0.0 }))
            .height(Length::Fill)
            .style(theme::scrollable_style),
    ]
    .spacing(10)
    .padding(24)
    .into()
}
