#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NamedOption {
    pub id: i64,
    pub label: &'static str,
}

impl std::fmt::Display for NamedOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label)
    }
}

pub const fn opt(id: i64, label: &'static str) -> NamedOption {
    NamedOption { id, label }
}

pub fn find_option(list: &[NamedOption], id: i64) -> NamedOption {
    list.iter()
        .copied()
        .find(|o| o.id == id)
        .unwrap_or_else(|| list[0])
}

pub const CHARACTER_NAMES: [&str; 110] = [
    "Eileen",      // 0: FP_AIL
    "Cleo",        // 1: FP_CRE
    "Gremio",      // 2: FP_GRE
    "Camille",     // 3: FP_KAM
    "Kirkis",      // 4: FP_KIL
    "Mose",        // 5: FP_MOS
    "Pahn",        // 6: FP_PAN
    "Liukan",      // 7: FP_RYK
    "Tir",         // 8: FP_SHU (Hero)
    "Sylvina",     // 9: FP_SIL
    "Sonya",       // 10: FP_SNI
    "Anji",        // 11: FP_ANJ
    "Varkas",      // 12: FP_BAL
    "Ronnie Bell", // 13: FP_BEL
    "Kuromimi",    // 14: FP_COB
    "Clive",       // 15: FP_CRI
    "Kasim",       // 16: FP_CSI
    "Flik",        // 17: FP_FRI
    "Fukien",      // 18: FP_FUK
    "Futch",       // 19: FP_FUT
    "Gen",         // 20: FP_GEN
    "Humphrey",    // 21: FP_HAF
    "Kage",        // 22: FP_KAG
    "Kasumi",      // 23: FP_KAS
    "Kun To",      // 24: FP_KUN
    "Kwanda",      // 25: FP_KWA
    "Luc",         // 26: FP_LUK
    "Mathiu",      // 27: FP_MAS
    "Milich",      // 28: FP_MIL
    "Milia",       // 29: FP_MRI
    "Lepant",      // 30: FP_REP
    "Sydonia",     // 31: FP_SID
    "Tai Ho",      // 32: FP_TAI
    "Tengaar",     // 33: FP_TEN
    "Tesla",       // 34: FP_TES
    "Viktor",      // 35: FP_VIC
    "Valeria",     // 36: FP_VRE
    "Warren",      // 37: FP_WOU
    "Yam Koo",     // 38: FP_YAM
    "Juppo",       // 39: FP_JUP
    "Kessler",     // 40: FP_KES
    "Leonardo",    // 41: FP_LEO
    "Griffith",    // 42: FP_GRI
    "Kanak",       // 43: FP_KNA
    "Giovanni",    // 44: FP_JOB
    "Kimberly",    // 45: FP_KIB
    "Marie",       // 46: FP_MAR
    "Lorelai",     // 47: FP_ROR
    "Alen",        // 48: FP_ARE
    "Grenseal",    // 49: FP_GRN
    "Vincent",     // 50: FP_VAN
    "Rubi",        // 51: FP_LUB
    "Moose",       // 52: FP_MOH
    "Crowley",     // 53: FP_KRA
    "Sheena",      // 54: FP_SEI
    "Fuma",        // 55: FP_FMA
    "Lotte",       // 56: FP_LOT
    "Esmeralda",   // 57: FP_ESM
    "Templeton",   // 58: FP_TEP
    "Hellion",     // 59: FP_HEL
    "Apple",       // 60: FP_APP
    "Mina",        // 61: FP_MYI
    "Sergei",      // 62: FP_SYY
    "Hix",         // 63: FP_HIC
    "Krin",        // 64: FP_CRW
    "Fu Su Lu",    // 65: FP_FUU
    "Eikei",       // 66: FP_EIK
    "Kamandol",    // 67: FP_CAM
    "Quincy",      // 68: FP_QIN
    "Meese",       // 69: FP_MIS
    "Maas",        // 70: FP_MAA
    "Mace",        // 71: FP_MES
    "Morgan",      // 72: FP_MUU
    "Blackman",    // 73: FP_BLK
    "Stallion",    // 74: FP_CRO
    "Lester",      // 75: FP_STA
    "Meg",         // 76: FP_MEG
    "Kirke",       // 77: FP_KIT
    "Joshua",      // 78: FP_RUD
    "Ledon",       // 79: FP_TAG
    "Gon",         // 80: FP_GON
    "Kreutz",      // 81: FP_KRK
    "Taggart",     // 82: FP_JIJ
    "Maximillian", // 83: FP_JUU
    "Sancho",      // 84: FP_XXX
    "Rock",        // 85: FP_LOK
    "Melodye",     // 86: FP_MRO
    "Window",      // 87: FP_WDW
    "Gaspar",      // 88: FP_GAS
    "Onil",        // 89: FP_ONI
    "Zen",         // 90: FP_ZEN
    "Kai",         // 91: FP_KAI
    "Sarah",       // 92: FP_SEL
    "Hugo",        // 93: FP_YUG
    "Ivanov",      // 94: FP_IWA
    "Sansuke",     // 95: FP_SAS
    "Jabba",       // 96: FP_JBA
    "Viki",        // 97: FP_BIC
    "Qlon",        // 98: FP_CLN
    "Jeane",       // 99: FP_ZEE
    "Kasios",      // 100: FP_KSO
    "Antonio",     // 101: FP_ANT
    "Georges",     // 102: FP_RES
    "Marco",       // 103: FP_NOO
    "Chapman",     // 104: FP_CHP
    "Chandler",    // 105: FP_CHA
    "Leon",        // 106: FP_HOK
    "Pesmerga",    // 107: FP_PSU
    "Ted",         // 108: FP_TED
    "Odessa",      // 109: FP_ODE
];

