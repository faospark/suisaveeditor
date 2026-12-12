# Changelog

All notable changes to the Suikoden I & II HD Remaster Save Editors.

## [2.1.2 / SoulEater 0.2.0] - Dec 9, 2026 (Native Desktop — Suikoden I & II)

### Added

- **Soul Eater — Multi-Language Support (9 Languages)**:
  - Added a persisted **Language** selector in **Settings** (`English`, `日本語`, `Deutsch`, `Español`, `Français`, `Italiano`, `简体中文`, `繁體中文`, and `Bahasa Indonesia`) matching BrightShield's 3×3 grid.
  - Embedded official *Suikoden I HD Remaster* localization tables (`text_gsd1_<lang>`) for all 110 characters, 179 items/equipment/antiques, and 33 runes, alongside localized sidebar, top bar, saves browser, inventory, item modal, castle HQ, flags, and settings labels.
- **Soul Eater — BrightShield-Parity Settings, Shortcuts, Accessibility & Castle HQ Locations**:
  - Upgraded **Settings** with BrightShield's **Base Background** / **Theme Accent Color** swatch grids, **Game & Mod Environment** status cards (`BepInEx`, `SuikodenFix`, `Decrypted Saves Folder (gsd1)`, and inline `EditSave` toggle), and **Application Info** card.
  - Added exact in-game locations for every Castle HQ collectible (**Window Sets**, **Sound Sets**, **Old Books Vol. 1–8**, and **Ivanov's 7 Paints**) and noted that default Window/Sound styles are built-in.
  - Ported full keyboard shortcuts & accessibility from Bright Shield: physical-key `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S`, `Ctrl+1`–`Ctrl+8` tab jumping, `Ctrl+Tab` / `PgUp` / `PgDn` / `Alt+Up/Down` tab stepping, `Tab` / `Shift+Tab` / `Up` / `Down` focus navigation, universal `Esc` modal dismissal, drag-and-drop `.json` loading, and Save / Save As confirmation modals.

### Improved & Fixed

- **Bright Shield — Guardian Deity Blueprint & Statue Bit Mapping (`game_data.parts_no`)**:
  - Corrected `GUARDIAN_BLUEPRINTS` bit indices and segment labels to match `EventOverlayClass.h_shugo::ShugoMain` (`#1` Legs = bit `+2`, `#2` Tail = bit `+3`, `#3` Body = bit `+1`, `#4` Head = bit `+0`) and fixed the swapped Rabbit (upper nibble) vs Turtle (lower nibble) mapping in `parts_no[1]` and `GUARDIAN_BEASTS`.
  - Jude's 3 default starter plans (`parts_no = [0x44, 0x40]`) now correctly show as **Dragon Plans #1**, **Unicorn Plans #1**, and **Rabbit Plans #1** instead of **Dragon/Unicorn/Turtle Plans #3**.
- **Bright Shield — Unappraised Inventory Item Decoding (`use_cnt` Bit 7 / `0x80`)**:
  - Fixed `resolve_inventory_item` and `ItemCategory::from_use_cnt` to decode category bits via `(use_cnt >> 4) & 7` and treat bit 7 (`0x80` / `+128`, `KANTEI_MADA`) as the unappraised flag instead of matching `use_cnt >= 96` as Food.
  - Unappraised antiques (`use_cnt: 192`, e.g. `Hex Doll`, `Chinese Dish`, `Bonsai Tree`, `Knight Statue`) and unappraised Base items (`use_cnt: 208`) now display under their true category with an `(Unappraised)` label instead of being misidentified as cooked Food dishes.
- **Bright Shield & Soul Eater Localization Coverage**:
  - Localized remaining view headers, section titles, filter buttons, search placeholders, and recruitment status dropdowns across **Recruits**, **Combatants**, **Castle**, **Cooking**, **Investigations**, **Experimental**, and **Data Values**.
  - Renamed Soul Eater's `108 Stars` sidebar tab to **Recruits** for consistency with Bright Shield.
- **Bright Shield — Kraken Family Recruitment Reset Support (Chuchara, Abizboah & Rulodia)**:
  - Added Chuchara (`79`), Abizboah (`49`), and Rulodia (`74`) to the recruitment story-flag reset registry so setting them to **Not Recruited** or clicking **Full Reset** also clears their map event flags: `event_flag[145]` (`0x80`) & `event_flag[146]` (`0x01`) for Chuchara (`vk22`), `event_flag[212]` (`0x80`) & `event_flag[213]` (`0x01`) for Abizboah (`vg02`), and `event_flag[213]` (`0x02`) for Rulodia (`vg02`).
- **Bright Shield — Feather & Ayda Recruitment Reset Fix**:
  - Updated Feather (`50`) and Ayda (`43`) story flag resets to clear all 6 Forest Village encounter bits on `event_flag[215]` (`0xFC`: bits `2–7`), preventing a post-Griffin-battle black-screen soft lock caused by leftover bits `3`, `5`, and `7`.
- **Soul Eater Scrollbar, Party Count & Character IDs**:
  - Fixed Soul Eater's scrollbar placement by removing outer container padding around scrollable panes so scrollbars sit flush on the right edge without overlapping buttons.
  - Corrected Ivanov's Mural paint bit order to match `D_wall_c.check_enogu` (`Red`, `Blue`, `Yellow`, `Green`, `White`, `Black`, `Pink`).
  - Fixed active party display to respect `party_data.player_kazu` (ignoring stale trailing `chara_code` slots), compact active party slots on edit, and corrected 18 swapped Suikoden I character IDs to match `Ws_face_c.FACE_ID_CONVERT_TABLE` across all languages.

## [SoulEater 0.1.0] - Dec 9, 2026 (Native Desktop — Suikoden I)

### Added

- **New Suikoden I Save Editor (`SoulEater.exe`)**:
  - Built in the shared Cargo workspace (`suisave-core`, `brightshield`, `souleater`) with Windows single-instance enforcement, silent immutable `backups\*.bak` creation, JSON `.bak` diff/restore modal, and full `.zip` snapshots for `SuikodenFix\Decrypted\gsd1`.
  - Embedded all 130 Suikoden I character portraits (`96×96` WebP atlas) mapped through `Ws_face_c.FACE_ID_CONVERT_TABLE`.
- **General, 108 Stars & Combatants**:
  - Added **General** tab for Hero/Castle names, Potch (up to `99,999,999`), Play Time, map coordinates, and clickable 6-member party portraits that jump straight to each member's **Combatants** page.
  - Added **108 Stars** 4-column card grid (`member_flag` `0` / `8` / `9` / `10`) with bulk recruit (`0 -> 9`) and **Ally** badges for Ted (`108`) and Odessa (`109`), excluding them from the `108` Stars total.
  - Added **Combatants (`player_base`)** editor for vitals, stats, Magic Points, Weapon Level, Active Element & individual **Rune Pieces (`buki_data.monsyo[1..5]`)**, attached Rune, and 9 personal item slots with `★ EQP` equipped indicators and a searchable item selection modal.
- **Key Items, Rock's Warehouse, Castle HQ & Event Flags**:
  - Added **Key Items & Rock's Warehouse** tab with 8 Party Key Item slots, verified Suikoden I item IDs (`27..79`), `Change...` item swapping, **+ Add Item**, **Show Empty** filter, and a 20-page / 120-slot capacity counter.
  - Added **Castle HQ** tab with character portraits for **Sansuke** (grouped Bathhouse & Castle Level + `furo` decor), **Window** (4 collectible Window Sets), **Melodye** (4 collectible Sound Sets), **Hugo** (8 Old Books), and **Ivanov** (Mural & Paints), plus a raw `tmpEventFlagS` byte/bit inspector.

## [2.1.1] - Dec 3, 2026 (Native Desktop)

### Added

- **Clive Quest Event Timer (`game_data.event_time[15..17]`)**:
  - Added an **Event Timer Offset** editor inside the **Clive Quest Milestones** card in the **General** tab with a **Paused** toggle (`event_time[15][0]`) and Hours / Minutes / Seconds offset inputs (`event_time[17][1]`, `event_time[16][1]`, `event_time[15][1]`).
- **Tetsu's Bath House Decor & Cutscene Presets (`furo_item` / `furo_info`)**:
  - Added a **Bath Decor Preset** selector and **Clear All Slots** action to **Tetsu's Castle Bath House** card in the **Castle** tab covering all 8 **Decor** ornament/painting setups (**Haunted / Cursed Bath**, **Haunted Graffiti Bath**, **Giant Tentacle Bath**, **Knight vs. Goddess Statues**, **Floating Flower Petals**, **Peeing Boy Fountain** on Slot 6, **Dragon / Mist Bath**, and **Magic Lamp / Genie Bath**) plus the **Long Chan-Chan & Wakaba** `6× Chinese Dish` cutscene setup, preserving wall paintings in Slots 2 & 5 for presets that do not require paintings.
  - Added an **Active Bath Style (`furo_info[0] & 0x07`)** selector (`Metal Barrel`, `Wood`, `Marble`, `Jungle`, and `Open Air Bath`) in Tetsu's status bar and zeroed `use_cnt` when clearing empty bath slots.

## [2.1.0] - Nov 26, 2026 (Native Desktop)

### Added

- **Hai Yo's Kitchen Seasonings (`taste_flag`)**:
  - Added **Hai Yo's Kitchen Seasonings (`game_data.taste_flag`)** to the **Cooking** tab with individual toggles for **Mayonnaise** (`+2`), **Red Pepper** (`+4`), **Sugar** (`+8`), **Soy Sauce** (`+16`), and **Salt** (`+32`), a read-only **No Seasoning** row, a **Raw Byte** (`0`–`255`) input, and **Unlock All Seasonings** / **Reset (No Seasonings)** actions.
- **Bahasa Indonesia Language Support**:
  - Added **Bahasa Indonesia** (`id`) as the 9th language in Settings (with a balanced 3×3 language grid), localizing the save editor UI and embedding translated item and base book names (`Resep #25–#39`, `Buku Lama Vol.1–10`) from the Indonesian fan translation with English fallback for untranslated game terms.
- **Save & Snapshot Notification Modal & Dismissible Environment Warning**:
  - Added a notification modal (matching the warning modal styling) that confirms **Save**, **Save As**, and **Full Snapshot Backup** results (and surfaces any save/snapshot errors) with a top-right **Close** button, backdrop click, and `Escape` dismissal.
  - Added a top-right **Close** button to the **BepInEx & SuikodenFix Required** warning modal so users can dismiss it if needed.

### Improved & Fixed

- **General Tab Layout Balance**: Paired **Side-Quests, Beasts & Trade Counters (Gordon / Chaco)** beside **Greenhill Mission Aliases** in a two-column row and expanded **Clive Quest Milestones** to full width in a two-column milestone grid.
- **Bold Active Button Labels**: Styled active sidebar tabs, sub-tabs, filter buttons, and selected roster items with bold text for clearer active-state contrast.
- **Recruits Warning Card Styling**: Updated the **Recruits** warning notice to use the standard card background with only the **Warning** icon and heading accented in orange.

## [2.0.0] - Nov 22, 2026 (Native Desktop)

### Added

- **Topmost `Saves` Home Tab**:
  - Auto-scans `<GAME_PATH>\SuikodenFix\Decrypted\gsd2\` on startup for decrypted `.json` saves (skipping `.bak` files).
  - Compact save cards with slot number, Hero & Castle HQ name, right-aligned active party & convoy portraits, Play Time, Potch, Recruited Stars, and save timestamp, with search and Most Recent / Slot # sorting.
  - Clicking any save opens it (with silent `.bak` backup) and jumps straight to the **General** tab; top-bar file action buttons stay hidden while browsing the Saves tab.
- **Multi-Language Support (8 Languages) & Bundled Noto Sans CJK Font**:
  - Added a persisted **Language** selector in Settings supporting **English**, **日本語**, **Deutsch**, **Español**, **Français**, **Italiano**, **简体中文**, and **繁體中文**.
  - Embedded **Noto Sans**, **Noto Sans CJK JP** (SIL OFL 1.1), and **Material Symbols Rounded** iconography (Apache 2.0) directly into the application for consistent typography across all 8 languages and crisp vector icons across the sidebar and action buttons, with full license files (`README.txt`, `OFL.txt`, `LICENSE-APACHE.txt`) packaged in the release ZIP.
  - Localizes core UI labels and embeds official *Suikoden II HD Remaster* game data translations for items, gear, runes, food dishes, and Data Values.
- **Backup Subfolder, Immutable `.bak` Backups, Restore Diff Modal & Full ZIP Snapshots**:
  - Organized silent `.bak` backups into a dedicated `backups\` subfolder inside the save directory, automatically migrates legacy loose `.bak` files, and preserves each `.bak` as immutable once created (never overwritten on re-open or re-save).
  - Save cards show live backup comparison status (whether the `.bak` matches or differs from the current save); clicking **Restore `.bak`** opens a **Restore Backup Diff Modal** showing side-by-side metadata and highlighted field-by-field changes (including bit-level flag diffs and resolved character/item names) before confirming restore.
  - Added **Full Backup Snapshots (`.zip`)** creation and one-click restore on the `Saves` tab, plus an automatic initial `.zip` snapshot on first run.
- **Difficulty Mode, Party Toasty Buff, Cooldown Resets, Visited Towns & Shop Rare-Find Timers**:
  - Added **Difficulty Mode (`game_data.difficulty`)** selector (`Normal` / `Easy` / `Hard`) and **Active Party Toasty Bath Buff (`party_data.status` / `hoka_time`)** toggles in **General**.
  - Added one-click **Reset Cooldown (`00:00`)** buttons for **Hai Yo's Cook-Offs (`food_time`)** in **Cooking**, **Richmond's Investigations (`tantei_time`)** in **Investigations**, and **Castle Suggestion Box (`meyasu_time`)** in **Castle**.
  - Added **Tetsu's Bath Visits (`furo_info[1]`)** counter and **Open-Air Bath Unlocked (`furo_info[0]` Bit 3)** toggle in **Castle**, and fixed the **General** Bath House badge to decode `Lv (val & 0x07) • Open-Air` instead of showing raw `Lv 11`.
  - Added **Towns / Viki (`town_flag[0..70]`)** and **Shops & Rare Finds (`shop_data`)** sub-tabs (with one-click restock timer resets) plus grounded annotations for **Castle Flags (`hon_flag`)** and **War Room (`war_data.sub_to_leader`)** in **Experimental**.
- **Embedded Character Portrait Atlas (True Single-File `.exe`)**: Baked all 125 character portraits (`96×96` WebP sprite atlas, ~607 KB) directly into `BrightShield.exe` so no external `portraits\` folder is required (halving the release ZIP size), while still supporting an optional `portraits\` folder next to the executable for custom/mod portrait overrides.
- **Rebranded Native Edition to `Bright Shield Save Editor` (`BrightShield.exe`)**: Renamed the Rust desktop application, executable, and release archive (`BrightShield-win64.zip`).
- **6 Base Background Themes**: Added a persisted **Base Background** switcher in Settings (**Dark Navy**, **High Contrast Black**, **Dark Gray**, **Dark Green**, **Dark Purple**, and **Dark Red**) alongside the 6 accent themes.
- **Suikoden I Save Transfer Data Card**: Added a dedicated card in the **General** tab (with McDohl portrait) showing imported Suikoden I clear-save fields (`macd_name`, `m_base_name`, `nakam_1_num`) and Gremio survival status.
- **Tessai's Blacksmith Hammers Card**: Added a **Castle** tab section tracking Iron, Copper, Silver, and Golden Hammer deliveries (`event_flag[143]` Bits 3–6), live forge level cap badge (Lv 6 → 16), and Deliver All / Clear All actions while preserving unrelated bits.
- **Location Hints for Books, Recipes & Pasture Animals**: Added grounded acquisition location hints for all 12 of Emilia's Castle Library Old Books, all 40 of Hai Yo's Cooking Recipes, and every individual animal in Yuzu's Castle Pasture.
- **Smart Guardian Deity Blueprint Annotations**: Automatically scans the Party Bag (`party_data.party_item`) and Castle Warehouse (`game_data.base_item`) for undelivered Guardian Deity Plans (Base items #27–#42) and displays `In Party` / `In Warehouse` badges on blueprint cards and a header summary counter for plans not yet given to Jude.
- **SuikodenFix `EditSave` Detection & Single File Mode**:
  - Displays detected `gsd2` saves folder and `EditSave` status from `d3xMachina.suikoden_fix.cfg` in Settings (with a warning banner on the Saves tab if `EditSave = false`).
  - Demoted `Open Save...` to a fallback action and added an amber `SINGLE FILE MODE` top-bar badge when editing standalone files outside `gsd2`.

### Improved & Fixed

- **Accurate Investigation Secret Counts & Nibble Encoding (`tantei_lv`)**: Fixed `Investigations` to display each character's actual in-game secret count (2 secrets for Richmond and the 5 flying squirrels, 3 secrets for 30 characters, and 4 secrets for the remaining 85; 442 total), corrected the inverted odd/even nibble mapping in `game_data.tantei_lv` (odd IDs in low nibble, even IDs in high nibble), and stored sequential integer levels (`0`–`max`) instead of bitmasks.
- **Styled Changelog View & Abbreviated Release Dates**: Replaced the raw text dump in the `Changelog` tab with per-version release cards, version/latest/category badges, indented bullet hierarchy, and rich inline bold, italic, and monospace code formatting, and standardized all release dates to abbreviated month names (e.g., `Nov 22, 2026`).
- **Windows Single-Instance & Window Layout**: Added a Windows single-instance guard to prevent duplicate app launches, centered the window on startup, and enforced a `1160×680` minimum window size.
- **Read-Only Castle Progression Stats**: Displayed Castle Level, Blacksmith Level, Popularity, and Bath House Level as read-only badges in the **General** tab to prevent unintended save corruption.
- **Sidebar Tab Renames & State**: Renamed `Battle Characters` → **Combatants** and `Recruited Characters` → **Recruits** (localized across all 8 languages) for cleaner sidebar spacing alongside Material Symbols icons; editing tabs below `Saves` remain disabled until a save file is loaded.
- **Inventory Category Badges**: Renamed the `Equip` badge to `Gear` (localized per language) and assigned 7 distinct category tag colors (**Item** emerald green, **Gear** sky cyan, **Rune** orchid purple, **Farm** lime, **Trade** gold, **Base** rose pink, **Food** warm orange) across the Item Picker tabs/tags, Party Bag, Warehouse, and Combatants.
- **Tony's Vegetable Farm Grounding & Seed Locations**: Reworked Tony's Farm in the **Castle** tab to match actual in-game mechanics (`food_num[0..3]`, 3 plots per crop, 12 total) with `Tony Default` (Cabbage #1 + Potato #1), all 10 collectible seedling locations, `Max All (12)` / `Default Recruited (2)` / `Clear All (0)` presets, and bit-safe syncing of `hon_flag[30..31]` that preserves Yuzu's pasture bits (`hon_flag[31]` Bits 4–7).
- **Auto-Detect Recruitment Mods, Full Reset Buttons & Usage Warning**: Automatically checks `d3xMachina.suikoden_fix.cfg` (`BetterLeona = true`) and `BepInEx\plugins\SquidFam.dll` / `faospark.SquidFam.cfg` (`SquidFam = true`) to pre-enable **Better Leona Option** and **Kraken Patch** in the **Recruits** tab, displays a prominent warning notice advising against manually forcing mutually exclusive recruits (Kasumi/Valeria or all Beasts), and restores the per-character **Full Reset** button (with hover tooltip) across all 33 story-flagged recruits to clear associated `event_flag` bits, remove granted quest items (`Listening Crystal`, `Rose Brooch`, `Suiko Map`, `Clay`), and reset Jude's `parts_no[3]`.
- **Combatants Layout Reorganization & Quick Portrait Jump**: Moved **Base Stats (`para`)** below **Level, HP & Weapon** in the left column, placed **Rune Magic Points (`mp[0..3]`)** (stacked vertically Lv.1–Lv.4 like in-game) and **Equipped Runes (`mon_eqp`)** (with paired unlock levels) stacked beside them in the right column, and made **Active Party & Convoy** portraits in the **General** tab clickable to jump directly to that character's **Combatants** page.
- **SuikodenFix DLL Detection**: Normalized underscores/hyphens/spaces when scanning `BepInEx\plugins` so `Suikoden_Fix.dll` and `SuikodenFix.dll` are both detected reliably.
- **Weapon Runes (`buki_mon`) & Exertion Orb ID Fix**: Added missing **Fire Lizard Orb (`92`)** and **Magic Drain Orb (`93`)** to the **Weapon Rune** dropdown in **Combatants**, classified both as weapon-only runes, and corrected **Exertion Orb**'s rune ID from `105` to `103` across all languages and inventories.
- **Investigations Character Filtering**: Excluded Pilika (`#123`, `#124`) and Gremio (`#125`) — alongside Bonaparte (`#84`) — from Richmond's Investigations character grid, Target Character dropdown, and unlocked clue total (`484` total clues).

## [1.4.16] - Nov 22, 2026 (Native Desktop)

### Added

- **Native Windows Desktop Edition (`v1.4.16`)**:
  - Full save-editing parity across all 9 editor tabs and 4 utility tabs (`Data Values`, `Settings`, `Changelog`, `About`).
  - **Settings Tab & Theme Switcher**: Dedicated `Settings` tab under `TOOLS` with 6 persisted accent themes (**Gold**, **Amber Copper**, **Royal Crimson**, **Jade Emerald**, **Sapphire**, **Orchid**).
  - **Automatic Game, BepInEx & SuikodenFix Detection**: Auto-detects the Steam install of *Suikoden I and II HD Remaster*, checks `BepInEx` and `SuikodenFix.dll` status (with manual folder browse/reset), and shows a blocking overlay if either prerequisite is missing.
  - **Inventory Copy & Paste**: Copy/Paste individual slots or rapidly fill empty slots across Party Bag and Warehouse.
  - **240 Food Dishes**: Named food lookup, `Food (96+)` picker category, named Restaurant Menu dropdowns, and `FOOD` Data Values tab.
  - **Side-Quests & Story Flags**: Listening Crystal Beasts, Luca Ambush HP, Chaco's Pickpocketed Potch, and 36 annotated story flags with bit labels and search.
  - **Native Desktop QoL**: Fast portrait loading, non-blocking file dialogs, silent `.bak` backups, Save As folder memory, bottom-right version footer, `DEBUG SAVE` top-bar indicator, shortcuts (`Ctrl+O`, `Ctrl+S`, `Ctrl+D`, `Esc`), and Drag-and-Drop `.json` loading.

### Improved & Fixed

- **Castle Facility Views**: Upgraded **Tenkou's Window Sets**, **Connell's Sound Sets**, and **Tetsu's Castle Bath House** (Paintings / Girl's Side / Boy's Side) to full dropdown and grid layouts.
- **Cook-Off Progress**: Live `X / 12 Won` badge and accurate defeated/current/upcoming states regardless of extra flag bits.
- **Tony's Vegetable Farm**: Simplified to 4 crop columns with a single unified planted toggle per plot.
- **Yuzu's Castle Pasture**: Added per-animal notes, 4-sheep HD Remaster cap, and `Max All (13)` / `Default Recruited (2)` / `Clear All (0)` presets.
- **Item Modal & File Dialogs**: Fixed scroll-to-top reset when opening/closing the modal, sorted `Equip (16)` by ID (`#001`–`#087`), fixed the Close button, and prevented `Ctrl+D` debug save loading from overwriting the `Open Save...` folder.

### Credits

- Native desktop GUI built with [iced](https://github.com/iced-rs/iced) (MIT License).

## [1.4.15] - Nov 3, 2026

### Added & Grounded

- **Pico Recruitment Flag (`event_flag[210]` Bit 5 / `0x20`)**:
  - Live-captured and diff-verified Pico's recruitment inside Greenhill Inn (`ve10_00`).
  - Linked Pico (Character 113) with flag byte 210 mask `0x20` (`Pico Recruited in Greenhill Inn`).
- **Greenhill Reconnaissance, Checkpoint & Nina Town Square Flags (`event_flag[172..174]`, `event_flag[238..239]`)**:
  - Grounded Greenhill City entrance (`ve01_00`) and Town Square (`ve01_01`) progression across bytes `172`, `173`, `174`, `238`, and `239` (Fitcher briefing, student disguise aliases, Academy registration, Emilia, Nina's Town Square & 2F Dormitory night encounters, and Greenhill Inn cutscene).
  - Grounded **Emilia** (`Character 96`, bytes `209`–`210`) and **Jeane** Academy Rune classroom (`byte 213` Bit 5) flags in `ve07_00`.

## [1.4.14] - Nov 3, 2026

### Fixed & Grounded

- **Kobold Forest Treasure Chests & Stray Lamb Correction (`t_box_flag[6]` / Group 7)**:
  - Corrected Group 7 (`t_box_flag` Byte 6) area designation from Lakewest Town to **Kobold Forest** (`vh10`).
  - Labeled path chests `#49`–`#52` as `Collar (Path 1)` through `Collar (Path 4)`, retained `#53: Main-Gauche` and `#54: Guard Ring`, and grounded Chest `#55` (Bit 6) as **Lamb (Yuzu Farm)**.

## [1.4.13] - Nov 3, 2026

### Added & Grounded

- **Jeane Recruitment Flag (`event_flag[213]` Bit 7 / `0x80`)**:
  - Live-captured Jeane's recruitment in Two River City Rune Shop (`vh11`) and linked Character 116 to byte 213 bit 7.
- **Yuzu Recruitment & Sheep Minigame Story Flags (`event_flag[68]` & `event_flag[70]`)**:
  - Linked Yuzu (Character 102) to byte 68 mask `0xF0` (dialogue & sheep 1–3 minigame triggers) and byte 70 mask `0x01` (HQ recruitment status).
- **World Map Treasure Chests Labels & Locations (`t_box_flag[0..31]`)**:
  - Grounded all 256 chest flags with exact item rewards, geographical area group headers, internal map IDs, and live search filtering by chest number, item name, location, or byte index.

## [1.4.12] - Nov 3, 2026

### Fixed & Grounded

- **Yuzu's Castle Pasture Livestock Synchronization (`food_num[4..7]` & `hon_flag[31..33]`)**:
  - Corrected delivered animal counts to `game_data.food_num[4..7]` (Chicks: 0–3, Pigs: 0–3, Sheep: 0–4, Cattle: 0–3; 13 total animals).
  - Auto-syncs all 13 threshold bits across `hon_flag[31]` (bits 4–7), `hon_flag[32]` (bits 0–7), and `hon_flag[33]` (bit 0) without corrupting adjacent vegetable plot flags.

## [1.4.11] - Nov 3, 2026

### Fixed & Changed

- **Hai Yo's Kitchen Seasonings (`taste_flag`)**:
  - Corrected Row 0 to "No Seasoning", fixed Bit 5 mapping to "Salt (Bit 5 / +32)", and updated the reset button to "Reset (No Seasonings)".
- **Yuzu's Livestock Ranch (`hon_flag[32]`)**:
  - Added acquisition location context for each animal and a "Default Recruited" preset reflecting Yuzu's starting stock.

## [1.4.10] - Nov 2, 2026

### Added

- **Tenkou's Window Sets & Frame Customization**:  - Delivery toggles for Window Sets 1–7 (`event_flag[77]`, bits 0–6) with "Deliver All" / "Clear All" actions, plus Active Window Style (`win_typ[0]`), Frame Color (`win_col`), and Opacity (`win_suke`).
- **Connell's Sound Sets & Audio Customization**:
  - Delivery toggles for Sound Sets 1–7 (`event_flag[78]`, bits 0–6) with "Deliver All" / "Clear All" actions, plus Active Sound Effect Set (`se_set`).

## [1.4.9] - Nov 1, 2026

### Added

- **Automatic Silent `.bak` Backup on File Open**: Automatically copies opened `.json` save files to `<filename>.bak` in the same folder before edits.
- **Native "Save As..." Workflow**: Opens the native Save As dialog in the same folder as the loaded save, writing UTF-8 BOM JSON directly to disk.
- **Castle Suggestion Box (`meyasu_data`) Editor**: Full control over 32-byte letter progression levels (0–3) for 125+ allies, unread indicator (`b_meyasu`), 4 pending inbox slots (`unread_letter`), searchable roster, and Reset/Mark All Read actions.
- **Hai Yo Cook-Off Battles Checklist**: Linear checklist for all 12 culinary matches (Ky Yun through Jinkai) with Reset to Start and Complete All buttons.
- **Story Flags Editor (`event_flag[0..255]`)**: Searchable 256-byte ledger with annotated story checkpoints and recruitment flags, 8-bit checkboxes, and synced decimal/hex inputs.
- **Smart Recruitment & Story Flags Reset**: One-click reset on multi-step recruits (including Sculptor Jude and Badeaux) clearing linked `event_flag` bits and associated quest items across Key Items, Party Bag, and Warehouse.

## [1.4.8] - Oct 31, 2026

### Added

- **Standalone Desktop Application**: Introduced an offline Windows desktop executable (`v1.4.8` Tauri edition) with bundled portraits and zero internet dependency.

## [1.4.7] - Oct 29, 2026

### Added & Changed

- **Drag-and-Drop Save Loading**: Drag `.json` save files directly onto the app to load them.
- **Recruitment Portrait Cards Grid**: Character portrait cards with color-coded recruitment status badges, dropdown status selector, live search, status filter, and star counter.
- **Playable Character Portraits**: Integrated HD character portraits into each character's editor card in Battle Characters.
- **Clive Quest Milestones & Completion Flag Tracking (`event_flag[94]`)**: Evaluates all 8 Clive Quest milestones against playtime and completion flags (Done / Open / Expired) with direct bit toggles and quick actions.
- **Guardian Deity Statue & Blueprints Editor (`parts_no`)**: 16 blueprint delivery toggles across 4 deity columns, modular Head/Body/Legs/Tail statue customizer with live reward preview, presets, and shrine claim toggle.
- **Castle Bath House Integrated into Castle Tab**: Paintings (Slots 2 & 5) and Girl's/Boy's Side Ornaments (Slots 0, 1, 3, 4, 6, 7) with automatic `use_cnt = 64`.
- **3-Column Inventory & Warehouse Grids**: Compact slot layout for Party Bag (30 slots), Warehouse (60 slots), and Room Items (8 slots) with searchable Item Picker modal.
- **Battle Characters 3-Column Layout**: Organized into General & Stats, Magic & Runes, and Weapon & Equipment with inline accessory unequip buttons.

## [1.4.6] - Oct 26, 2026

### Changed

- **Cooking Tab**: Made Known Recipes, Kitchen Ingredient Stock, Seasonings, and Cook-Off Battles permanently open cards.

## [1.4.5] - Oct 26, 2026

### Fixed

- Fixed custom Listening Crystal Beast option handling in the General tab.

## [1.4.4] - Oct 26, 2026

### Changed

- **Castle Flags (`hon_flag[0–49]`)**: Relocated the raw 50-byte castle flag editor to the **Experimental** tab so the **Castle** tab stays focused on farm plots, livestock, library books, and fishing records.

## [1.4.3] - Oct 26, 2026

### Added & Fixed

- **Recruitment Mods Honored in Battle Characters**: Synced "Better Leona Option" (Valeria & Kasumi) and "Kraken Patch" (Abizboah & Rulodia) across both Recruited Characters and Battle Characters tabs, plus in-place recruitment status editing.
- **Listening Crystal Beasts**: Corrected monster IDs (`49`: Abizboah, `50`: Feather, `72`: Siegfried, `74`: Rulodia, `79`: Chuchara).

## [1.4.0] - Oct 26, 2026

### Added

- **Advanced Character Archetype Editor (`c_kotei_dat`)**: Rune slot unlock levels, elemental affinities (Ranks A–E), slot change locks, equippable gear classes, "Allow Locked / Any Rune" bypass, friendship (`suki_value`), and bulk heal/max actions.
- **Dedicated Castle & Cooking Tabs**: Organized Castle Library Books (`lib_flag`), Farm/Ranch (`hon_flag`), Fishing Records (`tsuri_data`), Cook-Off Progress, Kitchen Stock, Restaurant Menu (`food_menu`), and 40 Cooking Recipes (`food_resipi`).
- **Side Quests & Collections**: Clive Quest timer tracker, Gordon's Trading Quest (`trade_transaction_total`), Listening Crystal Beasts, Escaped Battles, Luca Blight Ambush HP, Richmond's Detective Investigations (`tantei_lv`), 256 Treasure Chests (`t_box_flag`), and Major War Battle Units (`war_data`).

### Fixed

- **Packed-Nibble Magic Points (MP)**: Properly decodes/encodes Current MP (high nibble) and Max MP (low nibble) per spell level.
- **Character Database**: Added missing entry `103: Taki` and fixed duplicate slot `127`.

## [1.3.2] - Dec 12, 2025

### Fixed

- Fixed Party Slot Identifier and improved keyboard input when editing values manually.

## [1.3.1] - Dec 8, 2025

### Fixed

- **Save File Format Compatibility**: Added UTF-8 BOM, uppercase `\uXXXX` Unicode escapes, and Windows CRLF line endings to match the exact format expected by *Suikoden II HD Remaster*.

## [1.3.0] - Dec 8, 2025

### Added & Fixed

- **Smart Item Picker**: Category-filtered item selection dialog automatically updating both `item_no` and `use_cnt` for Party Bag, Warehouse, Room Items, and Battle Character Accessories.
- **Recruitment Mod Toggles**: Added Suikoden 1 Hero (`macd_name`) detection for McDohl/Gremio, "Better Leona Option", and "Kraken Patch" support.
- Fixed item name display across Key Items, Equipment, and Accessories, and fixed Hoi in the character list.

## [1.2.0] - Dec 6, 2025

### Added & Fixed

- Added **Experimental Tab** (`tantei_lv`, `hon_flag`, `t_box_flag`), Suikoden 1 Recruited Stars (`nakam_1_num`), Cook-Off Battle Progress, Active Party Members (`exit_member`), Key Items (`event_item`), Magic Points (MP) editor, and `Ctrl+D` Debug Save shortcut.
- Added Boris to the character list and reorganized Battle Characters sections.

## [1.1.0] - Dec 2, 2025

### Added & Fixed

- Added Item Type classification guide (`use_cnt` categories) and Data Values / About tabs accessible before loading a save.
- Fixed rune and equipment name resolution in Party Bag and Warehouse.

## [1.0.0] - Nov 28, 2025

### Added

- Initial release of the Suikoden II HD Remaster Save Editor with General, Battle Characters, Party Bag, Warehouse, Bath Items, Recruited Characters, Cooking Recipes, Greenhill Aliases, Map Location, and Data Values support.
