use iced::widget::{
    button, checkbox, column, container, image, pick_list, row, scrollable, text, Space,
};
use iced::{Alignment, Element, Length};

use crate::data::{
    bath_painting_options, bath_urn_options, find_option, item_name, NamedOption,
};
use crate::gamedata::PortraitCache;
use crate::i18n;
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

    let win_locs = [
        (95, "Secret Factory (Chest)"),
        (96, "Scarleticia Castle (Chest)"),
        (97, "Dragon Knight's Fortress (Chest)"),
        (98, "Shasarazade (Sunshine King drop)"),
    ];
    let mut win_grid = column![].spacing(6);
    for chunk_idx in 0..2 {
        let mut r = row![].spacing(8);
        for sub in 0..2 {
            let bit = chunk_idx * 2 + sub;
            let (item_id, loc) = win_locs[bit];
            let checked = (win_mask & (1 << bit)) != 0;
            r = r.push(
                container(
                    column![
                        checkbox(item_name(item_id), checked)
                            .on_toggle(move |val| Message::ToggleWindowSetBit(bit, val))
                            .size(15)
                            .text_size(12),
                        text(loc).size(10).color(theme::TEXT_MUTED),
                    ]
                    .spacing(3),
                )
                .padding([7, 10])
                .width(Length::FillPortion(1))
                .style(theme::empty_slot_card_style),
            );
        }
        win_grid = win_grid.push(r);
    }

    let snd_locs = [
        (91, "Voices", "Soniere Prison (Chest)"),
        (92, "Animals", "Neclord's Castle (Chest)"),
        (93, "Instruments", "Seek Valley (Chest)"),
        (94, "Drums", "Shasarazade (Siren drop)"),
    ];
    let mut snd_grid = column![].spacing(6);
    for chunk_idx in 0..2 {
        let mut r = row![].spacing(8);
        for sub in 0..2 {
            let bit = chunk_idx * 2 + sub;
            let (item_id, kind, loc) = snd_locs[bit];
            let checked = (snd_mask & (1 << bit)) != 0;
            r = r.push(
                container(
                    column![
                        checkbox(format!("{} ({kind})", item_name(item_id)), checked)
                            .on_toggle(move |val| Message::ToggleSoundSetBit(bit, val))
                            .size(15)
                            .text_size(12),
                        text(loc).size(10).color(theme::TEXT_MUTED),
                    ]
                    .spacing(3),
                )
                .padding([7, 10])
                .width(Length::FillPortion(1))
                .style(theme::empty_slot_card_style),
            );
        }
        snd_grid = snd_grid.push(r);
    }

    let ui_sets_card = container(
        column![
            row![
                column![
                    row![
                        staff_header(
                            portraits,
                            87,
                            i18n::tr("window_sets_title"),
                            "Window (Warriors' Village) • Default style built-in; 4 bonus sets"
                        ),
                        Space::with_width(Length::Fill),
                        container(
                            text(format!("{win_count} / 4"))
                                .size(11)
                                .color(theme::ACCENT_GOLD),
                        )
                        .padding([3, 8])
                        .style(theme::badge_style(theme::ACCENT_GOLD)),
                        button(text(i18n::tr("unlock_all_4")).size(11).color(theme::TEXT_PRIMARY))
                            .padding([4, 10])
                            .style(theme::secondary_button_style)
                            .on_press(Message::UnlockAllWindowSets),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    win_grid,
                ]
                .spacing(10)
                .width(Length::FillPortion(1)),
                column![
                    row![
                        staff_header(
                            portraits,
                            86,
                            i18n::tr("sound_sets_title"),
                            "Melodye (Kirov) • Default sound built-in; 4 bonus sets"
                        ),
                        Space::with_width(Length::Fill),
                        container(
                            text(format!("{snd_count} / 4"))
                                .size(11)
                                .color(theme::ACCENT_CYAN),
                        )
                        .padding([3, 8])
                        .style(theme::badge_style(theme::ACCENT_CYAN)),
                        button(text(i18n::tr("unlock_all_4")).size(11).color(theme::TEXT_PRIMARY))
                            .padding([4, 10])
                            .style(theme::secondary_button_style)
                            .on_press(Message::UnlockAllSoundSets),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    snd_grid,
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

    let book_locs = [
        (106, "Pannu Yakuta Castle (Chest)"),
        (107, "Qlon Caves / Cave of the Past (Chest)"),
        (108, "Qlon Temple (Bookshelf)"),
        (109, "Dragon Knight's Fortress (Bookshelf)"),
        (110, "Dragon's Den (Chest)"),
        (111, "Soniere Prison (Chest)"),
        (112, "Northern Checkpoint (Chest)"),
        (113, "Kalekka (Chest)"),
    ];
    let mut books_grid = column![].spacing(6);
    for row_idx in 0..2 {
        let mut r = row![].spacing(8);
        for col_idx in 0..4 {
            let bit = row_idx * 4 + col_idx;
            let (item_id, loc) = book_locs[bit];
            let checked = (tosyokan & (1 << bit)) != 0;
            r = r.push(
                container(
                    column![
                        checkbox(item_name(item_id), checked)
                            .on_toggle(move |val| Message::ToggleOldBook(bit, val))
                            .size(15)
                            .text_size(12),
                        text(loc).size(10).color(theme::TEXT_MUTED),
                    ]
                    .spacing(3),
                )
                .padding([7, 10])
                .width(Length::FillPortion(1))
                .style(theme::empty_slot_card_style),
            );
        }
        books_grid = books_grid.push(r);
    }

    let books_card = container(
        column![
            row![
                staff_header(
                    portraits,
                    93,
                    i18n::tr("old_books_title"),
                    "Hugo (Qlon Temple) • shiro_data.tosyokan"
                ),
                Space::with_width(Length::Fill),
                button(text(i18n::tr("unlock_all_8")).size(12).color(theme::TEXT_PRIMARY))
                    .padding([5, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::UnlockAllOldBooks),
            ]
            .align_y(Alignment::Center),
            books_grid,
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(14)
    .style(theme::card_style);

    let paint_defs: [(Option<i64>, &str, &str); 8] = [
        (Some(99), "Red", "Scarleticia Castle (Chest)"),
        (Some(100), "Blue", "Rikon Item Shop"),
        (Some(101), "Yellow", "Teien Item Shop"),
        (Some(102), "Green", "Neclord's Castle (Chest)"),
        (Some(103), "White", "Lepant's Mansion, Kouan (Chest)"),
        (Some(104), "Black", "Liukan's Hermitage (Chest)"),
        (Some(105), "Pink", "Moravia Castle (Chest)"),
        (None, "Complete (Bit 7)", "All 7 paints finished"),
    ];
    let mut paints_grid = column![].spacing(6);
    for row_idx in 0..2 {
        let mut r = row![].spacing(8);
        for col_idx in 0..4 {
            let bit = row_idx * 4 + col_idx;
            let (item_id_opt, fallback, loc) = paint_defs[bit];
            let label = item_id_opt.map(item_name).unwrap_or(fallback);
            let p_checked = (hekiga_painted & (1 << bit)) != 0;
            let t_checked = (hekiga_turned & (1 << bit)) != 0;
            r = r.push(
                container(
                    column![
                        text(label).size(12).color(theme::TEXT_PRIMARY),
                        text(loc).size(10).color(theme::TEXT_MUTED),
                        row![
                            checkbox("Turned In", t_checked)
                                .on_toggle(move |val| Message::ToggleHekigaBit(1, bit, val))
                                .size(14)
                                .text_size(11),
                            checkbox("Painted", p_checked)
                                .on_toggle(move |val| Message::ToggleHekigaBit(0, bit, val))
                                .size(14)
                                .text_size(11),
                        ]
                        .spacing(10),
                    ]
                    .spacing(4),
                )
                .padding([7, 10])
                .width(Length::FillPortion(1))
                .style(theme::empty_slot_card_style),
            );
        }
        paints_grid = paints_grid.push(r);
    }

    let mural_card = container(
        column![
            row![
                staff_header(
                    portraits,
                    94,
                    i18n::tr("mural_title"),
                    "Ivanov (Scarleticia Castle) • shiro_data.hekiga[0..1]"
                ),
                Space::with_width(Length::Fill),
                button(text(i18n::tr("complete_mural")).size(12).color(theme::TEXT_PRIMARY))
                    .padding([5, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::CompleteMural),
            ]
            .align_y(Alignment::Center),
            paints_grid,
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(14)
    .style(theme::card_style);

    let mut urn_rows = column![].spacing(8);
    for r_idx in 0..2 {
        let mut r = row![].spacing(10);
        let urn_opts = bath_urn_options();
        for c_idx in 0..3 {
            let slot = r_idx * 3 + c_idx;
            let val = doc.furo(slot);
            r = r.push(
                column![
                    text(format!("Pedestal {}", slot + 1))
                        .size(11)
                        .color(theme::TEXT_MUTED),
                    pick_list(
                        urn_opts.clone(),
                        Some(find_option(&urn_opts, val)),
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

    let painting_opts = bath_painting_options();
    let wall_row = row![
        column![
            text(i18n::tr("wall_painting_1"))
                .size(11)
                .color(theme::TEXT_MUTED),
            pick_list(
                painting_opts.clone(),
                Some(find_option(&painting_opts, doc.furo(6))),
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
            text(i18n::tr("wall_painting_2"))
                .size(11)
                .color(theme::TEXT_MUTED),
            pick_list(
                painting_opts.clone(),
                Some(find_option(&painting_opts, doc.furo(7))),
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
                text(i18n::tr("castle_level"))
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
            text(i18n::tr("castle_header"))
                .font(theme::FONT_BOLD)
                .size(20)
                .color(theme::TEXT_PRIMARY),
            bath_card,
            ui_sets_card,
            books_card,
            mural_card,
        ]
        .spacing(12)
        .padding(24),
    )
    .height(Length::Fill)
    .style(theme::scrollable_style)
    .into()
}
