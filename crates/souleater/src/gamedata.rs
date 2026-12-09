use std::collections::HashMap;

use iced::widget::image;

pub const STAT_LABELS: [&str; 6] = ["PWR", "SKL", "DEF", "SPD", "MGC", "LUK"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecruitStatus {
    NotRecruited,
    Away,
    Recruited,
    Dead,
    Custom(i64),
}

impl RecruitStatus {
    pub fn from_flag(val: i64) -> Self {
        match val {
            0 => RecruitStatus::NotRecruited,
            8 => RecruitStatus::Away,
            9 => RecruitStatus::Recruited,
            10 => RecruitStatus::Dead,
            other => RecruitStatus::Custom(other),
        }
    }

    pub fn to_flag(self) -> i64 {
        match self {
            RecruitStatus::NotRecruited => 0,
            RecruitStatus::Away => 8,
            RecruitStatus::Recruited => 9,
            RecruitStatus::Dead => 10,
            RecruitStatus::Custom(v) => v,
        }
    }

    pub fn is_recruited(self) -> bool {
        matches!(self, RecruitStatus::Recruited | RecruitStatus::Away)
    }

    pub const STANDARD_OPTIONS: &'static [RecruitStatus] = &[
        RecruitStatus::NotRecruited,
        RecruitStatus::Recruited,
        RecruitStatus::Away,
        RecruitStatus::Dead,
    ];
}

impl std::fmt::Display for RecruitStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RecruitStatus::NotRecruited => write!(f, "{}", crate::i18n::tr("status_not_recruited")),
            RecruitStatus::Away => write!(f, "{}", crate::i18n::tr("status_away")),
            RecruitStatus::Recruited => write!(f, "{}", crate::i18n::tr("status_recruited")),
            RecruitStatus::Dead => write!(f, "{}", crate::i18n::tr("status_dead")),
            RecruitStatus::Custom(v) => write!(f, "{v}"),
        }
    }
}

pub struct PortraitCache {
    handles: HashMap<i64, image::Handle>,
}

impl Default for PortraitCache {
    fn default() -> Self {
        Self::load()
    }
}

const PORTRAITS_ATLAS_WEBP: &[u8] = include_bytes!("../assets/portraits_atlas.webp");
const PORTRAIT_TILE_SIZE: u32 = 96;
const PORTRAIT_ATLAS_COLS: u32 = 16;

/// Exact `Ws_face_c.FACE_ID_CONVERT_TABLE` from Suikoden I HD Remaster (`GSD1`),
/// mapping `CHARACTER_ID` (`0..169`) -> `fp_gsd1_XXX` portrait index (`-1` = none).
#[rustfmt::skip]
const FACE_ID_CONVERT_TABLE: [i16; 170] = [
    40, 49, 62, 71, 75, 90, 95, 101, 105, 107,
    108, 41, 44, 45, 48, 50, 53, 56, 57, 58,
    60, 65, 69, 72, 5, 79, 83, 2, 87, 91,
    98, 106, 111, 113, 4, 114, 115, 116, 117, 68,
    73, 80, 63, 76, 3, 74, 23, 100, 43, 64,
    7, 82, 89, 77, 103, 55, 81, 9, 20, 66,
    8, 93, 110, 67, 52, 59, 54, 47, 97, 88,
    84, 86, 92, 46, 51, 109, 85, 0, 1, 6,
    61, 78, 10, 11, 12, 13, 14, 15, 16, 17,
    18, 70, 104, 19, 21, 102, 22, 24, 25, 26,
    27, 42, 99, 28, 29, 30, 31, 96, 112, 94,
    36, 119, 120, 121, 122, 38, -1, 123, 124, -1,
    -1, 125, -1, 126, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, 125,
    127, 39, -1, -1, -1, -1, -1, -1, -1, -1,
    128, -1, -1, -1, -1, -1, -1, 129, -1, -1,
    -1, -1, -1, -1, -1, 32, 33, 34, 35, 37,
];

pub fn face_id_for_character(char_id: i64) -> Option<i64> {
    if char_id < 0 {
        return None;
    }
    let idx = char_id as usize;
    let mapped = *FACE_ID_CONVERT_TABLE.get(idx)?;
    if mapped >= 0 {
        Some(mapped as i64)
    } else {
        None
    }
}

impl PortraitCache {
    pub fn load() -> Self {
        let mut handles = HashMap::new();

        if let Ok(img) = ::image::load_from_memory_with_format(
            PORTRAITS_ATLAS_WEBP,
            ::image::ImageFormat::WebP,
        ) {
            let rgba = img.to_rgba8();
            let atlas_w = rgba.width();
            let atlas_h = rgba.height();
            let raw = rgba.as_raw();
            let tile = PORTRAIT_TILE_SIZE;
            let row_stride = (atlas_w * 4) as usize;
            let tile_row_bytes = (tile * 4) as usize;

            for idx in 0..130u32 {
                let col = idx % PORTRAIT_ATLAS_COLS;
                let row = idx / PORTRAIT_ATLAS_COLS;
                let x0 = col * tile;
                let y0 = row * tile;
                if x0 + tile > atlas_w || y0 + tile > atlas_h {
                    continue;
                }
                let mut buf = Vec::with_capacity((tile * tile * 4) as usize);
                for dy in 0..tile {
                    let start = ((y0 + dy) as usize) * row_stride + (x0 as usize) * 4;
                    buf.extend_from_slice(&raw[start..start + tile_row_bytes]);
                }
                handles.insert(idx as i64, image::Handle::from_rgba(tile, tile, buf));
            }
        }

        Self { handles }
    }

    pub fn get(&self, char_id: i64) -> Option<image::Handle> {
        let face_id = face_id_for_character(char_id)?;
        self.handles.get(&face_id).cloned()
    }
}
