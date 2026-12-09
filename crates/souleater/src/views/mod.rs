pub mod castle;
pub mod combatants;
pub mod flags;
pub mod general;
pub mod inventory;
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
            Tab::Saves => "Saves",
            Tab::General => "General",
            Tab::Stars => "108 Stars",
            Tab::Combatants => "Combatants",
            Tab::Inventory => "Key Items & Warehouse",
            Tab::Castle => "Castle HQ",
            Tab::Flags => "Flags",
            Tab::Settings => "Settings",
        }
    }

    pub fn requires_save(self) -> bool {
        !matches!(self, Tab::Saves | Tab::Settings)
    }
}