pub fn character_name(id: i64) -> &'static str {
    if (0..110).contains(&id) {
        if let Some(loc) = crate::i18n::localized_char(id) {
            return loc;
        }
        CHARACTER_NAMES[id as usize]
    } else if id < 0 {
        crate::i18n::tr("empty")
    } else {
        crate::i18n::tr("unknown")
    }
}

pub const RUNE_OPTIONS: &[NamedOption] = &[
    opt(0, "0: None"),
    opt(1, "1: Soul Eater"),
    opt(2, "2: Fire Rune"),
    opt(3, "3: Water Rune"),
    opt(4, "4: Wind Rune"),
    opt(5, "5: Lightning Rune"),
    opt(6, "6: Earth Rune"),
    opt(7, "7: Resurrection Rune"),
    opt(8, "8: Boar Rune"),
    opt(9, "9: Shrike Rune"),
    opt(10, "10: Falcon Rune"),
    opt(11, "11: Blaze Rune"),
    opt(12, "12: Clone Rune"),
    opt(13, "13: Double-Jab Rune"),
    opt(14, "14: Killer Rune"),
    opt(15, "15: Counter Rune"),
    opt(16, "16: Spark Rune"),
    opt(17, "17: Haziness Rune"),
    opt(18, "18: Gale Rune"),
    opt(19, "19: Sunbeam Rune"),
    opt(20, "20: Speed Rune"),
    opt(21, "21: High-Speed Rune"),
    opt(22, "22: Fortune Rune"),
    opt(23, "23: Prosperity Rune"),
    opt(24, "24: Champion's Rune"),
    opt(25, "25: Turtle Rune"),
    opt(26, "26: Phero Rune"),
    opt(27, "27: Rage Rune"),
    opt(28, "28: Flowing Rune"),
    opt(29, "29: Cyclone Rune"),
    opt(30, "30: Mother Earth Rune"),
    opt(31, "31: Thunder Rune"),
    opt(32, "32: Soul Eater (Awakened)"),
    opt(33, "33: High-Speed Rune (True)"),
];

pub fn rune_name(id: i64) -> &'static str {
    if id == 0 {
        return crate::i18n::tr("none");
    }
    if let Some(loc) = crate::i18n::localized_rune(id) {
        return loc;
    }
    RUNE_OPTIONS
        .iter()
        .find(|o| o.id == id)
        .map(|o| o.label)
        .unwrap_or(crate::i18n::tr("unknown"))
}

pub fn rune_options() -> Vec<NamedOption> {
    let mut v = Vec::with_capacity(34);
    v.push(opt(0, crate::i18n::tr("none")));
    for id in 1..=33 {
        v.push(opt(id, rune_name(id)));
    }
    v
}

