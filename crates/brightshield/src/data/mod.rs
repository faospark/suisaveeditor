pub mod catalog;
pub mod rules;

use std::fmt;

/// Generic ID + Name option for `iced::widget::pick_list`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NamedOption {
    pub id: i64,
    pub name: &'static str,
}

impl fmt::Display for NamedOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.id == 0 {
            write!(f, "0 - {}", crate::i18n::tr("none"))
        } else {
            write!(f, "{} - {}", self.id, self.name)
        }
    }
}

pub const fn opt(id: i64, name: &'static str) -> NamedOption {
    NamedOption { id, name }
}

pub fn find_option(list: &[NamedOption], id: i64) -> NamedOption {
    list.iter()
        .copied()
        .find(|o| o.id == id)
        .unwrap_or(NamedOption { id, name: crate::i18n::tr("unknown") })
}

// ============================================================================
// Characters (exact conversion of GameData.CHARACTERS)
// ============================================================================

pub fn character_name(id: i64) -> &'static str {
    if id == 0 {
        return crate::i18n::tr("empty");
    }
    if let Some(loc) = crate::i18n::localized_char(id) {
        return loc;
    }
    match id {
        0 => "(Empty)",
        1 => "Riou",
        2 => "Flik",
        3 => "Viktor",
        4 => "Viki",
        5 => "Sheena",
        6 => "Clive",
        7 => "Hix",
        8 => "Tengaar",
        9 => "Futch",
        10 => "Humphrey",
        11 => "Georg",
        12 => "Valeria",
        13 => "Pesmerga",
        14 => "Lorelai",
        15 => "Shin",
        16 => "Rikimaru",
        17 => "Tomo",
        18 => "Nanami",
        19 => "Eilie",
        20 => "Rina",
        21 => "Bolgan",
        22 => "Tuta",
        23 => "Hanna",
        24 => "Milie",
        25 => "Karen",
        26 => "Shiro",
        27 => "Zamza",
        28 => "Gengen",
        29 => "Gabotcha",
        30 => "Kinnison",
        31 => "Shilo",
        32 => "Miklotov",
        33 => "Camus",
        34 => "Hauser",
        35 => "Freed Y",
        36 => "Kahn",
        37 => "Amada",
        38 => "Tai Ho",
        39 => "Anita",
        40 => "Bob",
        41 => "Meg",
        42 => "Gadget",
        43 => "Ayda",
        44 => "Killey",
        45 => "Sierra",
        46 => "Oulan",
        47 => "Genshu",
        48 => "Mukumuku",
        49 => "Abizboah",
        50 => "Feather",
        51 => "Badeaux",
        52 => "Tsai",
        53 => "Luc",
        54 => "Chaco",
        55 => "Nina",
        56 => "Sid",
        57 => "Yoshino",
        58 => "Gijimu",
        59 => "Koyu",
        60 => "Lo Wen",
        61 => "Mazus",
        62 => "Sasuke",
        63 => "Mondo",
        64 => "Vincent",
        65 => "Simone",
        66 => "Hai Yo",
        67 => "Stallion",
        68 => "Wakaba",
        69 => "Long Chan-Chan",
        70 => "Gantetsu",
        71 => "Hoi",
        72 => "Siegfried",
        73 => "Kasumi",
        74 => "Rulodia",
        75 => "Makumaku",
        76 => "Mikumiku",
        77 => "Mekumeku",
        78 => "MokuMoku",
        79 => "Chuchara",
        80 => "Jowy 1",
        81 => "Jowy 2",
        82 => "McDohl",
        83 => "Milie Sans Bonapart",
        84 => "Bonaparte",
        85 => "Apple",
        86 => "Templton",
        87 => "Kiba",
        88 => "Fitcher",
        89 => "Shu",
        90 => "Tetsu",
        91 => "Leona",
        92 => "Huan",
        93 => "Jess",
        94 => "Hilda",
        95 => "Alex",
        96 => "Emilia",
        97 => "Tenkou",
        98 => "Barbara",
        99 => "Richmond",
        100 => "Yam Koo",
        101 => "Teresa",
        102 => "Yuzu",
        103 => "Taki",
        104 => "Tony",
        105 => "Adlai",
        106 => "Gordon",
        107 => "Hans",
        108 => "Connell",
        109 => "Lebrante",
        110 => "Tessai",
        111 => "Raura",
        112 => "Annallee",
        113 => "Pico",
        114 => "Alberto",
        115 => "Jude",
        116 => "Jeane",
        117 => "Ridley",
        118 => "Klaus",
        119 => "Max",
        120 => "Marlowe",
        121 => "Gilbert",
        122 => "Boris",
        123 => "Pilika 1",
        124 => "Pilika 2",
        125 => "Gremio",
        126 => "NA-",
        127 => "NA-",
        128 => "Marx",
        129 => "Joanna",
        130 => "Leknaat",
        131 => "Lepant",
        132 => "Varkas",
        133 => "Alen",
        134 => "Glenshiel",
        135 => "Anabelle",
        136 => "Granmeyer",
        137 => "Makai",
        138 => "Gustav",
        139 => "Gordeau",
        140 => "Luca",
        141 => "Jillia",
        142 => "Solon Jhee",
        143 => "Culgan",
        144 => "Seed",
        145 => "Rowd",
        146 => "Agares",
        147 => "Leon",
        148 => "Han",
        149 => "Genkaku",
        150 => "Sasarai",
        151 => "Neclord",
        152 => "Suikoden",
        153 => "Celestial Sword",
        154 => "Lilly",
        155 => "Lucia",
        156 => "Yuber",
        157 => "Kage",
        158 => "Antonio",
        159 => "Lester",
        160 => "Cleo",
        161 => "Pahn",
        162 => "Marie",
        163 => "Sarah",
        164 => "Tesla",
        165 => "Liukan",
        166 => "Eileen",
        167 => "Elza",
        168 => "Ellie",
        169 => "Pohl",
        _ => "Unknown",
    }
}

