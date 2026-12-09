use iced::widget::{
    button, column, container, horizontal_rule, mouse_area, row, scrollable, text, text_input,
    Space,
};
use iced::{Alignment, Element, Length};

use crate::data::{item_category, items_in_category, ItemCategory};
use crate::i18n;
use crate::Message;
use suisave_core::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalTarget {
    CombatantItem { pb_idx: usize, slot: usize },
    PartyKeyItem { slot: usize },
    WarehouseItem,
    WarehouseSwap { old_item_id: usize },
}

#[derive(Debug, Clone)]
pub struct ItemModalState {
    pub target: ModalTarget,
    pub title: String,
    pub category: Option<ItemCategory>, // None = All
    pub search: String,
}

pub fn view<'a>(modal: &'a ItemModalState) -> Element<'a, Message> {
    let q = modal.search.trim().to_lowercase();

    let mut cat_tabs_row1 = row![
        button(theme::active_text(i18n::tr("all"), 12.0, modal.category.is_none()))
            .padding([6, 10])
            .style(theme::nav_button_style(modal.category.is_none()))
            .on_press(Message::SetModalCategory(None)),
    ]
    .spacing(5);

    let mut cat_tabs_row2 = row![].spacing(5);

    let filter_cats: Vec<ItemCategory> = ItemCategory::ALL
        .iter()
        .copied()
        .filter(|&c| c != ItemCategory::All)
        .collect();

    for (idx, cat) in filter_cats.iter().copied().enumerate() {
        let active = modal.category == Some(cat);
        let btn = button(theme::active_text(cat.label(), 12.0, active))
            .padding([6, 9])
            .style(theme::category_tab_style(active, cat.color()))
            .on_press(Message::SetModalCategory(Some(cat)));
        if idx < 5 {
            cat_tabs_row1 = cat_tabs_row1.push(btn);
        } else {
            cat_tabs_row2 = cat_tabs_row2.push(btn);
        }
    }

    let scan_cat = modal.category.unwrap_or(ItemCategory::All);
    let mut matches = Vec::new();
    for opt in items_in_category(scan_cat) {
        if !q.is_empty()
            && !opt.label.to_lowercase().contains(&q)
            && !opt.id.to_string().contains(&q)
        {
            continue;
        }
        let cat = item_category(opt.id);
        matches.push((cat, opt.id, opt.label));
    }

    let target = modal.target;
    let slot_num = match target {
        ModalTarget::CombatantItem { slot, .. } => Some(slot + 1),
        ModalTarget::PartyKeyItem { slot } => Some(slot + 1),
        ModalTarget::WarehouseItem | ModalTarget::WarehouseSwap { .. } => None,
    };

    let mut list = column![].spacing(6);
    for (cat, item_id, name) in matches.iter().copied() {
        let cat_color = cat.color();
        let default_data = cat.default_data();

        let item_btn = button(
            row![
                text(format!("#{:03}", item_id))
                    .size(12)
                    .color(theme::ACCENT_GOLD)
                    .width(Length::Fixed(48.0)),
                text(name)
                    .size(13)
                    .color(theme::TEXT_PRIMARY)
                    .width(Length::Fill),
                container(text(cat.label()).size(10).color(cat_color))
                    .padding([2, 8])
                    .style(theme::badge_style(cat_color)),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 12])
        .style(theme::secondary_button_style)
        .on_press(Message::ApplyModalItem(target, item_id, default_data));

        list = list.push(item_btn);
    }

    if matches.is_empty() {
        list = list.push(
            container(
                text(i18n::tr("no_items_match"))
                    .size(13)
                    .color(theme::TEXT_MUTED),
            )
            .padding(24)
            .center_x(Length::Fill),
        );
    }

    let dialog = container(
        column![
            row![
                column![
                    text(&modal.title).size(18).color(theme::ACCENT_GOLD),
                    text(match slot_num {
                        Some(n) => format!("Slot #{n} • {} item(s)", matches.len()),
                        None => format!("{} item(s)", matches.len()),
                    })
                        .size(12)
                        .color(theme::TEXT_MUTED),
                ]
                .spacing(2),
                Space::with_width(Length::Fill),
                button(text(i18n::tr("close")).size(12).color(theme::TEXT_PRIMARY))
                    .padding([6, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::CloseItemModal),
            ]
            .align_y(Alignment::Center),
            horizontal_rule(1),
            text_input(i18n::tr("search_items_placeholder"), &modal.search)
                .on_input(Message::SetModalSearch)
                .padding(9)
                .size(13)
                .style(theme::input_style),
            column![cat_tabs_row1, cat_tabs_row2].spacing(6),
            scrollable(list)
                .height(Length::Fixed(360.0))
                .style(theme::scrollable_style),
            horizontal_rule(1),
            row![
                button(text(i18n::tr("clear_slot_empty")).size(12).color(theme::TEXT_PRIMARY))
                    .padding([7, 14])
                    .style(theme::secondary_button_style)
                    .on_press(Message::ApplyModalItem(target, 0, 0)),
                Space::with_width(Length::Fill),
                button(text(i18n::tr("cancel")).size(12).color(theme::TEXT_PRIMARY))
                    .padding([7, 14])
                    .style(theme::secondary_button_style)
                    .on_press(Message::CloseItemModal),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(12),
    )
    .padding(20)
    .width(Length::Fixed(760.0))
    .style(theme::modal_card_style);

    let modal_layer = container(mouse_area(dialog).on_press(Message::Noop))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(theme::modal_backdrop_style);

    mouse_area(modal_layer)
        .on_press(Message::CloseItemModal)
        .into()
}
