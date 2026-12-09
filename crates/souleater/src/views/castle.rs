use iced::widget::{
    button, checkbox, column, container, image, pick_list, row, scrollable, text, Space,
};
use iced::{Alignment, Element, Length};

use crate::data::{
    find_option, NamedOption, BATH_PAINTING_OPTIONS, BATH_URN_OPTIONS,
};
use crate::gamedata::PortraitCache;
use crate::save_file::SaveDocument;
use crate::Message;
use suisave_core::theme;

const CASTLE_LEVELS: &[NamedOption] = &[
    NamedOption { id: 0, label: "Lv 0 - Pre-Castle" },
    NamedOption { id: 1, label: "Lv 1 - Toran Castle (Base)" },
    NamedOption { id: 2, label: "Lv 2 - Expanded HQ" },
    NamedOption { id: 3, label: "Lv 3 - Growing HQ" },
    NamedOption { id: 4, label: "Lv 4 - Grand Castle & Bathhouse" },
];

fn staff_header<'a>(
    portraits: &'a PortraitCache,
    char_id: i64,
    title: &'a str,
    subtitle: &'a str,
) -> Element<'a, Message> {
    let portrait: Element<'a, Message> = if let Some(handle) = portraits.get(char_id) {
        container(image(handle).width(42).height(42))
            .padding(2)
            .style(theme::portrait_card_style(false))
            .into()
    } else {
        container(text("?").size(14).color(theme::TEXT_MUTED))
            .width(46)
            .height(46)
            .center_x(Length::Fixed(46.0))
            .center_y(Length::Fixed(46.0))
            .style(theme::portrait_card_style(false))
            .into()
    };

    row![
        portrait,
        column![
            text(title)
                .font(theme::FONT_BOLD)
                .size(16)
                .color(theme::TEXT_PRIMARY),
            text(subtitle).size(11).color(theme::TEXT_MUTED),
        ]
        .spacing(2),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}