pub fn party_character_options() -> Vec<NamedOption> {
    let mut out = Vec::with_capacity(126);
    out.push(opt(0, crate::i18n::tr("empty")));
    for id in 1..=125 {
        out.push(opt(id, character_name(id)));
    }
    out
}

// ============================================================================
// Clive Quest Milestones (event_flag[94])
// ============================================================================

pub struct CliveMilestone {
    pub bit: u8,
    pub label: &'static str,
    pub desc: &'static str,
}

pub const CLIVE_MILESTONES: &[CliveMilestone] = &[
    CliveMilestone { bit: 0x01, label: "Muse (<3h)", desc: "Elza encounter at Muse City entrance gate" },
    CliveMilestone { bit: 0x02, label: "South Window (Join)", desc: "Clive recruited into party" },
    CliveMilestone { bit: 0x04, label: "Lakewest (<11h)", desc: "Elza's letter at Lakewest Inn" },
    CliveMilestone { bit: 0x08, label: "Forest Village (<13h)", desc: "Elza lookalike at Village Elder's house" },
    CliveMilestone { bit: 0x10, label: "Rockaxe (Info)", desc: "Guild pursuit intelligence gathered" },
    CliveMilestone { bit: 0x20, label: "Radat (<14h)", desc: "Hostage standoff at Radat Tavern" },
    CliveMilestone { bit: 0x40, label: "Muse Hill (<15h)", desc: "Jowston Hill confrontation after Muse liberation" },
    CliveMilestone { bit: 0x80, label: "Sajah Finale (<20h)", desc: "Final duel and conclusion with Elza" },
];

// ============================================================================
// Runes (GameData.RUNES)
// ============================================================================

pub const RUNES: &[NamedOption] = &[
    opt(0, "None"),
    opt(1, "Fire Orb"),
    opt(2, "Rage Orb"),
    opt(3, "Water Orb"),
    opt(4, "Flowing Orb"),
    opt(5, "Wind Orb"),
    opt(6, "Cyclone Orb"),
    opt(7, "Earth Orb"),
    opt(8, "Mother Earth Orb"),
    opt(9, "Lightning Orb"),
    opt(10, "Thunder Orb"),
    opt(11, "Soul Eater"),
    opt(12, "Resurrection Orb"),
    opt(13, "Bright Shield Orb"),
    opt(14, "Black Sword Orb"),
    opt(15, "Blinking Orb"),
    opt(16, "Darkness Orb"),
    opt(17, "Blue Gate Orb"),
    opt(18, "White Saint Orb"),
    opt(19, "Titan Orb"),
    opt(20, "Viper Orb"),
    opt(21, "Great Hawk Orb"),
    opt(22, "Lion Orb"),
    opt(23, "Kite Orb"),
    opt(24, "Unicorn Orb"),
    opt(25, "Gozu Orb"),
    opt(26, "Pixie Orb"),
    opt(27, "Banshee Orb"),
    opt(28, "Sylph Orb"),
    opt(29, "Chimera Orb"),
    opt(30, "Nymph Orb"),
    opt(31, "Dryad Orb"),
    opt(39, "Gadget Orb"),
    opt(40, "Shrike Orb"),
    opt(41, "Falcon Orb"),
    opt(42, "Mayfly Orb"),
    opt(43, "Swallow Orb"),
    opt(44, "Fire Breath Orb"),
    opt(45, "Groundhog Orb"),
    opt(46, "Fire Dragon Orb"),
    opt(47, "Shining Wind Orb"),
    opt(48, "Blue Drop Orb"),
    opt(49, "White Tiger Orb"),
    opt(50, "Howling Orb"),
    opt(51, "Spider Slay Orb"),
    opt(52, "Angry Dragon Orb"),
    opt(53, "Twin Ring Orb"),
    opt(54, "Rabid Fang Orb"),
    opt(62, "Fortune Orb"),
    opt(63, "Prosperity Orb"),
    opt(64, "Champion's Orb"),
    opt(65, "Double-Jab Orb"),
    opt(66, "Killer Orb"),
    opt(67, "Counter Orb"),
    opt(68, "Spark Orb"),
    opt(69, "Gale Orb"),
    opt(70, "Sunbeam Orb"),
    opt(71, "Phero Orb"),
    opt(72, "Knight Orb"),
    opt(73, "Wall Orb"),
    opt(74, "Haziness Orb"),
    opt(75, "Drain Orb"),
    opt(76, "Barrier Orb"),
    opt(77, "Balance Orb"),
    opt(78, "Fire Sealing Orb"),
    opt(79, "Skunk Orb"),
    opt(80, "Firefly Orb"),
    opt(81, "Medicine Orb"),
    opt(82, "Double-Edged Orb"),
    opt(83, "Wizard Orb"),
    opt(84, "Warrior Orb"),
    opt(85, "Waking Orb"),
    opt(86, "Alertness Orb"),
    opt(87, "Fury Orb"),
    opt(88, "Violence Orb"),
    opt(89, "Godspeed Orb"),
    opt(92, "Fire Lizard Orb"),
    opt(93, "Magic Drain Orb"),
    opt(94, "Hunter Orb"),
    opt(95, "Technique Orb"),
    opt(96, "Silence Orb"),
    opt(97, "Poison Orb"),
    opt(98, "Knockdown Orb"),
    opt(99, "Sleep Orb"),
    opt(100, "Friendship Orb"),
    opt(101, "Solitude Orb"),
    opt(102, "Kindness Orb"),
    opt(103, "Exertion Orb"),
];

