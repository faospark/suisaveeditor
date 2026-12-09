use iced::widget::{
    button, checkbox, column, container, horizontal_rule, pick_list, row, scrollable, text,
    Space,
};
use iced::{Alignment, Element, Length};

use crate::data::{
    find_option, NamedOption, BATH_PAINTING_OPTIONS, BATH_URN_OPTIONS,
};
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

const WINDOW_SETS: &[NamedOption] = &[
    NamedOption { id: 0, label: "0: Default" },
    NamedOption { id: 1, label: "1: Window Set 1" },
    NamedOption { id: 2, label: "2: Window Set 2" },
    NamedOption { id: 3, label: "3: Window Set 3" },
    NamedOption { id: 4, label: "4: Window Set 4" },
    NamedOption { id: 5, label: "5: Window Set 5" },
];

const SOUND_SETS: &[NamedOption] = &[
    NamedOption { id: 0, label: "0: Default" },
    NamedOption { id: 1, label: "1: Sound Set 1" },
    NamedOption { id: 2, label: "2: Sound Set 2" },
    NamedOption { id: 3, label: "3: Sound Set 3" },
    NamedOption { id: 4, label: "4: Sound Set 4" },
    NamedOption { id: 5, label: "5: Sound Set 5" },
];

pub fn view<'a>(doc: &'a SaveDocument) -> Element<'a, Message> {
    let castle_lv = doc.castle_level();
    let tosyokan = doc.tosyokan();
    let hekiga_painted = doc.hekiga(0);
    let hekiga_turned = doc.hekiga(1);
    let win_set = doc.window_set();
    let snd_set = doc.sound_set();

    let castle_card = container(
        column![
            text("Castle & Bathhouse Level (shiro_data.level)")
                .font(theme::FONT_BOLD)
                .size(16)
                .color(theme::TEXT_PRIMARY),
            row![
                pick_list(
                    CASTLE_LEVELS,
                    Some(find_option(CASTLE_LEVELS, castle_lv)),
                    |opt: NamedOption| Message::SetCastleLevel(opt.id)
                )
                .width(Length::Fixed(280.0))
                .padding([7, 10])
                .text_size(13)
                .style(theme::pick_list_style)
                .menu_style(theme::pick_list_menu_style),
                Space::with_width(Length::Fill),
                text("Window Set:")
                    .size(12)
                    .color(theme::TEXT_MUTED),
                pick_list(
                    WINDOW_SETS,
                    Some(find_option(WINDOW_SETS, win_set)),
                    |opt: NamedOption| Message::SetWindowSet(opt.id)
                )
                .padding([7, 10])
                .text_size(12)
                .style(theme::pick_list_style)
                .menu_style(theme::pick_list_menu_style),
                text("Sound Set:")
                    .size(12)
                    .color(theme::TEXT_MUTED),
                pick_list(
                    SOUND_SETS,
                    Some(find_option(SOUND_SETS, snd_set)),
                    |opt: NamedOption| Message::SetSoundSet(opt.id)
                )
                .padding([7, 10])
                .text_size(12)
                .style(theme::pick_list_style)
                .menu_style(theme::pick_list_menu_style),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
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
                text("Library Old Books (shiro_data.tosyokan)")
                    .font(theme::FONT_BOLD)
                    .size(16)
                    .color(theme::TEXT_PRIMARY),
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
                text("Ivan's Mural & Paints (shiro_data.hekiga)")
                    .font(theme::FONT_BOLD)
                    .size(16)
                    .color(theme::TEXT_PRIMARY),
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
            text("Bathhouse Decor (shiro_data.furo[8])")
                .font(theme::FONT_BOLD)
                .size(16)
                .color(theme::TEXT_PRIMARY),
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
            horizontal_rule(1),
            castle_card,
            books_card,
            mural_card,
            bath_card,
        ]
        .spacing(12),
    )
    .height(Length::Fill)
    .style(theme::scrollable_style)
    .into()
}