pub fn view<'a>(doc: &'a SaveDocument, portraits: &'a PortraitCache) -> Element<'a, Message> {
    let castle_lv = doc.castle_level();
    let tosyokan = doc.tosyokan();
    let hekiga_painted = doc.hekiga(0);
    let hekiga_turned = doc.hekiga(1);
    let win_mask = doc.window_set();
    let snd_mask = doc.sound_set();
    let win_count = (win_mask & 0x0F).count_ones();
    let snd_count = (snd_mask & 0x0F).count_ones();

    let mut win_checks = row![].spacing(14);
    for bit in 0..4 {
        let checked = (win_mask & (1 << bit)) != 0;
        win_checks = win_checks.push(
            checkbox(format!("Window Set {bit}"), checked)
                .on_toggle(move |val| Message::ToggleWindowSetBit(bit, val))
                .size(16)
                .text_size(13),
        );
    }

    let mut snd_checks = row![].spacing(14);
    let sound_labels = ["Set 0 (Voices)", "Set 1 (Animals)", "Set 2 (Instr.)", "Set 3 (Drums)"];
    for bit in 0..4 {
        let checked = (snd_mask & (1 << bit)) != 0;
        snd_checks = snd_checks.push(
            checkbox(sound_labels[bit], checked)
                .on_toggle(move |val| Message::ToggleSoundSetBit(bit, val))
                .size(16)
                .text_size(13),
        );
    }

    let ui_sets_card = container(
        column![
            row![
                column![
                    row![
                        staff_header(
                            portraits,
                            87,
                            "Window Sets Collected",
                            "Window • tmpEventFlagS[36] bits 0–3"
                        ),
                        Space::with_width(Length::Fill),
                        container(
                            text(format!("{win_count} / 4"))
                                .size(11)
                                .color(theme::ACCENT_GOLD),
                        )
                        .padding([3, 8])
                        .style(theme::badge_style(theme::ACCENT_GOLD)),
                        button(text("Unlock All 4").size(11).color(theme::TEXT_PRIMARY))
                            .padding([4, 10])
                            .style(theme::secondary_button_style)
                            .on_press(Message::UnlockAllWindowSets),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    win_checks,
                ]
                .spacing(10)
                .width(Length::FillPortion(1)),
                column![
                    row![
                        staff_header(
                            portraits,
                            86,
                            "Sound Sets Collected",
                            "Melodye • tmpEventFlagS[36] bits 4–7"
                        ),
                        Space::with_width(Length::Fill),
                        container(
                            text(format!("{snd_count} / 4"))
                                .size(11)
                                .color(theme::ACCENT_CYAN),
                        )
                        .padding([3, 8])
                        .style(theme::badge_style(theme::ACCENT_CYAN)),
                        button(text("Unlock All 4").size(11).color(theme::TEXT_PRIMARY))
                            .padding([4, 10])
                            .style(theme::secondary_button_style)
                            .on_press(Message::UnlockAllSoundSets),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    snd_checks,
                ]
                .spacing(10)
                .width(Length::FillPortion(1)),
            ]
            .spacing(20),
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(14)
    .style(theme::card_style);

    let mut books_row = row![].spacing(14);
    for bit in 0..8 {
        let checked = (tosyokan & (1 << bit)) != 0;
        books_row = books_row.push(
            checkbox(format!("Vol. {}", bit + 1), checked)
                .on_toggle(move |val| Message::ToggleOldBook(bit, val))
                .size(16)
                .text_size(13),
        );
    }

    let books_card = container(
        column![
            row![
                staff_header(
                    portraits,
                    93,
                    "Library Old Books",
                    "Hugo • shiro_data.tosyokan"
                ),
                Space::with_width(Length::Fill),
                button(text("Unlock All 8").size(12).color(theme::TEXT_PRIMARY))
                    .padding([5, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::UnlockAllOldBooks),
            ]
            .align_y(Alignment::Center),
            books_row,
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(14)
    .style(theme::card_style);

    let paint_names = [
        "Red", "Blue", "Yellow", "White", "Black", "Green", "Pink", "Complete (Bit 7)",
    ];
    let mut painted_row = row![].spacing(12);
    let mut turned_row = row![].spacing(12);
    for bit in 0..8 {
        let p_checked = (hekiga_painted & (1 << bit)) != 0;
        let t_checked = (hekiga_turned & (1 << bit)) != 0;
        painted_row = painted_row.push(
            checkbox(paint_names[bit], p_checked)
                .on_toggle(move |val| Message::ToggleHekigaBit(0, bit, val))
                .size(15)
                .text_size(12),
        );
        turned_row = turned_row.push(
            checkbox(paint_names[bit], t_checked)
                .on_toggle(move |val| Message::ToggleHekigaBit(1, bit, val))
                .size(15)
                .text_size(12),
        );
    }

    let mural_card = container(
        column![
            row![
                staff_header(
                    portraits,
                    94,
                    "Ivanov's Mural & Paints",
                    "Ivanov • shiro_data.hekiga"
                ),
                Space::with_width(Length::Fill),
                button(text("Complete Mural").size(12).color(theme::TEXT_PRIMARY))
                    .padding([5, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::CompleteMural),
            ]
            .align_y(Alignment::Center),
            text("Painted Bits (hekiga[0])").size(12).color(theme::TEXT_MUTED),
            painted_row,
            text("Turned In Bits (hekiga[1])").size(12).color(theme::TEXT_MUTED),
            turned_row,
        ]
        .spacing(8),
    )
    .width(Length::Fill)
    .padding(14)
    .style(theme::card_style);

    let mut urn_rows = column![].spacing(8);
    for r_idx in 0..2 {
        let mut r = row![].spacing(10);
        for c_idx in 0..3 {
            let slot = r_idx * 3 + c_idx;
            let val = doc.furo(slot);
            r = r.push(
                column![
                    text(format!("Pedestal {}", slot + 1))
                        .size(11)
                        .color(theme::TEXT_MUTED),
                    pick_list(
                        BATH_URN_OPTIONS,
                        Some(find_option(BATH_URN_OPTIONS, val)),
                        move |opt: NamedOption| Message::SetFuroSlot(slot, opt.id)
                    )
                    .width(Length::Fill)
                    .padding([6, 8])
                    .text_size(12)
                    .style(theme::pick_list_style)
                    .menu_style(theme::pick_list_menu_style),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
            );
        }
        urn_rows = urn_rows.push(r);
    }

    let wall_row = row![
        column![
            text("Wall Painting 1 (Slot 7)")
                .size(11)
                .color(theme::TEXT_MUTED),
            pick_list(
                BATH_PAINTING_OPTIONS,
                Some(find_option(BATH_PAINTING_OPTIONS, doc.furo(6))),
                |opt: NamedOption| Message::SetFuroSlot(6, opt.id)
            )
            .width(Length::Fill)
            .padding([6, 8])
            .text_size(12)
            .style(theme::pick_list_style)
            .menu_style(theme::pick_list_menu_style),
        ]
        .spacing(4)
        .width(Length::FillPortion(1)),
        column![
            text("Wall Painting 2 (Slot 8)")
                .size(11)
                .color(theme::TEXT_MUTED),
            pick_list(
                BATH_PAINTING_OPTIONS,
                Some(find_option(BATH_PAINTING_OPTIONS, doc.furo(7))),
                |opt: NamedOption| Message::SetFuroSlot(7, opt.id)
            )
            .width(Length::Fill)
            .padding([6, 8])
            .text_size(12)
            .style(theme::pick_list_style)
            .menu_style(theme::pick_list_menu_style),
        ]
        .spacing(4)
        .width(Length::FillPortion(1)),
    ]
    .spacing(10);

    let bath_card = container(
        column![
            staff_header(
                portraits,
                95,
                "Bathhouse Decor",
                "Sansuke • shiro_data.furo[8]"
            ),
            row![
                staff_header(
                    portraits,
                    95,
                    "Bathhouse & Castle Level",
                    "Sansuke • shiro_data.level & shiro_data.furo[8]"
                ),
                Space::with_width(Length::Fill),
                container(
                    text(format!("Lv. {castle_lv}"))
                        .size(11)
                        .color(theme::ACCENT_CYAN),
                )
                .padding([3, 9])
                .style(theme::badge_style(theme::ACCENT_CYAN)),
            ]
            .align_y(Alignment::Center),
            column![
                text("Bathhouse / Castle Level (shiro_data.level)")
                    .size(11)
                    .color(theme::TEXT_MUTED),
                pick_list(
                    CASTLE_LEVELS,
                    Some(find_option(CASTLE_LEVELS, castle_lv)),
                    |opt: NamedOption| Message::SetCastleLevel(opt.id)
                )
                .width(Length::Fixed(300.0))
                .padding([7, 10])
                .text_size(13)
                .style(theme::pick_list_style)
                .menu_style(theme::pick_list_menu_style),
            ]
            .spacing(4),
            urn_rows,
            wall_row,
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(14)
    .style(theme::card_style);

    scrollable(
        column![
            text("Castle HQ & Collectibles")
                .font(theme::FONT_BOLD)
                .size(20)
                .color(theme::TEXT_PRIMARY),
            bath_card,
            ui_sets_card,
            books_card,
            mural_card,
        ]
        .spacing(12),
    )
    .height(Length::Fill)
    .style(theme::scrollable_style)
    .into()
}