// ============================================================================
// Equipment: Helmets, Armors, Shields, Accessories
// ============================================================================

pub const HELMETS: &[NamedOption] = &[
    opt(0, "None"),
    opt(1, "Bandanna"),
    opt(2, "Leather Hat"),
    opt(3, "Wind Feather Ornament"),
    opt(4, "Pointed Hat"),
    opt(5, "Circlet"),
    opt(6, "Half Helmet"),
    opt(7, "Headgear"),
    opt(8, "Silver Hat"),
    opt(9, "Full Helmet"),
    opt(10, "Wind Hat"),
    opt(11, "Flame Helmet"),
    opt(12, "Horned Helmet"),
    opt(85, "Mole Helmet"),
];

pub const ARMORS: &[NamedOption] = &[
    opt(0, "None"),
    opt(13, "Robe"),
    opt(14, "Tunic"),
    opt(15, "Fur Coat"),
    opt(16, "Brass Armor"),
    opt(17, "Guard Robe"),
    opt(18, "Karate Uniform"),
    opt(19, "Leather Armor"),
    opt(20, "Chain Mail"),
    opt(21, "Ninja Suit"),
    opt(22, "Half Plate"),
    opt(23, "Magic Robe"),
    opt(24, "Thunder God Garb"),
    opt(25, "Scale Mail"),
    opt(26, "Dragon Armor"),
    opt(27, "Master Robe"),
    opt(28, "Full Plate"),
    opt(29, "Taikyoku Wear"),
    opt(30, "Master Garb"),
    opt(31, "Robe of Mist"),
    opt(32, "Earth Armor"),
    opt(33, "Dream Robe"),
    opt(34, "Silver Armor"),
    opt(35, "Knight Armor"),
    opt(36, "Blood Armor"),
    opt(37, "Windspun Armor"),
    opt(86, "Mole Suit"),
];

pub const SHIELDS: &[NamedOption] = &[
    opt(0, "None"),
    opt(38, "Wooden Shield"),
    opt(39, "Iron Shield"),
    opt(40, "Kite Shield"),
    opt(41, "Main-Gauche"),
    opt(42, "Silver Shield"),
    opt(43, "Chaos Shield"),
    opt(44, "Earth Shield"),
    opt(87, "Mole Shield"),
];