pub const WEAPON_ELEMENTS: &[NamedOption] = &[
    opt(0, "0: None"),
    opt(1, "1: Fire"),
    opt(2, "2: Water"),
    opt(3, "3: Wind"),
    opt(4, "4: Lightning"),
    opt(5, "5: Earth"),
];

pub const SOUBI_SLOTS: &[NamedOption] = &[
    opt(0, "0: Bag (Unequipped)"),
    opt(1, "1: Head"),
    opt(2, "2: Body"),
    opt(3, "3: Shield"),
    opt(4, "4: Accessory 1"),
    opt(5, "5: Accessory 2"),
    opt(129, "129: Locked Head"),
    opt(130, "130: Locked Body"),
    opt(131, "131: Locked Shield"),
    opt(132, "132: Locked Acc 1"),
    opt(133, "133: Locked Acc 2"),
    opt(255, "255: Unappraised (???)"),
];

pub fn bath_urn_options() -> Vec<NamedOption> {
    let mut v = Vec::with_capacity(17);
    v.push(opt(255, crate::i18n::tr("empty")));
    for id in 114..=129 {
        v.push(opt(id, item_name(id)));
    }
    v
}

pub fn bath_painting_options() -> Vec<NamedOption> {
    let mut v = Vec::with_capacity(6);
    v.push(opt(255, crate::i18n::tr("empty")));
    for id in 130..=134 {
        v.push(opt(id, item_name(id)));
    }
    v
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemCategory {
    All,
    Headgear,
    Armor,
    Consumable,
    Accessory,
    Shield,
    RunePiece,
    KeyItem,
    Collection,
    Antique,
    RuneOrb,
}

impl ItemCategory {
    pub const ALL: &'static [ItemCategory] = &[
        ItemCategory::All,
        ItemCategory::Consumable,
        ItemCategory::Headgear,
        ItemCategory::Armor,
        ItemCategory::Shield,
        ItemCategory::Accessory,
        ItemCategory::RunePiece,
        ItemCategory::RuneOrb,
        ItemCategory::KeyItem,
        ItemCategory::Collection,
        ItemCategory::Antique,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ItemCategory::All => crate::i18n::tr("all"),
            ItemCategory::Headgear => crate::i18n::tr("cat_headgear"),
            ItemCategory::Armor => crate::i18n::tr("cat_armor"),
            ItemCategory::Consumable => crate::i18n::tr("cat_consumable"),
            ItemCategory::Accessory => crate::i18n::tr("cat_accessory"),
            ItemCategory::Shield => crate::i18n::tr("cat_shield"),
            ItemCategory::RunePiece => crate::i18n::tr("cat_rune_piece"),
            ItemCategory::KeyItem => crate::i18n::tr("cat_key_item"),
            ItemCategory::Collection => crate::i18n::tr("cat_collection"),
            ItemCategory::Antique => crate::i18n::tr("cat_antique"),
            ItemCategory::RuneOrb => crate::i18n::tr("cat_rune_orb"),
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            ItemCategory::All => "ALL",
            ItemCategory::Headgear => "HEAD",
            ItemCategory::Armor => "ARM",
            ItemCategory::Consumable => "ITEM",
            ItemCategory::Accessory => "ACC",
            ItemCategory::Shield => "SHD",
            ItemCategory::RunePiece => "PCE",
            ItemCategory::KeyItem => "KEY",
            ItemCategory::Collection => "COL",
            ItemCategory::Antique => "ANT",
            ItemCategory::RuneOrb => "RUNE",
        }
    }

    pub fn color(self) -> iced::Color {
        match self {
            ItemCategory::All => suisave_core::theme::TEXT_MUTED,
            ItemCategory::Consumable => suisave_core::theme::ACCENT_GREEN,
            ItemCategory::Headgear => suisave_core::theme::ACCENT_CYAN,
            ItemCategory::Armor => suisave_core::theme::ACCENT_CYAN,
            ItemCategory::Shield => suisave_core::theme::ACCENT_CYAN,
            ItemCategory::Accessory => suisave_core::theme::ACCENT_GOLD,
            ItemCategory::RunePiece => suisave_core::theme::ACCENT_PURPLE,
            ItemCategory::RuneOrb => suisave_core::theme::ACCENT_PURPLE,
            ItemCategory::KeyItem => suisave_core::theme::ACCENT_LIME,
            ItemCategory::Collection => suisave_core::theme::ACCENT_ROSE,
            ItemCategory::Antique => suisave_core::theme::ACCENT_GOLD,
        }
    }

    pub fn default_data(self) -> i64 {
        match self {
            ItemCategory::Consumable => 1,
            _ => 0,
        }
    }

    pub fn default_soubi(self) -> i64 {
        match self {
            ItemCategory::Headgear => 1,
            ItemCategory::Armor => 2,
            ItemCategory::Shield => 3,
            ItemCategory::Accessory => 4,
            _ => 0,
        }
    }
}

