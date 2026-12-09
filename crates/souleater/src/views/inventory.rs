use iced::widget::{
    button, column, container, horizontal_rule, pick_list, row, scrollable, text, text_input,
    Space,
};
use iced::{Alignment, Element, Length};

use crate::data::{
    all_item_options, find_option, item_category, item_name, ItemCategory, NamedOption,
};
use crate::save_file::SaveDocument;
use crate::Message;
use suisave_core::theme;

pub fn view<'a>(
    doc: &'a SaveDocument,
    search: &'a str,
    category: Option<ItemCategory>,
) -> Element<'a, Message> {
    let key_items = doc.party_items();
    let all_items = all_item_options();

    let mut key_grid = column![
        row![
            text("Party Key Items (party_data.party_item[8], auto-syncs party_item_kazu)")
                .font(theme::FONT_BOLD)
                .size(16)
                .color(theme::TEXT_PRIMARY),
            Space::with_width(Length::Fill),
            text(format!(
                "Active: {}/8",
                key_items.iter().filter(|&&id| id > 0).count()
            ))
            .size(12)
            .color(theme::ACCENT_CYAN),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(8);

    for r_idx in 0..2 {
        let mut r = row![].spacing(10);
        for c_idx in 0..4 {
            let slot = r_idx * 4 + c_idx;
            let item_id = key_items[slot];
            let sel = find_option(&all_items, item_id);

            r = r.push(
                column![
                    text(format!("Slot {}", slot + 1))
                        .size(11)
                        .color(theme::TEXT_MUTED),
                    pick_list(all_items.clone(), Some(sel), move |opt: NamedOption| {
                        Message::SetPartyKeyItem(slot, opt.id)
                    })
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
        key_grid = key_grid.push(r);
    }

    let key_card = container(key_grid)
        .width(Length::Fill)
        .padding(14)
        .style(theme::card_style);

    let mut cat_options: Vec<&'static str> = vec!["All Categories"];
    for c in ItemCategory::ALL {
        cat_options.push(c.label());
    }
    let current_cat = category.map(|c| c.label()).unwrap_or("All Categories");

    let warehouse_controls = row![
        text("Rock's Warehouse (azukari_kantei)")
            .font(theme::FONT_BOLD)
            .size(16)
            .color(theme::TEXT_PRIMARY),
        Space::with_width(Length::Fill),
        text_input("Search item name or ID...", search)
            .on_input(Message::WarehouseSearchChanged)
            .width(Length::Fixed(240.0))
            .padding([6, 10])
            .size(12)
            .style(theme::input_style),
        pick_list(cat_options, Some(current_cat), |choice| {
            let picked = ItemCategory::ALL
                .iter()
                .copied()
                .find(|c| c.label() == choice);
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
    let max_id = doc.warehouse_len().min(180);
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

        rows_col = rows_col.push(
            container(
                row![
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
                    text("Normal:").size(12).color(theme::TEXT_MUTED),
                    text_input("0", &normal_qty.to_string())
                        .on_input(move |v| {
                            let next = v.trim().parse::<i64>().unwrap_or(0);
                            Message::SetWarehouseEntry(item_id, next, unappraised_qty)
                        })
                        .width(Length::Fixed(58.0))
                        .padding([5, 8])
                        .size(12)
                        .style(theme::input_style),
                    text("Unappraised (?):").size(12).color(theme::TEXT_MUTED),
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
                    button(text("Clear").size(11).color(theme::TEXT_PRIMARY))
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
        text("Key Items & Rock's Warehouse")
            .font(theme::FONT_BOLD)
            .size(20)
            .color(theme::TEXT_PRIMARY),
        horizontal_rule(1),
        key_card,
        warehouse_controls,
        scrollable(rows_col)
            .height(Length::Fill)
            .style(theme::scrollable_style),
    ]
    .spacing(10)
    .into()
}