pub const ACCESSORIES: &[NamedOption] = &[
    opt(0, "None"),
    opt(45, "Wooden Shoes"),
    opt(46, "Boots"),
    opt(47, "Toe Shoes"),
    opt(48, "Winged Boots"),
    opt(49, "Iron Boots"),
    opt(50, "Gloves"),
    opt(51, "Gauntlet"),
    opt(52, "Silverlet"),
    opt(53, "Power Gloves"),
    opt(54, "Goldlet"),
    opt(55, "Cape"),
    opt(56, "Leather Cape"),
    opt(57, "Fur Cape"),
    opt(58, "Cape of Darkness"),
    opt(59, "Crimson Cape"),
    opt(60, "Collar"),
    opt(61, "Heavy Collar"),
    opt(62, "Silver Collar"),
    opt(63, "Gold Collar"),
    opt(64, "Wing Ornament"),
    opt(65, "Greaves"),
    opt(66, "Shoulder Pads"),
    opt(67, "Cheeks Guards"),
    opt(68, "Belt of Strength"),
    opt(69, "Fire Emblem"),
    opt(70, "Gold Emblem"),
    opt(71, "Blue Ribbon"),
    opt(72, "Star Earrings"),
    opt(73, "Sun Badge"),
    opt(74, "Fish Badge"),
    opt(75, "Rose Brooch"),
    opt(76, "Water Amulet"),
    opt(77, "Thunder Amulet"),
    opt(78, "Wind Amulet"),
    opt(79, "Guard Ring"),
    opt(80, "Magic Ring"),
    opt(81, "Speed Ring"),
    opt(82, "Power Ring"),
    opt(83, "Skill Ring"),
    opt(84, "Lucky Ring"),
];

// ============================================================================
// Inventory Item Name Resolution (classified by use_cnt, matching gamedata.js)
// ============================================================================

pub fn regular_item_name(id: i64) -> &'static str {
    if id == 0 {
        return crate::i18n::tr("none");
    }
    if let Some(loc) = crate::i18n::localized_item(id) {
        return loc;
    }
    match id {
        0 => "None",
        1 => "Medicine",
        2 => "Mega Medicine",
        3 => "Antitoxin",
        4 => "Throat Drops",
        5 => "Needle",
        6 => "Flaming Arrows",
        7 => "Dancing Flames",
        8 => "Fire Wall",
        9 => "Kindness Drops",
        10 => "Protect Mist",
        11 => "Kindness Rain",
        12 => "Wind of Sleep",
        13 => "Healing Wind",
        14 => "The Shredding",
        15 => "Clay Guardian",
        16 => "Revenge Earth",
        17 => "Canopy Defense",
        18 => "Angry Blow",
        19 => "Thunder Runner",
        20 => "Bolt of Wrath",
        21 => "Stone of Power",
        22 => "Stone of Magic",
        23 => "Stone of Defense",
        24 => "Stone of Magic-Defense",
        25 => "Stone of Dexterity",
        26 => "Stone of Speed",
        27 => "Stone of Luck",
        28 => "Dragon Censer",
        29 => "Blinking Mirror",
        30 => "Sacrificial Jizo",
        31 => "Chick (Bath Set)",
        32 => "Drinking Set",
        33 => "Toy Boat",
        34 => "Escape Talisman",
        35 => "Suiko Map",
        36 => "Rag",
        37 => "Oily Rag",
        38 => "Rope",
        39 | 40 => "Flint Stone",
        41 => "Flour",
        42 => "Wooden Amulet",
        43 => "Healing Herb",
        44 => "Reference Letter",
        45 => "Highland Uniform",
        46 => "Listening Hood?",
        47 => "Iron Hammer",
        48 => "Copper Hammer",
        49 => "Silver Hammer",
        50 => "Gold Hammer",
        51 => "Round Plate",
        52 => "Triangle Plate",
        53 => "Square Plate",
        54 => "Clay",
        55 => "Listening Crystal",
        56 => "Recipe #25",
        57 => "Recipe #26",
        58 => "Recipe #27",
        59 => "Recipe #28",
        60 => "Recipe #29",
        61 => "Recipe #30",
        62 => "Recipe #31",
        63 => "Recipe #32",
        64 => "Recipe #33",
        65 => "Recipe #34",
        66 => "Recipe #35",
        67 => "Recipe #36",
        68 => "Recipe #37",
        69 => "Recipe #38",
        70 => "Recipe #39",
        71 => "Recipe #40",
        72 => "Two Packages",
        73 => "Leon's Letter",
        74 => "Entry Permit",
        75 => "Bath Set",
        76 => "Sunglasses",
        77 => "Dog Whistle",
        78 => "Lubricating Oil",
        79 => "Rose Bouquet",
        80 => "Secret Writings",
        81 => "Millet Dumplings",
        82 => "Leisure Set",
        83 => "Invincible Smile",
        84 => "Sexy Wink",
        85 => "Cup of the Oath",
        _ => "Unknown Item",
    }
}

pub fn farming_item_name(id: i64) -> &'static str {
    if id == 0 {
        return crate::i18n::tr("none");
    }
    if let Some(loc) = crate::i18n::localized_farm(id) {
        return loc;
    }
    match id {
        0 => "None",
        1 => "Cabbage Seed",
        2 => "Potato Seed",
        3 => "Spinach Seed",
        4 => "Tomato Seed",
        5 => "Chick",
        6 => "Piglet",
        7 => "Lamb",
        8 => "Calf",
        _ => "Unknown Farming Item",
    }
}

