use iced::widget::{
    button, checkbox, column, container, pick_list, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Length};

use crate::data::{item_category, item_name, ItemCategory};
use crate::i18n;
use crate::save_file::SaveDocument;
use crate::views::item_modal::ModalTarget;
use crate::Message;
use suisave_core::theme;

pub fn view<'a>(
    doc: &'a SaveDocument,
    search: &'a str,
    category: Option<ItemCategory>,
    show_all: bool,
) -> Element<'a, Message> {
    let key_items = doc.party_items();

    let mut key_grid = column![
        row![
            text(i18n::tr("party_key_items"))
                .font(theme::FONT_BOLD)
                .size(16)
                .color(theme::ACCENT_GOLD),
            Space::with_width(Length::Fill),
            text(format!(
                "Active: {}/8 (auto-syncs party_item_kazu)",
                key_items.iter().filter(|&&id| id > 0).count()
            ))
            .size(12)
            .color(theme::ACCENT_CYAN),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(8);

    for r_idx in 0..4 {
        let mut r = row![].spacing(10);
        for c_idx in 0..2 {
            let slot = r_idx * 2 + c_idx;
            let item_id = key_items[slot];
            let is_empty = item_id <= 0;
            let cat = item_category(item_id);
            let cat_color = if is_empty {
                theme::TEXT_MUTED
            } else {
                cat.color()
            };
            let badge_txt = if is_empty { "EMPTY" } else { cat.short_badge() };
            let i_name = if is_empty {
                i18n::tr("empty_slot").to_string()
            } else {
                format!("#{:03} {}", item_id, item_name(item_id))
            };
            let target = ModalTarget::PartyKeyItem { slot };
            let modal_title = format!("Party Key Item — Slot #{}", slot + 1);

            r = r.push(
                container(
                    row![
                        text(format!("#{}", slot + 1))
                            .size(12)
                            .color(theme::ACCENT_GOLD)
                            .width(Length::Fixed(24.0)),
                        container(text(badge_txt).size(10).color(cat_color))
                            .padding([2, 6])
                            .style(theme::badge_style(cat_color)),
                        text(i_name)
                            .size(12)
                            .color(if is_empty {
                                theme::TEXT_MUTED
                            } else {
                                theme::TEXT_PRIMARY
                            })
                            .width(Length::Fill),
                        button(
                            text(if is_empty { i18n::tr("select") } else { i18n::tr("change") })
                                .size(11)
                                .color(if is_empty {
                                    theme::current_accent().button_text_color()
                                } else {
                                    theme::TEXT_PRIMARY
                                }),
                        )
                        .padding([5, 9])
                        .style(if is_empty {
                            theme::primary_button_style
                        } else {
                            theme::secondary_button_style
                        })
                        .on_press(Message::OpenItemModal(
                            target,
                            modal_title,
                            Some(ItemCategory::KeyItem),
                        )),
                        button(text(i18n::tr("clear")).size(11).color(theme::TEXT_PRIMARY))
                            .padding([5, 8])
                            .style(theme::secondary_button_style)
                            .on_press(Message::ApplyModalItem(target, 0, 0)),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .width(Length::FillPortion(1))
                .padding([7, 10])
                .style(if is_empty {
                    theme::empty_slot_card_style
                } else {
                    theme::card_style
                }),
            );
        }
        key_grid = key_grid.push(r);
    }

    let key_card = container(key_grid)
        .width(Length::Fill)
        .padding(14)
        .style(theme::card_style);

    let mut cat_options: Vec<&'static str> = vec!["All Categories"];
    for c in ItemCategory::ALL {
        if *c != ItemCategory::All {
            cat_options.push(c.label());
        }
    }
    let current_cat = category.map(|c| c.label()).unwrap_or("All Categories");

    let max_id = doc.warehouse_len().min(180);
    let mut stored_types = 0usize;
    let mut stored_qty = 0i64;
    for item_id in 1..max_id {
        let (n, u) = doc.warehouse_entry(item_id);
        if n > 0 || u > 0 {
            stored_types += 1;
            stored_qty += n + u;
        }
    }

    let warehouse_controls = row![
        column![
            text(i18n::tr("warehouse_title"))
                .font(theme::FONT_BOLD)
                .size(16)
                .color(theme::TEXT_PRIMARY),
            text(format!(
                "Stored: {stored_types} type(s) • {stored_qty} / 120 (20 pages)"
            ))
            .size(11)
            .color(if stored_qty > 120 {
                theme::ACCENT_GOLD
            } else {
                theme::ACCENT_CYAN
            }),
        ]
        .spacing(2),
        Space::with_width(Length::Fill),
        checkbox("Show Empty", show_all)
            .on_toggle(Message::WarehouseShowAllChanged)
            .size(15)
            .text_size(12),
        button(
            text(i18n::tr("add_item"))
                .size(12)
                .color(theme::current_accent().button_text_color()),
        )
        .padding([6, 12])
        .style(theme::primary_button_style)
        .on_press(Message::OpenItemModal(
            ModalTarget::WarehouseItem,
            "Add Item to Rock's Warehouse".to_string(),
            None,
        )),
        text_input(i18n::tr("search_items_placeholder"), search)
            .on_input(Message::WarehouseSearchChanged)
            .width(Length::Fixed(240.0))
            .padding([6, 10])
            .size(12)
            .style(theme::input_style),
        pick_list(cat_options, Some(current_cat), |choice| {
            let picked = ItemCategory::ALL
                .iter()
                .copied()
                .find(|c| *c != ItemCategory::All && c.label() == choice);
            Message::WarehouseCategoryChanged(picked)
        })
        .padding([6, 10])
        .text_size(12)
        .style(theme::pick_list_style)
        .menu_style(theme::pick_list_menu_style),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let q = search.trim().to_lowercase();
    let mut rows_col = column![].spacing(6);

    for item_id in 1..max_id {
        let name = item_name(item_id as i64);
        let cat = item_category(item_id as i64);
        if let Some(filter_cat) = category {
            if cat != filter_cat {
                continue;
            }
        }
        if !q.is_empty()
            && !name.to_lowercase().contains(&q)
            && !item_id.to_string().contains(&q)
        {
            continue;
        }

        let (normal_qty, unappraised_qty) = doc.warehouse_entry(item_id);
        if !show_all && q.is_empty() && normal_qty == 0 && unappraised_qty == 0 {
            continue;
        }
        let cat_color = cat.color();

        rows_col = rows_col.push(
            container(
                row![
                    container(text(cat.short_badge()).size(10).color(cat_color))
                        .padding([2, 7])
                        .style(theme::badge_style(cat_color)),
                    column![
                        text(name)
                            .font(theme::FONT_BOLD)
                            .size(13)
                            .color(if normal_qty > 0 || unappraised_qty > 0 {
                                theme::TEXT_PRIMARY
                            } else {
                                theme::TEXT_MUTED
                            }),
                        text(format!("ID #{item_id:03} • {}", cat.label()))
                            .size(11)
                            .color(theme::TEXT_MUTED),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    text(i18n::tr("normal_qty")).size(12).color(theme::TEXT_MUTED),
                    text_input("0", &normal_qty.to_string())
                        .on_input(move |v| {
                            let next = v.trim().parse::<i64>().unwrap_or(0);
                            Message::SetWarehouseEntry(item_id, next, unappraised_qty)
                        })
                        .width(Length::Fixed(58.0))
                        .padding([5, 8])
                        .size(12)
                        .style(theme::input_style),
                    text(i18n::tr("unappraised_qty")).size(12).color(theme::TEXT_MUTED),
                    text_input("0", &unappraised_qty.to_string())
                        .on_input(move |v| {
                            let next = v.trim().parse::<i64>().unwrap_or(0);
                            Message::SetWarehouseEntry(item_id, normal_qty, next)
                        })
                        .width(Length::Fixed(58.0))
                        .padding([5, 8])
                        .size(12)
                        .style(theme::input_style),
                    button(text("+1").size(11).color(theme::TEXT_PRIMARY))
                        .padding([5, 9])
                        .style(theme::secondary_button_style)
                        .on_press(Message::SetWarehouseEntry(
                            item_id,
                            (normal_qty + 1).min(99),
                            unappraised_qty
                        )),
                    button(text(i18n::tr("change")).size(11).color(theme::TEXT_PRIMARY))
                        .padding([5, 9])
                        .style(theme::secondary_button_style)
                        .on_press(Message::OpenItemModal(
                            ModalTarget::WarehouseSwap { old_item_id: item_id },
                            format!("Replace #{item_id:03} {name}"),
                            Some(cat),
                        )),
                    button(text(i18n::tr("clear")).size(11).color(theme::TEXT_PRIMARY))
                        .padding([5, 9])
                        .style(theme::secondary_button_style)
                        .on_press(Message::SetWarehouseEntry(item_id, 0, 0)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([7, 12])
            .style(theme::card_style),
        );
    }

    column![
        text(i18n::tr("inventory_header"))
            .font(theme::FONT_BOLD)
            .size(20)
            .color(theme::TEXT_PRIMARY),
        key_card,
        warehouse_controls,
        scrollable(rows_col.padding(iced::Padding { top: 0.0, right: 14.0, bottom: 0.0, left: 0.0 }))
            .height(Length::Fill)
            .style(theme::scrollable_style),
    ]
    .spacing(10)
    .padding(24)
    .into()
}
