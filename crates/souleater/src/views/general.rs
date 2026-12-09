use iced::widget::{
    button, column, container, image, pick_list, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Length};

use crate::data::{character_name, find_option, party_character_options, NamedOption};
use crate::gamedata::PortraitCache;
use crate::i18n;
use crate::save_file::SaveDocument;
use crate::Message;
use suisave_core::theme;

pub fn view<'a>(doc: &'a SaveDocument, portraits: &'a PortraitCache) -> Element<'a, Message> {
    let hero_name = doc.hero_name();
    let castle_name = doc.castle_name();
    let potch = doc.potch().to_string();
    let (hours, mins, secs) = doc.play_time_hms();

    let party = doc.party_members();
    let party_opts = party_character_options();

    let hero_card = container(
        column![
            text(i18n::tr("identity_names"))
                .font(theme::FONT_BOLD)
                .size(16)
                .color(theme::TEXT_PRIMARY),
            row![
                column![
                    text(i18n::tr("hero_name")).size(12).color(theme::TEXT_MUTED),
                    text_input("Tir", &hero_name)
                        .on_input(Message::SetHeroName)
                        .padding([7, 10])
                        .size(13)
                        .style(theme::input_style),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
                column![
                    text(i18n::tr("castle_name")).size(12).color(theme::TEXT_MUTED),
                    text_input("Toran", &castle_name)
                        .on_input(Message::SetCastleName)
                        .padding([7, 10])
                        .size(13)
                        .style(theme::input_style),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
                column![
                    text(i18n::tr("potch_gold")).size(12).color(theme::TEXT_MUTED),
                    row![
                        text_input("0", &potch)
                            .on_input(Message::SetPotch)
                            .padding([7, 10])
                            .size(13)
                            .style(theme::input_style),
                        button(text("9,999,999").size(12).color(theme::TEXT_PRIMARY))
                            .padding([7, 12])
                            .style(theme::secondary_button_style)
                            .on_press(Message::SetPotch("9999999".to_string())),
                    ]
                    .spacing(6),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
            ]
            .spacing(12),
            row![
                column![
                    text(i18n::tr("play_time_hours")).size(12).color(theme::TEXT_MUTED),
                    text_input("0", &hours.to_string())
                        .on_input(move |v| Message::SetPlayTimePart(0, v))
                        .padding([7, 10])
                        .size(13)
                        .style(theme::input_style),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
                column![
                    text(i18n::tr("minutes_label")).size(12).color(theme::TEXT_MUTED),
                    text_input("0", &mins.to_string())
                        .on_input(move |v| Message::SetPlayTimePart(1, v))
                        .padding([7, 10])
                        .size(13)
                        .style(theme::input_style),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
                column![
                    text(i18n::tr("seconds_label")).size(12).color(theme::TEXT_MUTED),
                    text_input("0", &secs.to_string())
                        .on_input(move |v| Message::SetPlayTimePart(2, v))
                        .padding([7, 10])
                        .size(13)
                        .style(theme::input_style),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
            ]
            .spacing(12),
        ]
        .spacing(12),
    )
    .width(Length::Fill)
    .padding(16)
    .style(theme::card_style);

    let mut party_grid = column![
        row![
            text(i18n::tr("active_party_header"))
                .font(theme::FONT_BOLD)
                .size(16)
                .color(theme::TEXT_PRIMARY),
            Space::with_width(Length::Fill),
            text(format!(
                "Active: {}/6",
                party.iter().filter(|&&c| c >= 0).count()
            ))
            .size(12)
            .color(theme::ACCENT_CYAN),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(10);

    for row_idx in 0..2 {
        let mut r = row![].spacing(10);
        for col_idx in 0..3 {
            let slot = row_idx * 3 + col_idx;
            let cid = party[slot];
            let selected = find_option(&party_opts, cid);

            let portrait_elem: Element<'a, Message> = if cid >= 0 {
                let inner: Element<'a, Message> = if let Some(handle) = portraits.get(cid) {
                    image(handle)
                        .width(Length::Fixed(48.0))
                        .height(Length::Fixed(48.0))
                        .into()
                } else {
                    container(
                        text(character_name(cid).chars().take(2).collect::<String>())
                            .size(13)
                            .color(theme::TEXT_MUTED),
                    )
                    .width(Length::Fixed(48.0))
                    .height(Length::Fixed(48.0))
                    .center_x(Length::Fixed(48.0))
                    .center_y(Length::Fixed(48.0))
                    .style(theme::badge_style(theme::border_subtle()))
                    .into()
                };
                button(inner)
                    .padding(2)
                    .style(theme::portrait_button_style)
                    .on_press(Message::JumpToCombatant(cid))
                    .into()
            } else {
                container(text("-").size(14).color(theme::TEXT_MUTED))
                    .width(Length::Fixed(48.0))
                    .height(Length::Fixed(48.0))
                    .center_x(Length::Fixed(48.0))
                    .center_y(Length::Fixed(48.0))
                    .style(theme::empty_slot_card_style)
                    .into()
            };

            let slot_card = container(
                row![
                    portrait_elem,
                    column![
                        text(format!("Slot {}", slot + 1))
                            .size(11)
                            .color(theme::TEXT_MUTED),
                        pick_list(party_opts.clone(), Some(selected), move |opt: NamedOption| {
                            Message::SetPartyMember(slot, opt.id)
                        })
                        .width(Length::Fill)
                        .padding([6, 8])
                        .text_size(12)
                        .style(theme::pick_list_style)
                        .menu_style(theme::pick_list_menu_style),
                    ]
                    .spacing(4)
                    .width(Length::Fill),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .width(Length::FillPortion(1))
            .padding(10)
            .style(theme::card_style);

            r = r.push(slot_card);
        }
        party_grid = party_grid.push(r);
    }

    let party_card = container(party_grid)
        .width(Length::Fill)
        .padding(16)
        .style(theme::card_style);

    let vil_no = doc.get_i64(Some("party_data"), "vil_no").to_string();
    let map_no = doc.get_i64(Some("party_data"), "map_no").to_string();
    let area_no = doc.get_i64(Some("party_data"), "area_no").to_string();
    let pos_x = doc.get_i64(Some("party_data"), "x").to_string();
    let pos_y = doc.get_i64(Some("party_data"), "y").to_string();
    let date_saved = doc.get_str(None, "date_time_now");

    let location_card = container(
        column![
            text(i18n::tr("location_metadata"))
                .font(theme::FONT_BOLD)
                .size(16)
                .color(theme::TEXT_PRIMARY),
            row![
                column![
                    text(i18n::tr("village_label")).size(12).color(theme::TEXT_MUTED),
                    text_input("0", &vil_no)
                        .on_input(|v| Message::SetPartyI64("vil_no", v))
                        .padding([7, 10])
                        .size(13)
                        .style(theme::input_style),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
                column![
                    text(i18n::tr("map_label")).size(12).color(theme::TEXT_MUTED),
                    text_input("0", &map_no)
                        .on_input(|v| Message::SetPartyI64("map_no", v))
                        .padding([7, 10])
                        .size(13)
                        .style(theme::input_style),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
                column![
                    text(i18n::tr("area_label")).size(12).color(theme::TEXT_MUTED),
                    text_input("0", &area_no)
                        .on_input(|v| Message::SetPartyI64("area_no", v))
                        .padding([7, 10])
                        .size(13)
                        .style(theme::input_style),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
                column![
                    text("X").size(12).color(theme::TEXT_MUTED),
                    text_input("0", &pos_x)
                        .on_input(|v| Message::SetPartyI64("x", v))
                        .padding([7, 10])
                        .size(13)
                        .style(theme::input_style),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
                column![
                    text("Y").size(12).color(theme::TEXT_MUTED),
                    text_input("0", &pos_y)
                        .on_input(|v| Message::SetPartyI64("y", v))
                        .padding([7, 10])
                        .size(13)
                        .style(theme::input_style),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
            ]
            .spacing(10),
            text(format!("Save Timestamp: {date_saved}"))
                .size(12)
                .color(theme::TEXT_MUTED),
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(16)
    .style(theme::card_style);

    scrollable(
        column![
            text(i18n::tr("general_header"))
                .font(theme::FONT_BOLD)
                .size(20)
                .color(theme::TEXT_PRIMARY),
            hero_card,
            party_card,
            location_card,
        ]
        .spacing(14)
        .padding(24),
    )
    .height(Length::Fill)
    .style(theme::scrollable_style)
    .into()
}