pub fn trade_item_name(id: i64) -> &'static str {
    if id == 0 {
        return crate::i18n::tr("none");
    }
    if let Some(loc) = crate::i18n::localized_trade(id) {
        return loc;
    }
    match id {
        0 => "None",
        1 => "Defective Urn",
        2 => "Octopus Pot",
        3 => "Flower Vase",
        4 => "Wide Urn",
        5 => "Blue Dragon Urn",
        6 => "Celadon Urn",
        7 => "Black Urn",
        8 => "Fine China",
        9 => "Persian Lamp",
        10 => "Hex Doll",
        11 => "Japanese Dish",
        12 => "Chinese Dish",
        13 => "Peeing Boy",
        14 => "Bonsai Tree",
        15 => "Knight Statue",
        16 => "Goddess Statue",
        17 => "Coral",
        18 => "Graffiti",
        19 => "Flower Painting",
        20 => "Lover's Garden",
        21 => "Landscape Scroll",
        22 => "Beauties of Nature",
        23 => "Sugar",
        24 => "Salt",
        25 => "Soy Sauce",
        26 => "Mayonnaise",
        27 => "Red Pepper",
        28 => "Candle",
        29 => "Fur",
        30 => "Flute",
        31 => "Wooden Amulet",
        32 => "Native Costume",
        33 => "Holly Berry",
        34 => "Wine",
        35 => "Deer Antler",
        36 => "Book",
        37 => "Musk",
        38 => "Crystal Ball",
        39 => "Pearl",
        40 => "Ancient Text",
        41 => "Gold Bar",
        42 => "Karen Painting A",
        43 => "Karen Painting B",
        44 => "Trio Painting",
        45 => "Karen Statue A",
        46 => "Karen Statue B",
        47 => "Karen Statue C",
        48 => "Nanami's Vase",
        49 => "Large Vase",
        50 => "Genkaku's Vase",
        _ => "Unknown Trade Item",
    }
}

pub fn base_item_name(id: i64) -> &'static str {
    if id == 0 {
        return crate::i18n::tr("none");
    }
    if let Some(loc) = crate::i18n::localized_base(id) {
        return loc;
    }
    match id {
        0 => "None",
        1 => "Old book vol 1",
        2 => "Old book vol 2",
        3 => "Old book vol 3",
        4 => "Old book vol 4",
        5 => "Old book vol 5",
        6 => "Old book vol 6",
        7 => "Old book vol 7",
        8 => "Old book vol 8",
        9 => "Old book vol 9",
        10 => "Old book vol 10",
        11 => "Old book vol 11",
        12 => "Old book vol 12",
        13 => "Window Set 1",
        14 => "Window Set 2",
        15 => "Window Set 3",
        16 => "Window Set 4",
        17 => "Window Set 5",
        18 => "Window Set 6",
        19 => "Window Set 7",
        20 => "Sound Set 1",
        21 => "Sound Set 2",
        22 => "Sound Set 3",
        23 => "Sound Set 4",
        24 => "Sound Set 5",
        25 => "Sound Set 6",
        26 => "Sound Set 7",
        27 => "Dragon Plans 1",
        28 => "Dragon Plans 2",
        29 => "Dragon Plans 3",
        30 => "Dragon Plans 4",
        31 => "Unicorn Plans 1",
        32 => "Unicorn Plans 2",
        33 => "Unicorn Plans 3",
        34 => "Unicorn Plans 4",
        35 => "Rabbit Plans 1",
        36 => "Rabbit Plans 2",
        37 => "Rabbit Plans 3",
        38 => "Rabbit Plans 4",
        39 => "Turtle Plans 1",
        40 => "Turtle Plans 2",
        41 => "Turtle Plans 3",
        42 => "Turtle Plans 4",
        43 => "Recipe #1",
        44 => "Recipe #2",
        45 => "Recipe #3",
        46 => "Recipe #4",
        47 => "Recipe #5",
        48 => "Recipe #6",
        49 => "Recipe #7",
        50 => "Recipe #8",
        51 => "Recipe #9",
        52 => "Recipe #10",
        53 => "Recipe #11",
        54 => "Recipe #12",
        55 => "Recipe #13",
        56 => "Recipe #14",
        57 => "Recipe #15",
        58 => "Recipe #16",
        59 => "Recipe #17",
        60 => "Recipe #18",
        61 => "Recipe #19",
        62 => "Recipe #20",
        63 => "Recipe #21",
        64 => "Recipe #22",
        65 => "Recipe #23",
        66 => "Recipe #24",
        _ => "Unknown Base Item",
    }
}

pub fn equipment_name(id: i64) -> &'static str {
    if id == 0 {
        return crate::i18n::tr("none");
    }
    if let Some(loc) = crate::i18n::localized_gear(id) {
        return loc;
    }
    for list in [HELMETS, ARMORS, SHIELDS, ACCESSORIES] {
        if let Some(found) = list.iter().find(|o| o.id == id) {
            return found.name;
        }
    }
    "Unknown Equipment"
}