pub fn items_in_category(cat: ItemCategory) -> Vec<NamedOption> {
    (1..=179)
        .filter(|&id| cat == ItemCategory::All || item_category(id) == cat)
        .map(|id| NamedOption {
            id,
            label: item_name(id),
        })
        .collect()
}

pub fn item_category(id: i64) -> ItemCategory {
    match id {
        1..=8 => ItemCategory::Headgear,
        9..=24 => ItemCategory::Armor,
        25..=26 | 71..=73 => ItemCategory::Consumable,
        27..=56 => ItemCategory::Accessory,
        57..=61 | 74..=79 => ItemCategory::RunePiece,
        62..=66 | 135..=153 | 164..=169 | 171..=172 => ItemCategory::RuneOrb,
        67..=70 => ItemCategory::Shield,
        80..=90 | 155..=163 | 173..=179 => ItemCategory::KeyItem,
        91..=113 => ItemCategory::Collection,
        114..=134 | 154 => ItemCategory::Antique,
        _ => ItemCategory::All,
    }
}

pub fn item_name(id: i64) -> &'static str {
    if id == 0 {
        return crate::i18n::tr("empty");
    }
    if (1..=179).contains(&id) {
        if let Some(loc) = crate::i18n::localized_item(id) {
            return loc;
        }
    }
    match id {
        0 => crate::i18n::tr("empty"),
        1 => "Bandana",
        2 => "Headband",
        3 => "Pointy Hat",
        4 => "Half Helmet",
        5 => "Headgear",
        6 => "Full Helmet",
        7 => "Silver Hat",
        8 => "Horned Helmet",
        9 => "Robe",
        10 => "Tunic",
        11 => "Fur Robe",
        12 => "Chest Plate",
        13 => "Guard Robe",
        14 => "Martial Arts Robe",
        15 => "Leather Armor",
        16 => "Half Armor",
        17 => "Magic Robe",
        18 => "Ninja Garb",
        19 => "Dragon Armor",
        20 => "Master's Robe",
        21 => "Full Armor",
        22 => "Taikyoku Tunic",
        23 => "Master's Garb",
        24 => "Windspun Armor",
        25 => "Medicine",
        26 => "Antitoxin",
        27 => "Wooden Shoes",
        28 => "Boots",
        29 => "Toe Shoes",
        30 => "Winged Boots",
        31 => "Earth Boots",
        32 => "Gloves",
        33 => "Gauntlet",
        34 => "Silverlet",
        35 => "Goldlet",
        36 => "Main-Gauche",
        37 => "Power Gloves",
        38 => "Cape",
        39 => "Fur Cape",
        40 => "Cape of Darkness",
        41 => "Crimson Cape",
        42 => "Circlet",
        43 => "Blue Ribbon",
        44 => "Feather",
        45 => "Silver Ring",
        46 => "Greaves",
        47 => "Shoulder Pads",
        48 => "Emblem",
        49 => "Star Earrings",
        50 => "Rose Brooch",
        51 => "Guard Ring",
        52 => "Speed Ring",
        53 => "Power Ring",
        54 => "Collar",
        55 => "Silver Collar",
        56 => "Gold Collar",
        57 => "Fire Rune Piece",
        58 => "Water Rune Piece",
        59 => "Wind Rune Piece",
        60 => "Lightning Rune Piece",
        61 => "Earth Rune Piece",
        62 => "Fire Orb",
        63 => "Water Orb",
        64 => "Wind Orb",
        65 => "Lightning Orb",
        66 => "Earth Orb",
        67 => "Wooden Shield",
        68 => "Iron Shield",
        69 => "Chaos Shield",
        70 => "Earth Shield",
        71 => "Needle",
        72 => "Mega Medicine",
        73 => "Escape Talisman",
        74 => "STR Rune Piece",
        75 => "DEX Rune Piece",
        76 => "PROT Rune Piece",
        77 => "MAG Rune Piece",
        78 => "SPD Rune Piece",
        79 => "LCK Rune Piece",
        80 => "Dragon Incense",
        81 => "Blinking Mirror",
        82 => "Suiko Map",
        83 => "Sacrificial Buddha",
        84 => "Astral Predications",
        85 => "Odessa's Earring",
        86 => "Flowing Water Cane",
        87 => "Fake Orders",
        88 => "Fire Spear",
        89 => "Moonlight Herb",
        90 => "Mathiu's Letter",
        91 => "Sound Set 0 (Voices)",
        92 => "Sound Set 1 (Animals)",
        93 => "Sound Set 2 (Instruments)",
        94 => "Sound Set 3 (Drums)",
        95 => "Window Set 0",
        96 => "Window Set 1",
        97 => "Window Set 2",
        98 => "Window Set 3",
        99 => "Red Paint",
        100 => "Blue Paint",
        101 => "Yellow Paint",
        102 => "Green Paint",
        103 => "White Paint",
        104 => "Black Paint",
        105 => "Pink Paint",
        106 => "Old Book Vol. 1",
        107 => "Old Book Vol. 2",
        108 => "Old Book Vol. 3",
        109 => "Old Book Vol. 4",
        110 => "Old Book Vol. 5",
        111 => "Old Book Vol. 6",
        112 => "Old Book Vol. 7",
        113 => "Old Book Vol. 8",
        114 => "Defective Urn",
        115 => "Octopus Pot",
        116 => "Flower Vase",
        117 => "Wide Urn",
        118 => "Persian Lamp",
        119 => "Blue Dragon Urn",
        120 => "Celadon Urn",
        121 => "Black Urn",
        122 => "Fine China",
        123 => "Hex Doll",
        124 => "Japanese Dish",
        125 => "Chinese Dish",
        126 => "Peeing Boy",
        127 => "Bonsai Tree",
        128 => "Knight Statue",
        129 => "Goddess Statue",
        130 => "Graffiti",
        131 => "Flower Painting",
        132 => "Lovers' Garden",
        133 => "Landscape Scroll",
        134 => "Beauties of Nature",
        135 => "Boar Orb",
        136 => "Shrike Orb",
        137 => "Falcon Orb",
        138 => "Blaze Orb",
        139 => "Gadget Orb",
        140 => "Clone Orb",
        141 => "Double-Jab Orb",
        142 => "Killer Orb",
        143 => "Counter Orb",
        144 => "Spark Orb",
        145 => "Haziness Orb",
        146 => "Gale Orb",
        147 => "Sunbeam Orb",
        148 => "Speed Orb",
        149 => "Fortune Orb",
        150 => "Prosperity Orb",
        151 => "Champion's Orb",
        152 => "Turtle Orb",
        153 => "Phero Orb",
        154 => "Nameless Urn",
        155 => "Opal",
        156 => "Soap",
        157 => "Soy Sauce",
        158 => "Salt",
        159 => "Yardstick",
        160 => "Sugar",
        161 => "Red Flower Seeds",
        162 => "Blue Flower Seeds",
        163 => "Yellow Flower Seeds",
        164 => "Resurrection Orb",
        165 => "Rage Orb",
        166 => "Flowing Orb",
        167 => "Cyclone Orb",
        168 => "Mother Earth Orb",
        169 => "Thunder Orb",
        170 => "Junk",
        171 => "Sound Orb",
        172 => "Window Orb",
        173 => "Illustrated War Scroll",
        174 => "Binoculars",
        175 => "Kirinji",
        176 => "Engine",
        177 => "Blueprints",
        178 => "Bronze Axe",
        179 => "Mathiu's Letter (2)",
        _ => "Unknown Item",
    }
}

pub fn all_item_options() -> Vec<NamedOption> {
    let mut v = Vec::with_capacity(180);
    v.push(opt(0, crate::i18n::tr("empty")));
    for id in 1..=179 {
        v.push(opt(id, item_name(id)));
    }
    v
}

pub fn party_character_options() -> Vec<NamedOption> {
    let mut v = Vec::with_capacity(111);
    v.push(opt(-1, crate::i18n::tr("empty")));
    for id in 0..110 {
        v.push(opt(id, character_name(id)));
    }
    v
}
