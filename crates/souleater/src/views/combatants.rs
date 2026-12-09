use iced::widget::{
    button, column, container, image, pick_list, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Length};

use crate::data::{
    character_name, find_option, item_category, item_name, ItemCategory, NamedOption,
    rune_options, SOUBI_SLOTS, WEAPON_ELEMENTS,
};
use crate::gamedata::{PortraitCache, STAT_LABELS};
use crate::i18n;
use crate::save_file::SaveDocument;
use crate::views::item_modal::ModalTarget;
use crate::Message;
use suisave_core::theme;

pub fn view<'a>(
    doc: &'a SaveDocument,
    portraits: &'a PortraitCache,
    selected_idx: usize,
    search: &'a str,
) -> Element<'a, Message> {
    let total = doc.player_base_len();
    let q = search.trim().to_lowercase();

    let mut list_col = column![].spacing(4);
    for idx in 0..total {
        let chara_no = doc.player_base_chara_no(idx);
        let name = character_name(chara_no);
        if !q.is_empty()
            && !name.to_lowercase().contains(&q)
            && !chara_no.to_string().contains(&q)
        {
            continue;
        }
        let lvl = doc.player_base_i64(idx, "level");
        let hp = doc.player_base_i64(idx, "hp");
        let max_hp = doc.player_base_i64(idx, "max_hp");
        let is_sel = idx == selected_idx;

        let thumb: Element<'a, Message> = if let Some(handle) = portraits.get(chara_no) {
            image(handle)
                .width(Length::Fixed(32.0))
                .height(Length::Fixed(32.0))
                .into()
        } else {
            container(text(format!("{chara_no}")).size(10).color(theme::TEXT_MUTED))
                .width(Length::Fixed(32.0))
                .height(Length::Fixed(32.0))
                .center_x(Length::Fixed(32.0))
                .center_y(Length::Fixed(32.0))
                .style(theme::badge_style(theme::border_subtle()))
                .into()
        };

        let btn = button(
            row![
                thumb,
                column![
                    text(name)
                        .font(theme::FONT_BOLD)
                        .size(13)
                        .color(if is_sel {
                            theme::current_accent().button_text_color()
                        } else {
                            theme::TEXT_PRIMARY
                        }),
                    text(format!("Lv.{lvl} • HP {hp}/{max_hp}"))
                        .size(11)
                        .color(if is_sel {
                            theme::current_accent().button_text_color()
                        } else {
                            theme::TEXT_MUTED
                        }),
                ]
                .spacing(1),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([6, 8])
        .style(if is_sel {
            theme::primary_button_style
        } else {
            theme::secondary_button_style
        })
        .on_press(Message::SelectCombatant(idx));

        list_col = list_col.push(btn);
    }

    let left_pane = container(
        column![
            text_input(i18n::tr("search_combatant_placeholder"), search)
                .on_input(Message::CombatantSearchChanged)
                .padding([7, 10])
                .size(13)
                .style(theme::input_style),
            scrollable(list_col.padding(iced::Padding { top: 0.0, right: 12.0, bottom: 0.0, left: 0.0 }))
                .height(Length::Fill)
                .style(theme::scrollable_style),
        ]
        .spacing(8),
    )
    .width(Length::Fixed(250.0))
    .height(Length::Fill)
    .padding(10)
    .style(theme::card_style);

    let right_pane: Element<'a, Message> = if selected_idx < total {
        let idx = selected_idx;
        let chara_no = doc.player_base_chara_no(idx);
        let name = character_name(chara_no);
        let level = doc.player_base_i64(idx, "level");
        let exp = doc.player_base_i64(idx, "exp");
        let hp = doc.player_base_i64(idx, "hp");
        let max_hp = doc.player_base_i64(idx, "max_hp");
        let w_lvl = doc.player_base_weapon_level(idx);
        let w_elem = doc.player_base_weapon_element(idx);
        let rune_id = doc.player_base_rune(idx);

        let portrait_elem: Element<'a, Message> = if let Some(handle) = portraits.get(chara_no) {
            image(handle)
                .width(Length::Fixed(64.0))
                .height(Length::Fixed(64.0))
                .into()
        } else {
            container(text(format!("{chara_no}")).size(14).color(theme::TEXT_MUTED))
                .width(Length::Fixed(64.0))
                .height(Length::Fixed(64.0))
                .center_x(Length::Fixed(64.0))
                .center_y(Length::Fixed(64.0))
                .style(theme::badge_style(theme::border_subtle()))
                .into()
        };

        let header_card = container(
            row![
                portrait_elem,
                column![
                    text(name)
                        .font(theme::FONT_BOLD)
                        .size(18)
                        .color(theme::TEXT_PRIMARY),
                    text(format!("player_base[{idx}] • CHARACTER_ID #{chara_no}"))
                        .size(12)
                        .color(theme::TEXT_MUTED),
                ]
                .spacing(4),
                Space::with_width(Length::Fill),
                button(text(i18n::tr("heal_hp")).size(12).color(theme::TEXT_PRIMARY))
                    .padding([6, 10])
                    .style(theme::secondary_button_style)
                    .on_press(Message::HealCombatant(idx)),
                button(text(i18n::tr("lv_99")).size(12).color(theme::TEXT_PRIMARY))
                    .padding([6, 10])
                    .style(theme::secondary_button_style)
                    .on_press(Message::SetCombatantI64(idx, "level", "99".to_string())),
                button(text(i18n::tr("max_stats")).size(12).color(theme::TEXT_PRIMARY))
                    .padding([6, 10])
                    .style(theme::secondary_button_style)
                    .on_press(Message::MaxCombatantStats(idx)),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(14)
        .style(theme::card_style);

        let vitals_card = container(
            column![
                text(i18n::tr("vitals_level"))
                    .font(theme::FONT_BOLD)
                    .size(15)
                    .color(theme::ACCENT_GOLD),
                row![
                    labeled_input(i18n::tr("level_label"), &level.to_string(), move |v| {
                        Message::SetCombatantI64(idx, "level", v)
                    }),
                    labeled_input(i18n::tr("exp_label"), &exp.to_string(), move |v| {
                        Message::SetCombatantI64(idx, "exp", v)
                    }),
                    labeled_input(i18n::tr("hp_label"), &hp.to_string(), move |v| {
                        Message::SetCombatantI64(idx, "hp", v)
                    }),
                    labeled_input(i18n::tr("max_hp_label"), &max_hp.to_string(), move |v| {
                        Message::SetCombatantI64(idx, "max_hp", v)
                    }),
                ]
                .spacing(10),
            ]
            .spacing(10),
        )
        .width(Length::Fill)
        .padding(14)
        .style(theme::card_style);

        let mut stats_row = row![].spacing(8);
        for (s_idx, label) in STAT_LABELS.iter().enumerate() {
            let val = doc.player_base_stat(idx, s_idx);
            stats_row = stats_row.push(labeled_input(label, &val.to_string(), move |v| {
                Message::SetCombatantStat(idx, s_idx, v)
            }));
        }

        let mut mp_row = row![].spacing(8);
        for mp_idx in 1..=4 {
            let val = doc.player_base_mp(idx, mp_idx);
            mp_row = mp_row.push(labeled_input(
                match mp_idx {
                    1 => "MP Lv1",
                    2 => "MP Lv2",
                    3 => "MP Lv3",
                    _ => "MP Lv4",
                },
                &val.to_string(),
                move |v| Message::SetCombatantMp(idx, mp_idx, v),
            ));
        }

        let stats_card = container(
            column![
                text(i18n::tr("attributes_mp"))
                    .font(theme::FONT_BOLD)
                    .size(15)
                    .color(theme::ACCENT_GOLD),
                stats_row,
                mp_row,
            ]
            .spacing(10),
        )
        .width(Length::Fill)
        .padding(14)
        .style(theme::card_style);

        let rune_opts = rune_options();
        let rune_sel = find_option(&rune_opts, rune_id);
        let elem_sel = find_option(WEAPON_ELEMENTS, w_elem);
        let piece_labels = ["Fire", "Water", "Wind", "Lightning", "Earth"];
        let mut pieces_row = row![].spacing(8);
        for p_idx in 1..=5 {
            let count = doc.player_base_rune_piece(idx, p_idx);
            pieces_row = pieces_row.push(labeled_input(
                piece_labels[p_idx - 1],
                &count.to_string(),
                move |v| Message::SetCombatantRunePiece(idx, p_idx, v),
            ));
        }

        let weapon_card = container(
            column![
                text(i18n::tr("weapon_rune_pieces"))
                    .font(theme::FONT_BOLD)
                    .size(15)
                    .color(theme::ACCENT_GOLD),
                row![
                    labeled_input(i18n::tr("weapon_lv"), &w_lvl.to_string(), move |v| {
                        Message::SetCombatantWeaponLevel(idx, v)
                    }),
                    column![
                        text(i18n::tr("active_element")).size(12).color(theme::TEXT_MUTED),
                        pick_list(WEAPON_ELEMENTS, Some(elem_sel), move |opt: NamedOption| {
                            Message::SetCombatantWeaponElement(idx, opt.id)
                        })
                        .width(Length::Fill)
                        .padding([6, 8])
                        .text_size(12)
                        .style(theme::pick_list_style)
                        .menu_style(theme::pick_list_menu_style),
                    ]
                    .spacing(4)
                    .width(Length::FillPortion(1)),
                    column![
                        text(i18n::tr("attached_rune")).size(12).color(theme::TEXT_MUTED),
                        pick_list(rune_opts, Some(rune_sel), move |opt: NamedOption| {
                            Message::SetCombatantRune(idx, opt.id)
                        })
                        .width(Length::Fill)
                        .padding([6, 8])
                        .text_size(12)
                        .style(theme::pick_list_style)
                        .menu_style(theme::pick_list_menu_style),
                    ]
                    .spacing(4)
                    .width(Length::FillPortion(1)),
                ]
                .spacing(10),
                text(i18n::tr("attached_rune_pieces"))
                    .size(12)
                    .color(theme::TEXT_MUTED),
                pieces_row,
            ]
            .spacing(10),
        )
        .width(Length::Fill)
        .padding(14)
        .style(theme::card_style);

        let mut items_col = column![
            row![
                text(i18n::tr("equipment_inventory"))
                    .font(theme::FONT_BOLD)
                    .size(15)
                    .color(theme::ACCENT_GOLD),
                Space::with_width(Length::Fill),
                text("Auto-syncs item_kazu • S1 uses soubi slot tags")
                    .size(11)
                    .color(theme::TEXT_MUTED),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(8);

        for slot in 0..9 {
            let (item_id, soubi, data_val) = doc.player_base_item(idx, slot);
            let is_empty = item_id <= 0;
            let cat = item_category(item_id);
            let cat_color = if is_empty {
                theme::TEXT_MUTED
            } else {
                cat.color()
            };
            let badge_txt = if is_empty { "EMPTY" } else { cat.short_badge() };
            let i_name = if is_empty {
                "Empty Slot".to_string()
            } else {
                format!("#{:03} {}", item_id, item_name(item_id))
            };
            let soubi_sel = find_option(SOUBI_SLOTS, soubi);
            let target = ModalTarget::CombatantItem { pb_idx: idx, slot };
            let modal_title = format!("{name} — Personal Slot #{}", slot + 1);
            let default_cat = if is_empty {
                Some(ItemCategory::Consumable)
            } else {
                Some(cat)
            };

            let is_equipped = !is_empty && soubi > 0 && soubi != 255;

            let mut item_row = row![
                text(format!("#{}", slot + 1))
                    .size(12)
                    .color(theme::ACCENT_GOLD)
                    .width(Length::Fixed(26.0)),
                container(text(badge_txt).size(10).color(cat_color))
                    .padding([2, 7])
                    .style(theme::badge_style(cat_color)),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            if is_equipped {
                item_row = item_row.push(
                    container(text("★ EQP").size(10).color(theme::ACCENT_GOLD))
                        .padding([2, 6])
                        .style(theme::badge_style(theme::ACCENT_GOLD)),
                );
            }

            item_row = item_row
                .push(
                    text(i_name)
                        .size(13)
                        .color(if is_empty {
                            theme::TEXT_MUTED
                        } else {
                            theme::TEXT_PRIMARY
                        })
                        .width(Length::Fill),
                )
                .push(
                    pick_list(SOUBI_SLOTS, Some(soubi_sel), move |opt: NamedOption| {
                        Message::SetCombatantItem(idx, slot, item_id, opt.id, data_val)
                    })
                    .width(Length::Fixed(148.0))
                    .padding([5, 8])
                    .text_size(11)
                    .style(theme::pick_list_style)
                    .menu_style(theme::pick_list_menu_style),
                )
                .push(text("Qty:").size(11).color(theme::TEXT_MUTED))
                .push(
                    text_input("0", &data_val.to_string())
                        .on_input(move |v| {
                            let parsed = v.trim().parse::<i64>().unwrap_or(0);
                            Message::SetCombatantItem(idx, slot, item_id, soubi, parsed)
                        })
                        .width(Length::Fixed(52.0))
                        .padding([5, 6])
                        .size(12)
                        .style(theme::input_style),
                )
                .push(
                    button(
                        text(if is_empty { "+ Select Item" } else { "Change..." })
                            .size(11)
                            .color(if is_empty {
                                theme::current_accent().button_text_color()
                            } else {
                                theme::TEXT_PRIMARY
                            }),
                    )
                    .padding([5, 10])
                    .style(if is_empty {
                        theme::primary_button_style
                    } else {
                        theme::secondary_button_style
                    })
                    .on_press(Message::OpenItemModal(target, modal_title, default_cat)),
                )
                .push(
                    button(text(i18n::tr("clear")).size(11).color(theme::TEXT_PRIMARY))
                        .padding([5, 9])
                        .style(theme::secondary_button_style)
                        .on_press(Message::ApplyModalItem(target, 0, 0)),
                );

            items_col = items_col.push(
                container(item_row)
                    .padding([7, 10])
                    .width(Length::Fill)
                    .style(if is_empty {
                        theme::empty_slot_card_style
                    } else {
                        theme::card_style
                    }),
            );
        }

        let items_card = container(items_col)
            .width(Length::Fill)
            .padding(14)
            .style(theme::card_style);

        scrollable(
            column![header_card, vitals_card, stats_card, weapon_card, items_card]
                .spacing(12)
                .padding(iced::Padding { top: 0.0, right: 14.0, bottom: 16.0, left: 0.0 }),
        )
        .height(Length::Fill)
        .style(theme::scrollable_style)
        .into()
    } else {
        container(
            text(i18n::tr("no_combatant_data"))
                .size(13)
                .color(theme::TEXT_MUTED),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
    };

    column![
        text(i18n::tr("combatants_header"))
            .font(theme::FONT_BOLD)
            .size(20)
            .color(theme::TEXT_PRIMARY),
        row![left_pane, right_pane].spacing(12).height(Length::Fill),
    ]
    .spacing(10)
    .padding(24)
    .into()
}

fn labeled_input<'a, F>(label: &'a str, value: &str, on_change: F) -> Element<'a, Message>
where
    F: Fn(String) -> Message + 'a,
{
    column![
        text(label).size(11).color(theme::TEXT_MUTED),
        text_input("0", value)
            .on_input(on_change)
            .padding([6, 8])
            .size(13)
            .style(theme::input_style),
    ]
    .spacing(4)
    .width(Length::FillPortion(1))
    .into()
}