pub fn rune_name(id: i64) -> &'static str {
    if id == 0 {
        return crate::i18n::tr("none");
    }
    if let Some(loc) = crate::i18n::localized_rune(id) {
        return loc;
    }
    RUNES
        .iter()
        .find(|o| o.id == id)
        .map(|o| o.name)
        .unwrap_or("Unknown Rune")
}

pub fn food_item_name(id: i64) -> &'static str {
    if id == 0 {
        return crate::i18n::tr("none");
    }
    if let Some(loc) = crate::i18n::localized_food(id) {
        return loc;
    }
    match id {
        0 => "None",
        1 => "Tamago-Yaki",
        2 => "Sweet Omelet",
        3 => "Adult Fried Egg",
        4 => "Fried Egg",
        5 => "Egg Mayo Roll",
        6 => "Eggsplosive",
        7 => "Tomato Soup",
        8 => "Tomato Juice",
        9 => "Raw Tomato",
        10 => "Tomato Miso Soup",
        11 => "Tomato Salad",
        12 => "Red Hot Tomatoes",
        13 => "Ohitashi",
        14 => "Spinach Cake",
        15 => "Spinach Juice",
        16 => "Spinach Saute",
        17 => "Spinach Salad",
        18 => "Spicy Stir Fry",
        19 => "Salad",
        20 => "Sweet Salad",
        21 => "Pickled Cabbage",
        22 => "Island Salad",
        23 => "Green Salad",
        24 => "Veggie Stir Fry",
        25 => "Gyoza",
        26 => "Fruit Gyoza",
        27 => "Steamed Gyoza",
        28 => "Fried Gyoza",
        29 => "Deep-Fried Gyoza",
        30 => "Szechuan Gyoza",
        31 => "Chowder",
        32 => "Potato Pudding",
        33 => "Vichyssoise",
        34 => "Dark Chowder",
        35 => "Egg Soup",
        36 => "Gumbo",
        37 => "BBQ Meat Bun",
        38 => "Sweet Bean Bun",
        39 => "Ginger Beef Bun",
        40 => "Ma Bo Bun",
        41 => "Pirate's Bun",
        42 => "Pizza Bun",
        43 => "Buttered Clams",
        44 => "Clam Pudding",
        45 => "Grilled Scallops",
        46 => "Steamed Abalone",
        47 => "Clam Mayonnaise",
        48 => "Mai Mai??",
        49 => "Fish Fry",
        50 => "Fish Donuts",
        51 => "Deep-Fried Fish",
        52 => "Tatsuta Age",
        53 => "French Fries",
        54 => "Fried Tacos",
        55 => "Ice Cream",
        56 => "Pudding",
        57 => "Nanami Ice",
        58 => "Soy Ice",
        59 => "Fried Ice Cream",
        60 => "Red Pepper Ice",
        61 => "Quiche",
        62 => "Pineapple Rice",
        63 => "Egg Porridge",
        64 => "Baked Mochi",
        65 => "Cream Quiche",
        66 => "Lasagna",
        67 => "Sandwich",
        68 => "French Toast",
        69 => "Steak Sandwich",
        70 => "Teriyaki Sandwich",
        71 => "Veggie Sandwich",
        72 => "Spicy Sandwich",
        73 => "Meat Pie",
        74 => "Cream Pie",
        75 => "Meringue Pie",
        76 => "Kobold Pie",
        77 => "Mayonnaise Pie",
        78 => "Chili Pie",
        79 => "Simmered Fish",
        80 => "Simmered Carp",
        81 => "Tai-Chili Style",
        82 => "Sole",
        83 => "Fish with Sauce",
        84 => "Blackened Sole",
        85 => "Fried Fish Balls",
        86 => "Sweet&Sour Fish",
        87 => "Crab Cakes",
        88 => "Meatballs",
        89 => "Greasy Fish",
        90 => "Fiery Fish Balls",
        91 => "Sunomono",
        92 => "Sour Shrimp",
        93 => "Nonpei Sunomono",
        94 => "Gourmet Sunomono",
        95 => "Weird Sunomono",
        96 => "Cajun Shrimp",
        97 => "Cake",
        98 => "Short Cake",
        99 => "Nanami Cake",
        100 => "Black Cake",
        101 => "Cheesecake",
        102 => "Fire Cake",
        103 => "Croquettes",
        104 => "Sweet Croquettes",
        105 => "Eilie Croquettes",
        106 => "Black Croquettes",
        107 => "Cream Croquettes",
        108 => "Hot Croquettes",
        109 => "Pasta",
        110 => "Kiddie Pasta",
        111 => "Pasta Parmesan",
        112 => "Downtown Pasta",
        113 => "Pasta Salad",
        114 => "Chili Pasta",
        115 => "Tempura",
        116 => "Snack Tempura",
        117 => "Real Tempura",
        118 => "Tempura-Don",
        119 => "Amazing Tempura",
        120 => "Spicy Tempura",
        121 => "Grilled Fish",
        122 => "Broiled Eel",
        123 => "Salted Fish",
        124 => "Dried Fish",
        125 => "Salmon Meunire",
        126 => "Grilled Red Fish",
        127 => "Gratin",
        128 => "Apple Gratin",
        129 => "Salty Gratin",
        130 => "Crispy Gratin",
        131 => "Creamy Gratin",
        132 => "Chili Gratin",
        133 => "Rice Omelet",
        134 => "Kid's Lunch",
        135 => "Salty Omelet",
        136 => "Soy Rice Omelet",
        137 => "Mayo Rice Omelet",
        138 => "Red Pepper Rice",
        139 => "Fried Rice",
        140 => "Shrimp Pilaf",
        141 => "Salty Fried Rice",
        142 => "Gunpowder Rice",
        143 => "Heavy Pilaf",
        144 => "Spicy Pilaf",
        145 => "Pizza",
        146 => "Pancakes",
        147 => "Anchovy Pizza",
        148 => "Senbei",
        149 => "Okonomiyaki",
        150 => "Spicy Pizza",
        151 => "Teriyaki",
        152 => "Sweet Teriyaki",
        153 => "Hot Spareribs",
        154 => "Mild Teriyaki",
        155 => "Teri-Cream",
        156 => "BBQ-Bomb",
        157 => "Tonkatsu",
        158 => "Meat and Potato",
        159 => "Ginger Pork",
        160 => "Soy Cutlet",
        161 => "Cream Cutlets",
        162 => "Spicy Cutlets",
        163 => "Curry Rice",
        164 => "Kiddie Curry",
        165 => "Salty Curry",
        166 => "Japanese Curry",
        167 => "Creamy Curry",
        168 => "Red Curry",
        169 => "Grilled Beef",
        170 => "Sukiyaki",
        171 => "Grilled Tongue",
        172 => "Beef Rice Bowl",
        173 => "Meat Salad",
        174 => "Chige Nabe",
        175 => "Ramen",
        176 => "Chinese Noodles",
        177 => "Salty Ramen",
        178 => "Soy Sauce Ramen",
        179 => "Gourmet Ramen",
        180 => "Red Hot Ramen",
        181 => "Hamburger",
        182 => "Sugar-Cured Meat",
        183 => "Kobold Burger",
        184 => "Japan Burger",
        185 => "Tinto Burger",
        186 => "Surprise Burger",
        187 => "Obento",
        188 => "Ladie's Lunch",
        189 => "Rising Sun Bento",
        190 => "Sashimi Bento",
        191 => "Diet Lunch",
        192 => "Shrimp Lunch",
        193 => "Sushi",
        194 => "Chirashi-Zashi",
        195 => "Salty Rice Ball",
        196 => "Fancy Rice Ball",
        197 => "French Roll",
        198 => "Tekka-don",
        199 => "Japanese Stew",
        200 => "Sweet Tofu",
        201 => "Bouillabaise",
        202 => "Shabu Shabu",
        203 => "Dark Stew",
        204 => "Spicy Stew",
        205 => "Full Course",
        206 => "Elf Course",
        207 => "Kobold Course",
        208 => "Rokkaku Course",
        209 => "Matilda Course",
        210 => "Tinto Specialty",
        211 => "Genghis Khan",
        212 => "Fa Chu Chin",
        213 => "Coopa",
        214 => "Genghis Stew",
        215 => "Cream Stew",
        216 => "Tom Yum Stew",
        217 => "Steak",
        218 => "Sweet Steak",
        219 => "Beefsteak",
        220 => "Japanese Steak",
        221 => "Piccata",
        222 => "Pepper Steak",
        223 => "Sashimi Combo",
        224 => "Queen of the Sea",
        225 => "Sea Treasure",
        226 => "Ship Combo",
        227 => "Salad Combo",
        228 => "Spicy Sashimi",
        229 => "Special Stew",
        230 => "Sweet Syrup",
        231 => "Adult Stew",
        232 => "Clear or Cream Soup",
        233 => "Mellow Stew",
        234 => "Spicy Stew",
        235 => "Kaiseki Dinner",
        236 => "Candy House",
        237 => "Salt House",
        238 => "Complete Kaiseki",
        239 => "Special Salad",
        240 => "Flaming Sea Special",
        _ => "Unknown Food Dish",
    }
}

