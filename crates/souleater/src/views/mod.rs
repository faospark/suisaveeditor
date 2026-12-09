pub mod castle;
pub mod combatants;
pub mod flags;
pub mod general;
pub mod inventory;
pub mod item_modal;
pub mod notification_modal;
pub mod restore_modal;
pub mod saves;
pub mod settings;
pub mod stars;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Saves,
    General,
    Stars,
    Combatants,
    Inventory,
    Castle,
    Flags,
    Settings,
}

impl Tab {
    pub const ALL: [Tab; 8] = [
        Tab::Saves,
        Tab::General,
        Tab::Stars,
        Tab::Combatants,
        Tab::Inventory,
        Tab::Castle,
        Tab::Flags,
        Tab::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Saves => crate::i18n::tr("tab_saves"),
            Tab::General => crate::i18n::tr("tab_general"),
            Tab::Stars => crate::i18n::tr("tab_stars"),
            Tab::Combatants => crate::i18n::tr("tab_combatants"),
            Tab::Inventory => crate::i18n::tr("tab_warehouse"),
            Tab::Castle => crate::i18n::tr("tab_castle"),
            Tab::Flags => crate::i18n::tr("tab_flags"),
            Tab::Settings => crate::i18n::tr("tab_settings"),
        }
    }

    pub fn requires_save(self) -> bool {
        !matches!(self, Tab::Saves | Tab::Settings)
    }

    pub fn icon_char(self) -> char {
        use suisave_core::theme::icons;
        match self {
            Tab::Saves => icons::FOLDER_OPEN,
            Tab::General => icons::PERSON,
            Tab::Stars => icons::GROUPS,
            Tab::Combatants => icons::SWORDS,
            Tab::Inventory => icons::INVENTORY_2,
            Tab::Castle => icons::CASTLE,
            Tab::Flags => icons::SCIENCE,
            Tab::Settings => icons::SETTINGS,
        }
    }
}
