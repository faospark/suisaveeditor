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
    "Eileen",      // 0: fp_gsd1_040
    "Cleo",        // 1: fp_gsd1_049
    "Gremio",      // 2: fp_gsd1_062
    "Camille",     // 3: fp_gsd1_071
    "Kirkis",      // 4: fp_gsd1_075
    "Mose",        // 5: fp_gsd1_090
    "Pahn",        // 6: fp_gsd1_095
    "Liukan",      // 7: fp_gsd1_101
    "Tir",         // 8: fp_gsd1_105 (Hero)
    "Sylvina",     // 9: fp_gsd1_107
    "Sonya",       // 10: fp_gsd1_108
    "Anji",        // 11: fp_gsd1_041
    "Varkas",      // 12: fp_gsd1_044
    "Ronnie Bell", // 13: fp_gsd1_045
    "Kuromimi",    // 14: fp_gsd1_048
    "Krin",        // 15: fp_gsd1_050
    "Kasim",       // 16: fp_gsd1_053
    "Flik",        // 17: fp_gsd1_056
    "Fukien",      // 18: fp_gsd1_057
    "Futch",       // 19: fp_gsd1_058
    "Gen",         // 20: fp_gsd1_060
    "Humphrey",    // 21: fp_gsd1_065
    "Kage",        // 22: fp_gsd1_069
    "Kasumi",      // 23: fp_gsd1_072
    "Kun To",      // 24: fp_gsd1_005
    "Kwanda",      // 25: fp_gsd1_079
    "Luc",         // 26: fp_gsd1_083
    "Mathiu",      // 27: fp_gsd1_002
    "Milich",      // 28: fp_gsd1_087
    "Milia",       // 29: fp_gsd1_091
    "Lepant",      // 30: fp_gsd1_098
    "Sydonia",     // 31: fp_gsd1_106
    "Tai Ho",      // 32: fp_gsd1_111
    "Tengaar",     // 33: fp_gsd1_113
    "Tesla",       // 34: fp_gsd1_004
    "Viktor",      // 35: fp_gsd1_114
    "Valeria",     // 36: fp_gsd1_115
    "Warren",      // 37: fp_gsd1_116
    "Yam Koo",     // 38: fp_gsd1_117
    "Juppo",       // 39: fp_gsd1_068
    "Kessler",     // 40: fp_gsd1_073
    "Leonardo",    // 41: fp_gsd1_080
    "Griffith",    // 42: fp_gsd1_063
    "Kanak",       // 43: fp_gsd1_076
    "Joshua",      // 44: fp_gsd1_003
    "Kimberly",    // 45: fp_gsd1_074
    "Marie",       // 46: fp_gsd1_023
    "Lorelai",     // 47: fp_gsd1_100
    "Alen",        // 48: fp_gsd1_043
    "Glenshiel",   // 49: fp_gsd1_064
    "Vincent",     // 50: fp_gsd1_007
    "Rubi",        // 51: fp_gsd1_082
    "Morgan",      // 52: fp_gsd1_089
    "Kreutz",      // 53: fp_gsd1_077
    "Sarah",       // 54: fp_gsd1_103
    "Fuma",        // 55: fp_gsd1_055
    "Lotte",       // 56: fp_gsd1_081
    "Esmeralda",   // 57: fp_gsd1_009
    "Templeton",   // 58: fp_gsd1_020
    "Hellion",     // 59: fp_gsd1_066
    "Apple",       // 60: fp_gsd1_008
    "Mina",        // 61: fp_gsd1_093
    "Sheena",      // 62: fp_gsd1_110
    "Hix",         // 63: fp_gsd1_067
    "Crowley",     // 64: fp_gsd1_052
    "Fu Su Lu",    // 65: fp_gsd1_059
    "Eikei",       // 66: fp_gsd1_054
    "Kamandol",    // 67: fp_gsd1_047
    "Quincy",      // 68: fp_gsd1_097
    "Meese",       // 69: fp_gsd1_088
    "Maas",        // 70: fp_gsd1_084
    "Mace",        // 71: fp_gsd1_086
    "Moose",       // 72: fp_gsd1_092
    "Blackman",    // 73: fp_gsd1_046
    "Clive",       // 74: fp_gsd1_051
    "Stallion",    // 75: fp_gsd1_109
    "Meg",         // 76: fp_gsd1_085
    "Maximillian", // 77: fp_gsd1_000
    "Ledon",       // 78: fp_gsd1_001
    "Taggart",     // 79: fp_gsd1_006
    "Gon",         // 80: fp_gsd1_061
    "Kirke",       // 81: fp_gsd1_078
    "Georges",     // 82: fp_gsd1_010
    "Giovanni",    // 83: fp_gsd1_011
    "Sancho",      // 84: fp_gsd1_012
    "Rock",        // 85: fp_gsd1_013
    "Melodye",     // 86: fp_gsd1_014
    "Window",      // 87: fp_gsd1_015
    "Gaspar",      // 88: fp_gsd1_016
    "Onil",        // 89: fp_gsd1_017
    "Zen",         // 90: fp_gsd1_018
    "Kai",         // 91: fp_gsd1_070
    "Sergei",      // 92: fp_gsd1_104
    "Hugo",        // 93: fp_gsd1_019
    "Ivanov",      // 94: fp_gsd1_021
    "Sansuke",     // 95: fp_gsd1_102
    "Jabba",       // 96: fp_gsd1_022
    "Viki",        // 97: fp_gsd1_024
    "Qlon",        // 98: fp_gsd1_025
    "Jeane",       // 99: fp_gsd1_026
    "Kasios",      // 100: fp_gsd1_027
    "Antonio",     // 101: fp_gsd1_042
    "Lester",      // 102: fp_gsd1_099
    "Marco",       // 103: fp_gsd1_028
    "Chapman",     // 104: fp_gsd1_029
    "Chandler",    // 105: fp_gsd1_030
    "Leon",        // 106: fp_gsd1_031
    "Pesmerga",    // 107: fp_gsd1_096
    "Ted",         // 108: fp_gsd1_112
    "Odessa",      // 109: fp_gsd1_094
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