/// Returns true if bit 7 (`0x80` = 128, `KANTEI_MADA`) is set in `use_cnt`.
pub fn is_unappraised(use_cnt: i64) -> bool {
    (use_cnt & 0x80) != 0
}

/// Resolve an inventory slot's human-readable name & category from `(item_no, use_cnt)`.
///
/// Matches `fcommand::FC_ItemName` in GSD2:
/// - Bit 7 (`0x80` / +128): unappraised flag (`KANTEI_MADA`)
/// - Bits 4..6 (`(use_cnt >> 4) & 7`): item category (`0`=Item, `1`=Gear, `2`=Rune, `3`=Farm, `4`=Trade, `5`=Base, `6`=Food)
/// - Bits 0..3 (`use_cnt & 0x0F`): stack count / uses (for Item and Food)
pub fn resolve_inventory_item(item_no: i64, use_cnt: i64) -> (&'static str, String) {
    if item_no == 0 {
        return ("Empty", "—".to_string());
    }
    let unappraised = is_unappraised(use_cnt);
    let (cat, mut name) = match (use_cnt >> 4) & 0x07 {
        0 => ("Item", regular_item_name(item_no).to_string()),
        1 => ("Gear", equipment_name(item_no).to_string()),
        2 => ("Rune", rune_name(item_no).to_string()),
        3 => ("Farm", farming_item_name(item_no).to_string()),
        4 => ("Trade", trade_item_name(item_no).to_string()),
        5 => ("Base", base_item_name(item_no).to_string()),
        6 => {
            let name = food_item_name(item_no);
            if name == "Unknown Food Dish" {
                ("Food", format!("Food Dish #{}", item_no))
            } else {
                ("Food", name.to_string())
            }
        }
        _ => ("Other", regular_item_name(item_no).to_string()),
    };
    if unappraised {
        name.push_str(" (Unappraised)");
    }
    (cat, name)
}

