use iced::widget::{
    button, column, container, image, pick_list, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Length};

use crate::data::character_name;
use crate::gamedata::{PortraitCache, RecruitStatus};
use crate::i18n;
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
            StarsFilter::All => write!(f, "{}", i18n::tr("all")),
            StarsFilter::Recruited => write!(f, "{}", i18n::tr("filter_recruited")),
            StarsFilter::NotRecruited => write!(f, "{}", i18n::tr("filter_not_recruited")),
            StarsFilter::Away => write!(f, "{}", i18n::tr("filter_away")),
            StarsFilter::Dead => write!(f, "{}", i18n::tr("filter_dead")),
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
    let q = search.trim().to_lowercase();

    let mut matching: Vec<(usize, i64)> = Vec::new();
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
        matching.push((cid, flag));
    }

    let header = row![
        column![
            text(i18n::tr("stars_header"))
                .font(theme::FONT_BOLD)
                .size(20)
                .color(theme::TEXT_PRIMARY),
            text(format!(
                "{} / {total} • {}: {recruited} / 108",
                matching.len(),
                i18n::tr("stars_label")
            ))
            .size(12)
            .color(theme::ACCENT_CYAN),
        ]
        .spacing(4),
        Space::with_width(Length::Fill),
        button(
            text(i18n::tr("recruit_all_missing"))
                .size(12)
                .color(theme::TEXT_PRIMARY),
        )
        .padding([7, 14])
        .style(theme::secondary_button_style)
        .on_press(Message::RecruitAllMissingStars),
    ]
    .align_y(Alignment::Center);

    let note_card = container(
        row![
            theme::icon(theme::icons::INFO, 16.0).color(theme::ACCENT_CYAN),
            text("Suikoden I uses member_flag values: 9 = Recruited & Alive, 8 = Temporarily Away, 10 = Killed in War Battle, 0 = Not Recruited. Use this tab to revive fallen war-battle Stars or track your 108 Stars progress.")
                .size(12)
                .color(theme::TEXT_MUTED),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([10, 14])
    .width(Length::Fill)
    .style(theme::card_style);

    let toolbar = row![
        text_input(i18n::tr("search_char_placeholder"), search)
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

    let mut grid = column![].spacing(12);
    for chunk in matching.chunks(4) {
        let mut r = row![].spacing(12);
        for &(cid, flag) in chunk {
            r = r.push(character_card(cid, flag, portraits));
        }
        for _ in chunk.len()..4 {
            r = r.push(Space::with_width(Length::FillPortion(1)));
        }
        grid = grid.push(r);
    }

    scrollable(
        column![header, note_card, toolbar, grid]
            .spacing(12)
            .padding(24),
    )
    .height(Length::Fill)
    .style(theme::scrollable_style)
    .into()
}

fn character_card<'a>(
    cid: usize,
    flag: i64,
    portraits: &'a PortraitCache,
) -> Element<'a, Message> {
    let status = RecruitStatus::from_flag(flag);
    let name = character_name(cid as i64);

    let is_story_ally = cid == 108 || cid == 109;
    let (badge_text, badge_color) = match status {
        RecruitStatus::Recruited => (
            if is_story_ally { "Ally" } else { "Recruited" },
            theme::ACCENT_GREEN,
        ),
        RecruitStatus::Away => ("Away", theme::ACCENT_GOLD),
        RecruitStatus::Dead => ("Deceased", theme::ACCENT_RED),
        RecruitStatus::NotRecruited => ("Not Recruited", theme::TEXT_MUTED),
        RecruitStatus::Custom(_) => ("Custom", theme::ACCENT_CYAN),
    };

    let portrait: Element<'a, Message> = if let Some(handle) = portraits.get(cid as i64) {
        image(handle).width(58).height(58).into()
    } else {
        container(text("?").size(18).color(theme::TEXT_MUTED))
            .width(58)
            .height(58)
            .center_x(Length::Fixed(58.0))
            .center_y(Length::Fixed(58.0))
            .style(theme::badge_style(theme::border_subtle()))
            .into()
    };

    let picker = pick_list(
        RecruitStatus::STANDARD_OPTIONS,
        Some(status),
        move |next: RecruitStatus| Message::SetMemberFlag(cid, next.to_flag()),
    )
    .text_size(12)
    .padding([5, 8])
    .width(Length::Fill)
    .style(theme::pick_list_style)
    .menu_style(theme::pick_list_menu_style);

    let card_header = row![
        portrait,
        column![
            text(name)
                .font(theme::FONT_BOLD)
                .size(14)
                .color(theme::TEXT_PRIMARY),
            text(format!("ID #{cid:03} • Flag {flag}"))
                .size(11)
                .color(theme::TEXT_MUTED),
            container(text(badge_text).size(10).color(badge_color))
                .padding([2, 7])
                .style(theme::badge_style(badge_color)),
        ]
        .spacing(4),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    container(column![card_header, picker].spacing(10))
        .padding(12)
        .width(Length::FillPortion(1))
        .style(theme::card_style)
        .into()
}
