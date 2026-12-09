use iced::widget::{
    button, column, container, horizontal_rule, image, pick_list, row, scrollable, text,
    text_input, Space,
};
use iced::{Alignment, Element, Length};

use crate::data::character_name;
use crate::gamedata::{PortraitCache, RecruitStatus};
use crate::save_file::SaveDocument;
use crate::Message;
use suisave_core::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StarsFilter {
    All,
    Recruited,
    NotRecruited,
    Away,
    Dead,
}

impl StarsFilter {
    pub const ALL: [StarsFilter; 5] = [
        StarsFilter::All,
        StarsFilter::Recruited,
        StarsFilter::NotRecruited,
        StarsFilter::Away,
        StarsFilter::Dead,
    ];
}

impl std::fmt::Display for StarsFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StarsFilter::All => write!(f, "All"),
            StarsFilter::Recruited => write!(f, "Recruited (9)"),
            StarsFilter::NotRecruited => write!(f, "Not Recruited (0)"),
            StarsFilter::Away => write!(f, "Away (8)"),
            StarsFilter::Dead => write!(f, "Dead (10)"),
        }
    }
}

pub fn view<'a>(
    doc: &'a SaveDocument,
    portraits: &'a PortraitCache,
    search: &'a str,
    filter: StarsFilter,
) -> Element<'a, Message> {
    let total = doc.member_flag_len().min(110);
    let recruited = doc.recruited_star_count();

    let header = row![
        column![
            text("108 Stars & Recruitment (member_flag)")
                .font(theme::FONT_BOLD)
                .size(20)
                .color(theme::TEXT_PRIMARY),
            text(format!(
                "Recruited: {recruited} / 108  (Includes Ted & Odessa; always uses 9 = Recruited & Alive)"
            ))
            .size(12)
            .color(theme::ACCENT_CYAN),
        ]
        .spacing(4),
        Space::with_width(Length::Fill),
        button(
            text("Recruit All Missing (0 -> 9)")
                .size(12)
                .color(theme::TEXT_PRIMARY),
        )
        .padding([7, 14])
        .style(theme::secondary_button_style)
        .on_press(Message::RecruitAllMissingStars),
    ]
    .align_y(Alignment::Center);

    let controls = row![
        text_input("Search character name or ID...", search)
            .on_input(Message::StarsSearchChanged)
            .padding([7, 10])
            .size(13)
            .style(theme::input_style)
            .width(Length::FillPortion(2)),
        pick_list(StarsFilter::ALL.as_slice(), Some(filter), Message::StarsFilterChanged)
            .padding([7, 10])
            .text_size(13)
            .style(theme::pick_list_style)
            .menu_style(theme::pick_list_menu_style),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let q = search.trim().to_lowercase();
    let mut rows_col = column![].spacing(6);

    for cid in 0..total {
        let name = character_name(cid as i64);
        let flag = doc.member_flag(cid);
        let status = RecruitStatus::from_flag(flag);

        let matches_filter = match filter {
            StarsFilter::All => true,
            StarsFilter::Recruited => status == RecruitStatus::Recruited,
            StarsFilter::NotRecruited => status == RecruitStatus::NotRecruited,
            StarsFilter::Away => status == RecruitStatus::Away,
            StarsFilter::Dead => status == RecruitStatus::Dead,
        };
        if !matches_filter {
            continue;
        }
        if !q.is_empty()
            && !name.to_lowercase().contains(&q)
            && !cid.to_string().contains(&q)
        {
            continue;
        }

        let portrait_elem: Element<'a, Message> = if let Some(handle) = portraits.get(cid as i64) {
            image(handle)
                .width(Length::Fixed(42.0))
                .height(Length::Fixed(42.0))
                .into()
        } else {
            container(text(format!("{cid}")).size(11).color(theme::TEXT_MUTED))
                .width(Length::Fixed(42.0))
                .height(Length::Fixed(42.0))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .style(theme::badge_style(theme::border_subtle()))
                .into()
        };

        let status_color = match status {
            RecruitStatus::Recruited => theme::ACCENT_GREEN,
            RecruitStatus::Away => theme::ACCENT_GOLD,
            RecruitStatus::Dead => theme::ACCENT_RED,
            RecruitStatus::NotRecruited => theme::TEXT_MUTED,
            RecruitStatus::Custom(_) => theme::ACCENT_CYAN,
        };

        let card = container(
            row![
                portrait_elem,
                column![
                    text(name)
                        .font(theme::FONT_BOLD)
                        .size(14)
                        .color(theme::TEXT_PRIMARY),
                    text(format!("ID #{cid:03} • Raw flag: {flag}"))
                        .size(11)
                        .color(status_color),
                ]
                .spacing(2),
                Space::with_width(Length::Fill),
                pick_list(
                    RecruitStatus::STANDARD_OPTIONS,
                    Some(status),
                    move |next: RecruitStatus| Message::SetMemberFlag(cid, next.to_flag())
                )
                .width(Length::Fixed(210.0))
                .padding([6, 10])
                .text_size(12)
                .style(theme::pick_list_style)
                .menu_style(theme::pick_list_menu_style),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 12])
        .style(theme::card_style);

        rows_col = rows_col.push(card);
    }

    column![
        header,
        controls,
        horizontal_rule(1),
        scrollable(rows_col)
            .height(Length::Fill)
            .style(theme::scrollable_style),
    ]
    .spacing(10)
    .into()
}