/// Localized display label for a canonical inventory category badge.
pub fn inventory_category_badge(cat: &str) -> &'static str {
    match cat {
        "Empty" => crate::i18n::tr("badge_empty"),
        "Item" => crate::i18n::tr("badge_item"),
        "Gear" => crate::i18n::tr("badge_gear"),
        "Rune" => crate::i18n::tr("badge_rune"),
        "Farm" => crate::i18n::tr("badge_farm"),
        "Trade" => crate::i18n::tr("badge_trade"),
        "Base" => crate::i18n::tr("badge_base"),
        "Food" => crate::i18n::tr("badge_food"),
        _ => crate::i18n::tr("badge_other"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::rules::ItemCategory;

    #[test]
    fn decodes_appraised_and_unappraised_items() {
        assert_eq!(resolve_inventory_item(12, 64), ("Trade", "Chinese Dish".to_string()));
        assert_eq!(resolve_inventory_item(15, 100), ("Food", "Spinach Juice".to_string()));
        assert_eq!(resolve_inventory_item(71, 101), ("Food", "Veggie Sandwich".to_string()));

        // Bit 7 (0x80 = 128) is KANTEI_MADA (unappraised): 192 = 0x80 | 0x40 (Trade)
        assert_eq!(resolve_inventory_item(10, 192), ("Trade", "Hex Doll (Unappraised)".to_string()));
        assert_eq!(resolve_inventory_item(12, 192), ("Trade", "Chinese Dish (Unappraised)".to_string()));
        assert_eq!(resolve_inventory_item(14, 192), ("Trade", "Bonsai Tree (Unappraised)".to_string()));
        assert_eq!(resolve_inventory_item(15, 192), ("Trade", "Knight Statue (Unappraised)".to_string()));

        // 208 = 0x80 | 0x50 (Base)
        assert_eq!(resolve_inventory_item(1, 208), ("Base", "Old book vol 1 (Unappraised)".to_string()));

        assert_eq!(ItemCategory::from_use_cnt(192), ItemCategory::Trade);
        assert_eq!(ItemCategory::from_use_cnt(208), ItemCategory::Base);
        assert_eq!(ItemCategory::from_use_cnt(100), ItemCategory::Food);
    }

    #[test]
    fn decodes_guardian_deity_starter_blueprints() {
        // Default parts_no[0..2] when Jude starts: [0x44, 0x40]
        let bytes = [0x44u8, 0x40u8];
        let checked: Vec<&str> = catalog::GUARDIAN_BLUEPRINTS
            .iter()
            .filter(|bp| (bytes[bp.byte_idx] & (1u8 << bp.bit_idx)) != 0)
            .map(|bp| bp.name)
            .collect();
        assert_eq!(
            checked,
            vec!["Dragon Plans #1", "Unicorn Plans #1", "Rabbit Plans #1"]
        );

        // Ensure all 16 (byte_idx, bit_idx) pairs cover 0xFF, 0xFF with no collisions
        let mut covered = [0u8; 2];
        for bp in catalog::GUARDIAN_BLUEPRINTS {
            covered[bp.byte_idx] |= 1u8 << bp.bit_idx;
        }
        assert_eq!(covered, [0xFF, 0xFF]);
    }
}
