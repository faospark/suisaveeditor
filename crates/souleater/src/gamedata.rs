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
            RecruitStatus::NotRecruited => write!(f, "0 - Not Recruited"),
            RecruitStatus::Away => write!(f, "8 - Temporarily Away"),
            RecruitStatus::Recruited => write!(f, "9 - Recruited & Alive"),
            RecruitStatus::Dead => write!(f, "10 - Killed in War Battle"),
            RecruitStatus::Custom(v) => write!(f, "{} - Custom", v),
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

    pub fn get(&self, id: i64) -> Option<image::Handle> {
        self.handles.get(&id).cloned()
    }
}
