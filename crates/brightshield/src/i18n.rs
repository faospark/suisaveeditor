use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppLanguage {
    En,
    Ja,
    De,
    Es,
    Fr,
    It,
    ZhHans,
    ZhHant,
    Id,
}

impl AppLanguage {
    pub const ALL: &'static [AppLanguage] = &[
        AppLanguage::En,
        AppLanguage::Ja,
        AppLanguage::De,
        AppLanguage::Es,
        AppLanguage::Fr,
        AppLanguage::It,
        AppLanguage::ZhHans,
        AppLanguage::ZhHant,
        AppLanguage::Id,
    ];

    pub fn key(self) -> &'static str {
        match self {
            AppLanguage::En => "en",
            AppLanguage::Ja => "ja",
            AppLanguage::De => "de",
            AppLanguage::Es => "es",
            AppLanguage::Fr => "fr",
            AppLanguage::It => "it",
            AppLanguage::ZhHans => "zh-hans",
            AppLanguage::ZhHant => "zh-hant",
            AppLanguage::Id => "id",
        }
    }

    pub fn from_key(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "ja" | "jp" => AppLanguage::Ja,
            "de" => AppLanguage::De,
            "es" => AppLanguage::Es,
            "fr" => AppLanguage::Fr,
            "it" => AppLanguage::It,
            "zh-hans" | "zh_cn" | "zh-cn" => AppLanguage::ZhHans,
            "zh-hant" | "zh_tw" | "zh-tw" => AppLanguage::ZhHant,
            "id" | "id-id" | "id_id" | "in" | "bahasa" => AppLanguage::Id,
            _ => AppLanguage::En,
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            AppLanguage::En => "English",
            AppLanguage::Ja => "日本語",
            AppLanguage::De => "Deutsch",
            AppLanguage::Es => "Español",
            AppLanguage::Fr => "Français",
            AppLanguage::It => "Italiano",
            AppLanguage::ZhHans => "简体中文",
            AppLanguage::ZhHant => "繁體中文",
            AppLanguage::Id => "Bahasa Indonesia",
        }
    }

    pub fn english_name(self) -> &'static str {
        match self {
            AppLanguage::En => "English",
            AppLanguage::Ja => "Japanese",
            AppLanguage::De => "German",
            AppLanguage::Es => "Spanish",
            AppLanguage::Fr => "French",
            AppLanguage::It => "Italian",
            AppLanguage::ZhHans => "Chinese (Simplified)",
            AppLanguage::ZhHant => "Chinese (Traditional)",
            AppLanguage::Id => "Indonesian",
        }
    }

    pub fn to_u8(self) -> u8 {
        match self {
            AppLanguage::En => 0,
            AppLanguage::Ja => 1,
            AppLanguage::De => 2,
            AppLanguage::Es => 3,
            AppLanguage::Fr => 4,
            AppLanguage::It => 5,
            AppLanguage::ZhHans => 6,
            AppLanguage::ZhHant => 7,
            AppLanguage::Id => 8,
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => AppLanguage::Ja,
            2 => AppLanguage::De,
            3 => AppLanguage::Es,
            4 => AppLanguage::Fr,
            5 => AppLanguage::It,
            6 => AppLanguage::ZhHans,
            7 => AppLanguage::ZhHant,
            8 => AppLanguage::Id,
            _ => AppLanguage::En,
        }
    }
}

static CURRENT_LANG: AtomicU8 = AtomicU8::new(0);

pub fn set_language(lang: AppLanguage) {
    CURRENT_LANG.store(lang.to_u8(), Ordering::Relaxed);
}

pub fn current_language() -> AppLanguage {
    AppLanguage::from_u8(CURRENT_LANG.load(Ordering::Relaxed))
}

// ============================================================================
// Official HD Remaster Game Data Localization (embedded JSON, parsed once)
// ============================================================================

const I18N_GAMEDATA_JSON: &str = include_str!("data/i18n_gamedata.json");

#[derive(Default)]
struct LocaleGameData {
    chars: HashMap<i64, String>,
    items: HashMap<i64, String>,
    farm: HashMap<i64, String>,
    trade: HashMap<i64, String>,
    base: HashMap<i64, String>,
    gear: HashMap<i64, String>,
    runes: HashMap<i64, String>,
    food: HashMap<i64, String>,
}

fn parse_id_map(lang_obj: &serde_json::Value, key: &str) -> HashMap<i64, String> {
    let mut out = HashMap::new();
    if let Some(map) = lang_obj.get(key).and_then(|v| v.as_object()) {
        for (k, v) in map {
            if let (Ok(id), Some(s)) = (k.parse::<i64>(), v.as_str()) {
                out.insert(id, s.to_string());
            }
        }
    }
    out
}

fn parse_locale(root: &serde_json::Value, lang_key: &str) -> LocaleGameData {
    let Some(obj) = root.get(lang_key) else {
        return LocaleGameData::default();
    };
    LocaleGameData {
        chars: parse_id_map(obj, "chars"),
        items: parse_id_map(obj, "items"),
        farm: parse_id_map(obj, "farm"),
        trade: parse_id_map(obj, "trade"),
        base: parse_id_map(obj, "base"),
        gear: parse_id_map(obj, "gear"),
        runes: parse_id_map(obj, "runes"),
        food: parse_id_map(obj, "food"),
    }
}

struct ParsedGameDataLocales {
    ja: LocaleGameData,
    de: LocaleGameData,
    es: LocaleGameData,
    fr: LocaleGameData,
    it: LocaleGameData,
    zh_hans: LocaleGameData,
    zh_hant: LocaleGameData,
    id: LocaleGameData,
}

static GAMEDATA_LOCALES: OnceLock<ParsedGameDataLocales> = OnceLock::new();

fn locales() -> &'static ParsedGameDataLocales {
    GAMEDATA_LOCALES.get_or_init(|| {
        let root: serde_json::Value =
            serde_json::from_str(I18N_GAMEDATA_JSON).unwrap_or(serde_json::Value::Null);
        ParsedGameDataLocales {
            ja: parse_locale(&root, "ja"),
            de: parse_locale(&root, "de"),
            es: parse_locale(&root, "es"),
            fr: parse_locale(&root, "fr"),
            it: parse_locale(&root, "it"),
            zh_hans: parse_locale(&root, "zh-hans"),
            zh_hant: parse_locale(&root, "zh-hant"),
            id: parse_locale(&root, "id"),
        }
    })
}

fn current_locale_gamedata() -> Option<&'static LocaleGameData> {
    let l = locales();
    match current_language() {
        AppLanguage::En => None,
        AppLanguage::Ja => Some(&l.ja),
        AppLanguage::De => Some(&l.de),
        AppLanguage::Es => Some(&l.es),
        AppLanguage::Fr => Some(&l.fr),
        AppLanguage::It => Some(&l.it),
        AppLanguage::ZhHans => Some(&l.zh_hans),
        AppLanguage::ZhHant => Some(&l.zh_hant),
        AppLanguage::Id => Some(&l.id),
    }
}

pub fn localized_char(id: i64) -> Option<&'static str> {
    current_locale_gamedata()?.chars.get(&id).map(String::as_str)
}

pub fn localized_item(id: i64) -> Option<&'static str> {
    current_locale_gamedata()?.items.get(&id).map(String::as_str)
}

pub fn localized_farm(id: i64) -> Option<&'static str> {
    current_locale_gamedata()?.farm.get(&id).map(String::as_str)
}

pub fn localized_trade(id: i64) -> Option<&'static str> {
    current_locale_gamedata()?.trade.get(&id).map(String::as_str)
}

pub fn localized_base(id: i64) -> Option<&'static str> {
    current_locale_gamedata()?.base.get(&id).map(String::as_str)
}

pub fn localized_gear(id: i64) -> Option<&'static str> {
    current_locale_gamedata()?.gear.get(&id).map(String::as_str)
}

pub fn localized_rune(id: i64) -> Option<&'static str> {
    current_locale_gamedata()?.runes.get(&id).map(String::as_str)
}

pub fn localized_food(id: i64) -> Option<&'static str> {
    current_locale_gamedata()?.food.get(&id).map(String::as_str)
}

// ============================================================================
// App UI Translations (all 9 languages)
// ============================================================================

/// Pick a string for the active language: `[en, ja, de, es, fr, it, zh-hans, zh-hant, id]`.
#[inline]
pub fn pick(vals: [&'static str; 9]) -> &'static str {
    vals[current_language().to_u8() as usize]
}

pub fn tr(key: &str) -> &'static str {
    match key {
        // Sidebar & Tabs
        "editors" => pick(["EDITORS", "エディタ", "EDITOREN", "EDITORES", "ÉDITEURS", "EDITOR", "编辑器", "編輯器", "EDITOR"]),
        "tools" => pick(["TOOLS", "ツール", "WERKZEUGE", "HERRAMIENTAS", "OUTILS", "STRUMENTI", "工具", "工具", "ALAT"]),
        "tab_saves" => pick(["Saves", "セーブ一覧", "Spielstände", "Partidas", "Sauvegardes", "Salvataggi", "存档列表", "存檔列表", "Simpanan"]),
        "tab_general" => pick(["General", "全般", "Allgemein", "General", "Général", "Generale", "常规", "一般", "Umum"]),
        "tab_battle_chars" => pick(["Combatants", "戦闘メンバー", "Kämpfer", "Combatientes", "Combattants", "Combattenti", "战斗角色", "戰鬥角色", "Petarung"]),
        "tab_recruited" => pick(["Recruits", "仲間", "Rekruten", "Reclutados", "Recrues", "Reclute", "已招募", "已招募", "Rekrutan"]),
        "tab_party_bag" => pick(["Party Bag", "持ち物", "Inventar", "Mochila", "Sac d'équipe", "Borsa gruppo", "队伍背包", "隊伍背包", "Tas Party"]),
        "tab_warehouse" => pick(["Warehouse", "倉庫", "Lagerhaus", "Almacén", "Entrepôt", "Magazzino", "仓库", "倉庫", "Gudang"]),
        "tab_cooking" => pick(["Cooking", "料理", "Kochen", "Cocina", "Cuisine", "Cucina", "料理", "料理", "Memasak"]),
        "tab_investigations" => pick(["Investigations", "探偵調査", "Ermittlungen", "Investigaciones", "Enquêtes", "Indagini", "侦探调查", "偵探調查", "Investigasi"]),
        "tab_castle" => pick(["Castle", "本拠地", "Burg", "Castillo", "Château", "Castello", "本据地", "本據地", "Kastil"]),
        "tab_experimental" => pick(["Experimental", "実験的", "Experimentell", "Experimental", "Expérimental", "Sperimentale", "实验功能", "實驗功能", "Eksperimental"]),
        "tab_data_values" => pick(["Data Values", "データ一覧", "Datenwerte", "Valores de datos", "Données", "Valori dati", "数据表", "資料表", "Nilai Data"]),
        "tab_settings" => pick(["Settings", "設定", "Einstellungen", "Ajustes", "Paramètres", "Impostazioni", "设置", "設定", "Pengaturan"]),
        "tab_changelog" => pick(["Changelog", "更新履歴", "Änderungsprotokoll", "Historial", "Journal", "Cronologia", "更新日志", "更新日誌", "Catatan Perubahan"]),
        "tab_about" => pick(["About", "このアプリについて", "Über", "Acerca de", "À propos", "Info", "关于", "關於", "Tentang"]),

        // Top bar & file actions
        "no_file_loaded" => pick(["No file loaded", "ファイル未読み込み", "Keine Datei geladen", "Sin archivo cargado", "Aucun fichier chargé", "Nessun file caricato", "未加载文件", "未載入檔案", "Belum ada file dimuat"]),
        "unsaved_changes" => pick(["Unsaved changes", "未保存の変更", "Ungespeicherte Änderungen", "Cambios sin guardar", "Modifications non enregistrées", "Modifiche non salvate", "未保存的更改", "未儲存的變更", "Perubahan belum disimpan"]),
        "open_save" => pick(["Open Save...", "セーブを開く...", "Spielstand öffnen...", "Abrir partida...", "Ouvrir...", "Apri salvataggio...", "打开存档...", "開啟存檔...", "Buka Simpanan..."]),
        "save" => pick(["Save", "保存", "Speichern", "Guardar", "Enregistrer", "Salva", "保存", "儲存", "Simpan"]),
        "save_as" => pick(["Save As...", "名前を付けて保存...", "Speichern unter...", "Guardar como...", "Enregistrer sous...", "Salva con nome...", "另存为...", "另存新檔...", "Simpan Sebagai..."]),
        "debug_save" => pick(["DEBUG SAVE", "デバッグセーブ", "DEBUG-SPIELSTAND", "GUARDADO DEBUG", "SAUVEGARDE DEBUG", "SALVATAGGIO DEBUG", "调试存档", "除錯存檔", "SIMPANAN DEBUG"]),
        "single_file_mode" => pick(["SINGLE FILE MODE", "単一ファイルモード", "EINZELDATEI-MODUS", "MODO ARCHIVO ÚNICO", "MODE FICHIER UNIQUE", "MODALITÀ FILE SINGOLO", "单文件模式", "單一檔案模式", "MODE FILE TUNGGAL"]),

        // Empty state
        "welcome_title" => pick([
            "Welcome to Bright Shield Save Editor",
            "Bright Shield Save Editor へようこそ",
            "Willkommen bei Bright Shield Save Editor",
            "Bienvenido a Bright Shield Save Editor",
            "Bienvenue dans Bright Shield Save Editor",
            "Benvenuto in Bright Shield Save Editor",
            "欢迎使用 Bright Shield Save Editor",
            "歡迎使用 Bright Shield Save Editor",
            "Selamat Datang di Bright Shield Save Editor",
        ]),
        "welcome_desc" => pick([
            "Load a Suikoden II HD Remaster JSON save file to begin editing.\nA silent .bak backup will be created automatically in the same folder.",
            "幻想水滸伝II HDリマスターのJSONセーブファイルを読み込んで編集を開始します。\n同じフォルダに .bak バックアップが自動的に作成されます。",
            "Lade eine Suikoden II HD Remaster JSON-Spielstanddatei zum Bearbeiten.\nEine .bak-Sicherung wird automatisch im selben Ordner erstellt.",
            "Carga un archivo JSON de Suikoden II HD Remaster para empezar a editar.\nSe creará automáticamente una copia .bak en la misma carpeta.",
            "Chargez une sauvegarde JSON de Suikoden II HD Remaster pour commencer.\nUne sauvegarde .bak sera créée automatiquement dans le même dossier.",
            "Carica un file di salvataggio JSON di Suikoden II HD Remaster per iniziare.\nVerrà creato automaticamente un backup .bak nella stessa cartella.",
            "加载《幻想水浒传II HD复刻版》JSON 存档文件以开始编辑。\n系统将在同一文件夹中自动静默创建 .bak 备份。",
            "載入《幻想水滸傳II HD復刻版》JSON 存檔檔案以開始編輯。\n系統將在同一資料夾中自動靜默建立 .bak 備份。",
            "Muat file simpanan JSON Suikoden II HD Remaster untuk mulai mengedit.\nCadangan .bak akan dibuat otomatis secara diam-diam di folder yang sama.",
        ]),
        "open_save_file" => pick(["Open Save File...", "セーブファイルを開く...", "Spielstanddatei öffnen...", "Abrir archivo...", "Ouvrir un fichier...", "Apri file di salvataggio...", "打开存档文件...", "開啟存檔檔案...", "Buka File Simpanan..."]),

        // Settings
        "settings_desc" => pick([
            "Customize language, base surface, accent theme colors, and inspect game, BepInEx, and SuikodenFix detection.",
            "言語・ベース背景・アクセントカラーの設定と、ゲーム・BepInEx・SuikodenFixの検出状況を確認できます。",
            "Sprache, Hintergrund, Akzentfarben anpassen sowie Spiel-, BepInEx- und SuikodenFix-Erkennung prüfen.",
            "Personaliza el idioma, el fondo, los colores de acento y comprueba la detección del juego, BepInEx y SuikodenFix.",
            "Personnalisez la langue, l'arrière-plan, les couleurs d'accentuation et vérifiez la détection du jeu, BepInEx et SuikodenFix.",
            "Personalizza lingua, sfondo, colori d'accento e verifica il rilevamento di gioco, BepInEx e SuikodenFix.",
            "自定义语言、背景主题、强调色，并检查游戏、BepInEx 和 SuikodenFix 检测状态。",
            "自訂語言、背景主題、強調色，並檢查遊戲、BepInEx 與 SuikodenFix 偵測狀態。",
            "Sesuaikan bahasa, latar belakang, warna aksen tema, serta periksa deteksi game, BepInEx, dan SuikodenFix.",
        ]),
        "language_title" => pick(["Language", "言語", "Sprache", "Idioma", "Langue", "Lingua", "语言", "語言", "Bahasa"]),
        "language_desc" => pick([
            "Choose the display language for the interface and official Suikoden II HD Remaster character, item, gear, rune, and dish names.",
            "インターフェースおよび幻想水滸伝II HDリマスター公式のキャラクター・アイテム・装備・紋章・料理名の表示言語を選択します。",
            "Wähle die Anzeigesprache für die Oberfläche sowie offizielle Namen von Charakteren, Gegenständen, Ausrüstung, Runen und Gerichten.",
            "Elige el idioma de la interfaz y los nombres oficiales de personajes, objetos, equipo, runas y platos de Suikoden II HD Remaster.",
            "Choisissez la langue de l'interface et des noms officiels des personnages, objets, équipements, runes et plats.",
            "Scegli la lingua dell'interfaccia e dei nomi ufficiali di personaggi, oggetti, equipaggiamento, rune e piatti.",
            "选择界面显示语言以及《幻想水浒传II HD复刻版》官方角色、道具、装备、纹章与料理名称。",
            "選擇介面顯示語言以及《幻想水滸傳II HD復刻版》官方角色、道具、裝備、紋章與料理名稱。",
            "Pilih bahasa tampilan untuk antarmuka serta nama karakter, item, perlengkapan, rune, dan hidangan resmi Suikoden II HD Remaster.",
        ]),
        "base_bg_title" => pick(["Base Background", "ベース背景", "Hintergrund", "Fondo base", "Arrière-plan", "Sfondo base", "基础背景", "基礎背景", "Latar Belakang Dasar"]),
        "base_bg_desc" => pick([
            "Choose the base surface palette (Dark Navy, High Contrast Black, Dark Gray, Dark Green, Dark Purple, or Dark Red).",
            "ベースとなる背景パレットを選択します（ダークネイビー、ハイコントラストブラック、ダークグレー、ダークグリーン、ダークパープル）。",
            "Wähle die Hintergrundpalette (Dunkelblau, Kontrastreiches Schwarz, Dunkelgrau, Dunkelgrün oder Dunkellila).",
            "Elige la paleta de fondo (Azul oscuro, Negro alto contraste, Gris oscuro, Verde oscuro o Morado oscuro).",
            "Choisissez la palette d'arrière-plan (Bleu marine, Noir contraste élevé, Gris foncé, Vert foncé ou Violet foncé).",
            "Scegli la tavolozza di sfondo (Blu scuro, Nero alto contrasto, Grigio scuro, Verde scuro o Viola scuro).",
            "选择基础背景色板（深海蓝、高对比度纯黑、深灰、深绿或深紫）。",
            "選擇基礎背景色板（深海藍、高對比度純黑、深灰、深綠或深紫）。",
            "Pilih palet permukaan dasar (Biru Tua, Hitam Kontras Tinggi, Abu-abu Gelap, Hijau Gelap, Ungu Gelap, atau Merah Gelap).",
        ]),
        "accent_title" => pick(["Theme Accent Color", "アクセントカラー", "Akzentfarbe", "Color de acento", "Couleur d'accentuation", "Colore d'accento", "主题强调色", "主題強調色", "Warna Aksen Tema"]),
        "accent_desc" => pick([
            "Choose the primary highlight color used for buttons, active tabs, borders, and focus indicators.",
            "ボタン、選択中タブ、枠線、フォーカス表示に使われるメインカラーを選択します。",
            "Wähle die Hauptakzentfarbe für Schaltflächen, aktive Tabs, Rahmen und Fokusmarkierungen.",
            "Elige el color principal para botones, pestañas activas, bordes e indicadores de enfoque.",
            "Choisissez la couleur principale pour les boutons, onglets actifs, bordures et indicateurs.",
            "Scegli il colore principale per pulsanti, schede attive, bordi e indicatori di focus.",
            "选择按钮、当前标签页、边框和焦点指示器的主要强调色。",
            "選擇按鈕、目前分頁、邊框與焦點指示器的主要強調色。",
            "Pilih warna sorotan utama untuk tombol, tab aktif, bingkai, dan indikator fokus.",
        ]),
        "game_env_title" => pick(["Game & Mod Environment", "ゲーム・Mod 環境", "Spiel- & Mod-Umgebung", "Entorno del juego y mods", "Environnement jeu & mods", "Ambiente gioco e mod", "游戏与 Mod 环境", "遊戲與 Mod 環境", "Lingkungan Game & Mod"]),
        "game_location" => pick(["Game Location", "ゲームフォルダ", "Spielverzeichnis", "Ubicación del juego", "Dossier du jeu", "Percorso del gioco", "游戏目录", "遊戲目錄", "Lokasi Game"]),
        "redetect" => pick(["Re-detect", "再検出", "Neu erkennen", "Redetectar", "Redétecter", "Rileva di nuovo", "重新检测", "重新偵測", "Deteksi Ulang"]),
        "browse_game_folder" => pick(["Browse Game Folder...", "ゲームフォルダを参照...", "Spielordner wählen...", "Buscar carpeta...", "Parcourir...", "Sfoglia cartella...", "浏览游戏目录...", "瀏覽遊戲目錄...", "Pilih Folder Game..."]),
        "reset_auto_detect" => pick(["Reset to Auto-Detect", "自動検出に戻す", "Auf Automatik zurücksetzen", "Restablecer autodetección", "Réinitialiser auto-détection", "Ripristina rilevamento auto", "重置为自动检测", "重設為自動偵測", "Reset ke Deteksi Otomatis"]),
        "app_info_title" => pick(["Application Info", "アプリ情報", "Anwendungsinfo", "Información de la aplicación", "Informations", "Informazioni app", "应用信息", "應用資訊", "Info Aplikasi"]),
        "version_label" => pick(["Version:", "バージョン:", "Version:", "Versión:", "Version :", "Versione:", "版本:", "版本:", "Versi:"]),
        "settings_file_label" => pick(["Settings File:", "設定ファイル:", "Einstellungsdatei:", "Archivo de ajustes:", "Fichier de config :", "File impostazioni:", "配置文件:", "設定檔:", "File Pengaturan:"]),
        "active" => pick(["Active", "適用中", "Aktiv", "Activo", "Actif", "Attivo", "当前使用", "目前使用", "Aktif"]),
        "select" => pick(["Select", "選択", "Auswählen", "Seleccionar", "Sélectionner", "Seleziona", "选择", "選擇", "Pilih"]),
        "installed" => pick(["Installed", "導入済み", "Installiert", "Instalado", "Installé", "Installato", "已安装", "已安裝", "Terpasang"]),
        "not_installed" => pick(["Not Installed", "未導入", "Nicht installiert", "No instalado", "Non installé", "Non installato", "未安装", "未安裝", "Belum Terpasang"]),
        "missing" => pick(["Missing", "未検出", "Fehlt", "Falta", "Manquant", "Mancante", "缺失", "缺失", "Hilang"]),
        "found" => pick(["Found", "検出済み", "Gefunden", "Encontrado", "Trouvé", "Trovato", "已找到", "已找到", "Ditemukan"]),
        "not_found" => pick(["Not Found", "未検出", "Nicht gefunden", "No encontrado", "Introuvable", "Non trovato", "未找到", "未找到", "Tidak Ditemukan"]),
        "enabled" => pick(["Enabled", "有効", "Aktiviert", "Activado", "Activé", "Abilitato", "已启用", "已啟用", "Aktif"]),
        "disabled" => pick(["Disabled", "無効", "Deaktiviert", "Desactivado", "Désactivé", "Disabilitato", "已禁用", "已停用", "Nonaktif"]),
        "manual_path" => pick(["Manual Path", "手動指定", "Manueller Pfad", "Ruta manual", "Chemin manuel", "Percorso manuale", "手动路径", "手動路徑", "Jalur Manual"]),
        "auto_detected" => pick(["Auto-Detected", "自動検出", "Automatisch erkannt", "Autodetectado", "Auto-détecté", "Rilevato auto", "自动检测", "自動偵測", "Deteksi Otomatis"]),
        "required" => pick(["REQUIRED", "必須", "ERFORDERLICH", "REQUERIDO", "REQUIS", "RICHIESTO", "必需", "必需", "WAJIB"]),
        "env_req_title" => pick(["BepInEx & SuikodenFix Required", "BepInEx と SuikodenFix が必要です", "BepInEx & SuikodenFix erforderlich", "Se requiere BepInEx y SuikodenFix", "BepInEx et SuikodenFix requis", "BepInEx e SuikodenFix richiesti", "需要 BepInEx 与 SuikodenFix", "需要 BepInEx 與 SuikodenFix", "BepInEx & SuikodenFix Diperlukan"]),
        "game_folder" => pick(["Game Folder:", "ゲームフォルダ:", "Spielordner:", "Carpeta del juego:", "Dossier du jeu :", "Cartella gioco:", "游戏目录:", "遊戲目錄:", "Folder Game:"]),
        "recheck" => pick(["Re-check", "再確認", "Neu prüfen", "Comprobar", "Revérifier", "Ricontrolla", "重新检查", "重新檢查", "Periksa Ulang"]),

        // Saves browser
        "saves_title" => pick(["Suikoden II Decrypted Saves", "幻想水滸伝II 復号セーブ一覧", "Suikoden II Entschlüsselte Spielstände", "Partidas descifradas de Suikoden II", "Sauvegardes déchiffrées Suikoden II", "Salvataggi decifrati Suikoden II", "幻想水浒传II 解密存档", "幻想水滸傳II 解密存檔", "Simpanan Terdekripsi Suikoden II"]),
        "found_suffix" => pick(["Found", "件", "Gefunden", "Encontradas", "Trouvées", "Trovati", "个存档", "個存檔", "Ditemukan"]),
        "refresh" => pick(["Refresh", "更新", "Aktualisieren", "Actualizar", "Actualiser", "Aggiorna", "刷新", "重新整理", "Segarkan"]),
        "open_single_file" => pick(["Open Single File...", "単一ファイルを開く...", "Einzeldatei öffnen...", "Abrir archivo...", "Ouvrir un fichier...", "Apri file singolo...", "打开单个文件...", "開啟單一檔案...", "Buka File Tunggal..."]),
        "search_saves_placeholder" => pick(["Search by filename, slot #, hero, or castle...", "ファイル名・スロット番号・主人公・本拠地名で検索...", "Nach Dateiname, Slot #, Held oder Burg suchen...", "Buscar por archivo, ranura, héroe o castillo...", "Rechercher par fichier, slot, héros ou château...", "Cerca per file, slot, eroe o castello...", "按文件名、槽位号、主角或城名搜索...", "按檔名、槽位號、主角或城名搜尋...", "Cari berdasarkan nama file, # slot, pahlawan, atau kastil..."]),
        "sort" => pick(["Sort:", "並び替え:", "Sortieren:", "Ordenar:", "Trier :", "Ordina:", "排序:", "排序:", "Urutkan:"]),
        "most_recent" => pick(["Most Recent", "更新日時順", "Neueste", "Más reciente", "Plus récent", "Più recenti", "最近修改", "最近修改", "Terbaru"]),
        "slot_num" => pick(["Slot #", "スロット順", "Slot #", "Ranura #", "Slot #", "Slot #", "槽位号", "槽位號", "Slot #"]),
        "loaded_badge" => pick(["LOADED", "読込中", "GELADEN", "CARGADO", "CHARGÉ", "CARICATO", "已加载", "已載入", "DIMUAT"]),
        "time_label" => pick(["Time", "プレイ時間", "Zeit", "Tiempo", "Temps", "Tempo", "时间", "時間", "Waktu"]),
        "potch_label" => pick(["Potch", "ポッチ", "Potch", "Potch", "Potch", "Potch", "波奇", "波奇", "Potch"]),
        "stars_label" => pick(["Stars", "宿星", "Sterne", "Estrellas", "Étoiles", "Stelle", "宿星", "宿星", "Bintang"]),
        "create_snapshot" => pick(["Full Snapshot (.zip)", "全セーブZIPバックアップ", "Voll-Snapshot (.zip)", "Copia completa (.zip)", "Snapshot complet (.zip)", "Snapshot completo (.zip)", "全存档快照 (.zip)", "全存檔快照 (.zip)", "Snapshot Penuh (.zip)"]),
        "snapshots_title" => pick(["Full Backup Snapshots (.zip)", "全セーブ スナップショット (.zip)", "Vollständige Snapshots (.zip)", "Copias completas (.zip)", "Snapshots complets (.zip)", "Snapshot completi (.zip)", "完整备份快照 (.zip)", "完整備份快照 (.zip)", "Snapshot Cadangan Penuh (.zip)"]),
        "restore_bak" => pick(["Restore .bak", ".bakを復元", ".bak wiederherstellen", "Restaurar .bak", "Restaurer .bak", "Ripristina .bak", "恢复 .bak", "還原 .bak", "Pulihkan .bak"]),
        "restore_all" => pick(["Restore All", "すべて復元", "Alle wiederherstellen", "Restaurar todo", "Tout restaurer", "Ripristina tutto", "全部恢复", "全部還原", "Pulihkan Semua"]),
        "dismiss" => pick(["Dismiss", "閉じる", "Schließen", "Ocultar", "Fermer", "Chiudi", "知道了", "知道了", "Tutup"]),

        // Inventory & Modal
        "all" => pick(["All", "すべて", "Alle", "Todo", "Tout", "Tutti", "全部", "全部", "Semua"]),
        "close" => pick(["Close", "閉じる", "Schließen", "Cerrar", "Fermer", "Chiudi", "关闭", "關閉", "Tutup"]),
        "cancel" => pick(["Cancel", "キャンセル", "Abbrechen", "Cancelar", "Annuler", "Annulla", "取消", "取消", "Batal"]),
        "clear_slot_empty" => pick(["Clear Slot (Set Empty)", "スロットを空にする", "Slot leeren", "Vaciar ranura", "Vider l'emplacement", "Svuota slot", "清空槽位", "清空槽位", "Kosongkan Slot"]),
        "no_items_match" => pick(["No items match your search.", "一致するアイテムがありません。", "Keine passenden Gegenstände gefunden.", "No hay objetos que coincidan.", "Aucun objet correspondant.", "Nessun oggetto trovato.", "没有匹配的道具。", "沒有符合的道具。", "Tidak ada item yang cocok dengan pencarian Anda."]),
        "search_items_placeholder" => pick(["Search item by name or ID...", "アイテム名またはIDで検索...", "Gegenstand nach Name oder ID suchen...", "Buscar objeto por nombre o ID...", "Rechercher par nom ou ID...", "Cerca oggetto per nome o ID...", "按名称或 ID 搜索道具...", "按名稱或 ID 搜尋道具...", "Cari item berdasarkan nama atau ID..."]),
        "add_item_empty" => pick(["+ Add Item to Empty Slot", "+ 空きスロットに追加", "+ In leeren Slot einfügen", "+ Añadir a ranura vacía", "+ Ajouter à un slot vide", "+ Aggiungi a slot vuoto", "+ 添加到空槽位", "+ 新增至空槽位", "+ Tambah Item ke Slot Kosong"]),
        "add_item" => pick(["+ Add Item", "+ 追加", "+ Hinzufügen", "+ Añadir", "+ Ajouter", "+ Aggiungi", "+ 添加", "+ 新增", "+ Tambah Item"]),
        "change" => pick(["Change...", "変更...", "Ändern...", "Cambiar...", "Changer...", "Cambia...", "更改...", "變更...", "Ubah..."]),
        "copy" => pick(["Copy", "コピー", "Kopieren", "Copiar", "Copier", "Copia", "复制", "複製", "Salin"]),
        "paste" => pick(["Paste", "貼付", "Einfügen", "Pegar", "Coller", "Incolla", "粘贴", "貼上", "Tempel"]),
        "paste_to_empty" => pick(["+ Paste to Empty", "+ 空きに貼付", "+ In leeren Slot", "+ Pegar en vacío", "+ Coller (vide)", "+ Incolla (vuoto)", "+ 粘贴到空位", "+ 貼上至空位", "+ Tempel ke Kosong"]),
        "clear" => pick(["Clear", "消去", "Leeren", "Limpiar", "Vider", "Svuota", "清空", "清空", "Hapus"]),
        "empty_slot" => pick(["Empty Slot", "空きスロット", "Leerer Slot", "Ranura vacía", "Emplacement vide", "Slot vuoto", "空槽位", "空槽位", "Slot Kosong"]),
        "slot" => pick(["Slot", "枠", "Slot", "Ranura", "Slot", "Slot", "槽位", "槽位", "Slot"]),
        "item" => pick(["Item", "アイテム", "Gegenstand", "Objeto", "Objet", "Oggetto", "道具", "道具", "Item"]),
        "qty_type" => pick(["Qty / Type", "個数 / 種別", "Menge / Typ", "Cant. / Tipo", "Qté / Type", "Qtà / Tipo", "数量 / 类型", "數量 / 類型", "Jml / Tipe"]),
        "actions" => pick(["Actions", "操作", "Aktionen", "Acciones", "Actions", "Azioni", "操作", "操作", "Aksi"]),
        "occupied" => pick(["Occupied", "使用中", "Belegt", "Ocupados", "Occupés", "Occupati", "已占用", "已佔用", "Terisi"]),
        "slots" => pick(["slots", "枠", "Slots", "ranuras", "emplacements", "slot", "槽位", "槽位", "slot"]),
        "filter_slots_placeholder" => pick(["Filter slots by item name or slot #...", "アイテム名や枠番号で絞り込み...", "Slots nach Name oder # filtern...", "Filtrar ranuras por nombre o #...", "Filtrer par nom ou n° de slot...", "Filtra slot per nome o #...", "按名称或槽位号筛选...", "按名稱或槽位號篩選...", "Filter slot berdasarkan nama item atau # slot..."]),

        // Item Categories
        "cat_item" => pick(["Item (1–9)", "道具 (1–9)", "Gegenstand (1–9)", "Objeto (1–9)", "Objet (1–9)", "Oggetto (1–9)", "道具 (1–9)", "道具 (1–9)", "Item (1–9)"]),
        "cat_gear" => pick(["Gear (16)", "装備 (16)", "Ausrüstung (16)", "Equipo (16)", "Équipement (16)", "Equip. (16)", "装备 (16)", "裝備 (16)", "Perlengkapan (16)"]),
        "cat_rune" => pick(["Rune (32)", "紋章 (32)", "Rune (32)", "Runa (32)", "Rune (32)", "Runa (32)", "纹章 (32)", "紋章 (32)", "Rune (32)"]),
        "cat_farm" => pick(["Farm (48)", "農園 (48)", "Farm (48)", "Granja (48)", "Ferme (48)", "Fattoria (48)", "农场 (48)", "農場 (48)", "Kebun (48)"]),
        "cat_trade" => pick(["Trade (64)", "交易 (64)", "Handel (64)", "Comercio (64)", "Commerce (64)", "Commercio (64)", "交易 (64)", "交易 (64)", "Dagang (64)"]),
        "cat_base" => pick(["Base (80)", "本拠地 (80)", "Burg (80)", "Base (80)", "Base (80)", "Base (80)", "本据地 (80)", "本據地 (80)", "Markas (80)"]),
        "cat_food" => pick(["Food (96+)", "料理 (96+)", "Essen (96+)", "Comida (96+)", "Cuisine (96+)", "Cibo (96+)", "料理 (96+)", "料理 (96+)", "Makanan (96+)"]),

        // Short category badges
        "badge_empty" => pick(["Empty", "空", "Leer", "Vacío", "Vide", "Vuoto", "空", "空", "Kosong"]),
        "badge_item" => pick(["Item", "道具", "Item", "Objeto", "Objet", "Ogg.", "道具", "道具", "Item"]),
        "badge_gear" => pick(["Gear", "装備", "Ausr.", "Equipo", "Équip.", "Equip.", "装备", "裝備", "Gear"]),
        "badge_rune" => pick(["Rune", "紋章", "Rune", "Runa", "Rune", "Runa", "纹章", "紋章", "Rune"]),
        "badge_farm" => pick(["Farm", "農園", "Farm", "Granja", "Ferme", "Fatt.", "农场", "農場", "Kebun"]),
        "badge_trade" => pick(["Trade", "交易", "Handel", "Com.", "Comm.", "Comm.", "交易", "交易", "Dagang"]),
        "badge_base" => pick(["Base", "本拠", "Burg", "Base", "Base", "Base", "本据", "本據", "Markas"]),
        "badge_food" => pick(["Food", "料理", "Essen", "Comida", "Plat", "Cibo", "料理", "料理", "Makanan"]),
        "badge_other" => pick(["Other", "その他", "Sonst.", "Otro", "Autre", "Altro", "其他", "其他", "Lainnya"]),

        // Inventory headers
        "party_bag_title" => pick(["Party Bag Inventory", "パーティ持ち物", "Gruppen-Inventar", "Inventario del grupo", "Inventaire d'équipe", "Inventario gruppo", "队伍背包物品", "隊伍背包物品", "Inventaris Tas Party"]),
        "warehouse_title" => pick(["Barbara's Castle Warehouse Storage", "バーバラの倉庫", "Barbaras Burglager", "Almacén de Barbara", "Entrepôt de Barbara", "Magazzino di Barbara", "芭芭拉的本据地仓库", "芭芭拉的本據地倉庫", "Gudang Kastil Barbara"]),

        // General view
        "general_title" => pick(["General Save Overview", "セーブ全般", "Allgemeine Übersicht", "Resumen general", "Aperçu général", "Panoramica generale", "常规存档概览", "一般存檔概覽", "Ringkasan Simpanan Umum"]),
        "active_party" => pick(["Active Party & Convoy", "パーティメンバー＆同行者", "Aktive Gruppe & Begleiter", "Grupo activo y escolta", "Équipe active et convoi", "Gruppo attivo e scorta", "当前队伍与随行人员", "目前隊伍與隨行人員", "Party Aktif & Pengawal"]),
        "identity_names" => pick(["Identity & Names", "名前・基本情報", "Identität & Namen", "Identidad y nombres", "Identité et noms", "Identità e nomi", "名称与身份", "名稱與身分", "Identitas & Nama"]),
        "resources_castle" => pick(["Resources & Castle Status", "所持金・本拠地ステータス", "Ressourcen & Burgstatus", "Recursos y estado del castillo", "Ressources et château", "Risorse e stato castello", "资源与本据地状态", "資源與本據地狀態", "Sumber Daya & Status Kastil"]),
        "hero_name_s2" => pick(["Hero Name (S2)", "主人公名 (S2)", "Heldenname (S2)", "Nombre del héroe (S2)", "Nom du héros (S2)", "Nome eroe (S2)", "主角名称 (S2)", "主角名稱 (S2)", "Nama Pahlawan (S2)"]),
        "hero_name_real" => pick(["Hero Name (Real)", "主人公名 (本名)", "Heldenname (Echt)", "Nombre real", "Vrai nom du héros", "Nome reale eroe", "主角真名", "主角真名", "Nama Pahlawan (Asli)"]),
        "castle_name" => pick(["Castle Name", "本拠地名", "Burgname", "Nombre del castillo", "Nom du château", "Nome castello", "本据地名称", "本據地名稱", "Nama Kastil"]),
        "army_name" => pick(["Army Name", "解放軍名", "Armeename", "Nombre del ejército", "Nom de l'armée", "Nome esercito", "军队名称", "軍隊名稱", "Nama Pasukan"]),
        "potch_gold" => pick(["Potch (Gold)", "ポッチ (所持金)", "Potch (Gold)", "Potch (Oro)", "Potch (Or)", "Potch (Oro)", "波奇 (金钱)", "波奇 (金錢)", "Potch (Uang)"]),
        "escaped_battles" => pick(["Escaped Battles", "逃走回数", "Geflohene Kämpfe", "Batallas escapadas", "Combats fuis", "Battaglie fuggite", "逃跑次数", "逃跑次數", "Pertarungan Kabur"]),
        "castle_level" => pick(["Castle Level", "本拠地レベル", "Burgstufe", "Nivel del castillo", "Niveau du château", "Livello castello", "本据地等级", "本據地等級", "Level Kastil"]),
        "blacksmith_level" => pick(["Blacksmith Level", "鍛冶屋レベル", "Schmiedestufe", "Nivel de herrería", "Niveau de forge", "Livello fabbro", "铁匠铺等级", "鐵匠鋪等級", "Level Pandai Besi"]),
        "popularity" => pick(["Popularity", "人気度", "Beliebtheit", "Popularidad", "Popularité", "Popolarità", "人气度", "人氣度", "Popularitas"]),
        "bath_house_level" => pick(["Bath House Level", "風呂レベル", "Badehausstufe", "Nivel de baños", "Niveau des bains", "Livello terme", "澡堂等级", "澡堂等級", "Level Pemandian"]),

        // Generic values
        "none" => pick(["None", "なし", "Keine", "Ninguno", "Aucun", "Nessuno", "无", "無", "Tidak Ada"]),
        "empty" => pick(["(Empty)", "(空き)", "(Leer)", "(Vacío)", "(Vide)", "(Vuoto)", "(空)", "(空)", "(Kosong)"]),
        "unknown" => pick(["Unknown", "不明", "Unbekannt", "Desconocido", "Inconnu", "Sconosciuto", "未知", "未知", "Tidak Diketahui"]),
        "warning" => pick(["Warning", "注意", "Warnung", "Advertencia", "Avertissement", "Avviso", "警告", "警告", "Peringatan"]),
        "clear_all" => pick(["Clear All", "すべて解除", "Alle leeren", "Limpiar todo", "Tout effacer", "Cancella tutto", "全部清除", "全部清除", "Hapus Semua"]),

        // Recruits view
        "recruits_header" => pick(["Recruits (108 Stars & Extras)", "仲間一覧 (108星・その他)", "Rekruten (108 Sterne & Extras)", "Reclutados (108 Estrellas y extras)", "Recrues (108 Étoiles et extras)", "Reclute (108 Stelle ed extra)", "已招募角色 (108星与额外角色)", "已招募角色 (108星與額外角色)", "Rekrutan (108 Bintang & Ekstra)"]),
        "recruitment_mods" => pick(["Recruitment Mods:", "仲間Mod設定:", "Rekrutierungs-Mods:", "Mods de reclutamiento:", "Mods de recrutement :", "Mod reclutamento:", "招募 Mod:", "招募 Mod:", "Mod Rekrutmen:"]),
        "search_char_placeholder" => pick(["Search character by name or ID...", "キャラクター名またはIDで検索...", "Charaktername oder ID suchen...", "Buscar personaje por nombre o ID...", "Rechercher un personnage par nom ou ID...", "Cerca personaggio per nome o ID...", "按角色名或 ID 搜索...", "按角色名或 ID 搜尋...", "Cari karakter berdasarkan nama atau ID..."]),
        "filter_recruited" => pick(["Recruited", "仲間済み", "Rekrutiert", "Reclutado", "Recruté", "Reclutato", "已招募", "已招募", "Direkrut"]),
        "filter_spoke_to" => pick(["Spoke To", "会話済み", "Angesprochen", "Hablado", "Parlé", "Parlato", "已对话", "已對話", "Sudah Bicara"]),
        "filter_not_recruited" => pick(["Not Recruited", "未加入", "Nicht rekrutiert", "No reclutado", "Non recruté", "Non reclutato", "未招募", "未招募", "Belum Direkrut"]),
        "filter_deceased_leave" => pick(["Deceased / Leave", "戦死・離脱", "Gefallen / Weg", "Caído / Ausente", "Mort / Absent", "Caduto / Assente", "阵亡 / 离队", "陣亡 / 離隊", "Gugur / Pergi"]),
        "status_not_recruited" => pick(["0 - Not Recruited", "0 - 未加入", "0 - Nicht rekrutiert", "0 - No reclutado", "0 - Non recruté", "0 - Non reclutato", "0 - 未招募", "0 - 未招募", "0 - Belum Direkrut"]),
        "status_spoke_to" => pick(["1 - Spoke To", "1 - 会話済み", "1 - Angesprochen", "1 - Hablado", "1 - Parlé", "1 - Parlato", "1 - 已对话", "1 - 已對話", "1 - Sudah Bicara"]),
        "status_auto_join" => pick(["70 - Auto Join", "70 - 自動加入", "70 - Auto-Beitritt", "70 - Unión automática", "70 - Rejoint auto", "70 - Unione auto", "70 - 自动加入", "70 - 自動加入", "70 - Gabung Otomatis"]),
        "status_recruited" => pick(["71 - Recruited", "71 - 仲間済み", "71 - Rekrutiert", "71 - Reclutado", "71 - Recruté", "71 - Reclutato", "71 - 已招募", "71 - 已招募", "71 - Direkrut"]),
        "status_event_locked" => pick(["86 - Event Locked", "86 - イベント固定", "86 - Event-gesperrt", "86 - Bloqueado por evento", "86 - Verrouillé (événement)", "86 - Bloccato (evento)", "86 - 剧情锁定", "86 - 劇情鎖定", "86 - Terkunci Event"]),
        "status_deceased" => pick(["212 - Deceased", "212 - 戦死", "212 - Gefallen", "212 - Caído", "212 - Décédé", "212 - Caduto", "212 - 阵亡", "212 - 陣亡", "212 - Gugur"]),
        "status_on_leave" => pick(["213 - On Leave", "213 - 離脱中", "213 - Abwesend", "213 - Ausente", "213 - Absent", "213 - Assente", "213 - 暂时离队", "213 - 暫時離隊", "213 - Sedang Pergi"]),

        // Combatants view
        "battle_roster" => pick(["Battle Roster (1–83)", "戦闘メンバー (1–83)", "Kampfaufstellung (1–83)", "Lista de combate (1–83)", "Combattants (1–83)", "Combattenti (1–83)", "战斗角色列表 (1–83)", "戰鬥角色列表 (1–83)", "Daftar Petarung (1–83)"]),
        "filter_char_placeholder" => pick(["Filter character...", "キャラクターを絞り込み...", "Charakter filtern...", "Filtrar personaje...", "Filtrer un personnage...", "Filtra personaggio...", "筛选角色...", "篩選角色...", "Filter karakter..."]),
        "restore_hp_mp" => pick(["Restore HP & Max MP", "HP・MP全回復", "HP & Max. MP heilen", "Restaurar PV y PM", "Restaurer PV et PM", "Ripristina PV e PM", "恢复 HP 与最大 MP", "恢復 HP 與最大 MP", "Pulihkan HP & MP Maks"]),
        "set_lv99_weapon" => pick(["Set Lv 99 & Max Weapon (16)", "Lv99＆武器Lv16に設定", "Lv 99 & Waffe Max (16)", "Nv 99 y Arma Máx (16)", "Niv 99 & Arme Max (16)", "Lv 99 & Arma Max (16)", "设为 Lv99 与武器满级 (16)", "設為 Lv99 與武器滿級 (16)", "Atur Lv 99 & Senjata Maks (16)"]),
        "level_hp_weapon" => pick(["Level, HP & Weapon", "レベル・HP・武器", "Level, HP & Waffe", "Nivel, PV y arma", "Niveau, PV et arme", "Livello, PV e arma", "等级、HP 与武器", "等級、HP 與武器", "Level, HP & Senjata"]),
        "weapon_rune" => pick(["Weapon Rune", "武器の紋章", "Waffenrune", "Runa de arma", "Rune d'arme", "Runa arma", "武器纹章", "武器紋章", "Rune Senjata"]),
        "base_stats" => pick(["Base Stats (para)", "基本ステータス (para)", "Basiswerte (para)", "Estadísticas base (para)", "Stats de base (para)", "Statistiche base (para)", "基础属性 (para)", "基礎屬性 (para)", "Stat Dasar (para)"]),
        "rune_mp" => pick(["Rune Magic Points (mp[0..3])", "紋章魔法回数 (mp[0..3])", "Runen-Magiepunkte (mp[0..3])", "Puntos de magia (mp[0..3])", "Points de magie (mp[0..3])", "Punti magia (mp[0..3])", "纹章魔法点数 (mp[0..3])", "紋章魔法點數 (mp[0..3])", "Poin Sihir Rune (mp[0..3])"]),
        "equipped_runes" => pick(["Equipped Runes (mon_eqp)", "装備中の紋章 (mon_eqp)", "Angelegte Runen (mon_eqp)", "Runas equipadas (mon_eqp)", "Runes équipées (mon_eqp)", "Rune equipaggiate (mon_eqp)", "已装备纹章 (mon_eqp)", "已裝備紋章 (mon_eqp)", "Rune Terpasang (mon_eqp)"]),
        "equipped_armor" => pick(["Equipped Armor (bogu_eqp)", "装備中の防具 (bogu_eqp)", "Angelegte Rüstung (bogu_eqp)", "Armadura equipada (bogu_eqp)", "Armure équipée (bogu_eqp)", "Armatura equipaggiata (bogu_eqp)", "已装备防具 (bogu_eqp)", "已裝備防具 (bogu_eqp)", "Armor Terpasang (bogu_eqp)"]),
        "helmet_head" => pick(["Helmet / Head", "頭装備", "Helm / Kopf", "Casco / Cabeza", "Casque / Tête", "Elmo / Testa", "头盔 / 头部", "頭盔 / 頭部", "Helm / Kepala"]),
        "armor_body" => pick(["Armor / Body", "体装備", "Rüstung / Körper", "Armadura / Cuerpo", "Armure / Corps", "Armatura / Corpo", "护甲 / 身体", "護甲 / 身體", "Armor / Tubuh"]),
        "shield_slot" => pick(["Shield", "盾", "Schild", "Escudo", "Bouclier", "Scudo", "盾牌", "盾牌", "Perisai"]),
        "accessories_battle_items" => pick(["Accessories & Battle Items (item_eqp[0..2])", "アクセサリー・戦闘道具 (item_eqp[0..2])", "Accessoires & Kampfgegenstände (item_eqp[0..2])", "Accesorios y objetos de combate (item_eqp[0..2])", "Accessoires et objets de combat (item_eqp[0..2])", "Accessori e oggetti battaglia (item_eqp[0..2])", "饰品与战斗道具 (item_eqp[0..2])", "飾品與戰鬥道具 (item_eqp[0..2])", "Aksesori & Item Pertarungan (item_eqp[0..2])"]),

        // Castle view
        "castle_facilities_header" => pick(["Castle Facilities & Upgrades", "本拠地施設・アップグレード", "Burganlagen & Upgrades", "Instalaciones del castillo", "Installations du château", "Strutture del castello", "本据地设施与升级", "本據地設施與升級", "Fasilitas & Peningkatan Kastil"]),
        "tessai_hammers" => pick(["Tessai's Blacksmith Hammers (event_flag[143] Bits 3–6)", "テッサイのハンマー (event_flag[143] Bits 3–6)", "Tessais Schmiedehämmer (event_flag[143] Bits 3–6)", "Martillos de Tessai (event_flag[143] Bits 3–6)", "Marteaux de Tessai (event_flag[143] Bits 3–6)", "Martelli di Tessai (event_flag[143] Bits 3–6)", "铁斋的锻造锤 (event_flag[143] Bits 3–6)", "鐵齋的鍛造鎚 (event_flag[143] Bits 3–6)", "Palu Pandai Besi Tessai (event_flag[143] Bits 3–6)"]),
        "yuzu_pasture" => pick(["Livestock Delivered to Castle Pasture (Yuzu)", "ユズの牧場・家畜", "Vieh auf der Burgweide (Yuzu)", "Ganado entregado a Yuzu", "Bétail livré à Yuzu", "Bestiame consegnato a Yuzu", "柚子的本据地牧场", "柚子的本據地牧場", "Ternak Padang Rumput Kastil (Yuzu)"]),
        "tony_farm" => pick(["Tony's Vegetable Farm (food_num[0..3])", "トニーの畑 (food_num[0..3])", "Tonys Gemüsefarm (food_num[0..3])", "Granja de Tony (food_num[0..3])", "Ferme de Tony (food_num[0..3])", "Fattoria di Tony (food_num[0..3])", "托尼的菜园 (food_num[0..3])", "托尼的菜園 (food_num[0..3])", "Kebun Sayur Tony (food_num[0..3])"]),
        "tenkou_windows" => pick(["Tenkou's Window Sets & Frame Customization", "テンコウのウィンドウセット", "Tenkous Fenstersets", "Conjuntos de ventana de Tenkou", "Fenêtres de Tenkou", "Set finestre di Tenkou", "天光窗口样式与边框设置", "天光視窗樣式與邊框設定", "Set Jendela Tenkou"]),
        "connell_sounds" => pick(["Connell's Sound Sets & Audio Customization", "コーネルのサウンドセット", "Connells Soundsets", "Conjuntos de sonido de Connell", "Ensembles sonores de Connell", "Set sonori di Connell", "康奈尔音效套装设置", "康奈爾音效套裝設定", "Set Suara Connell"]),
        "yamkoo_fishing" => pick(["Yam Koo's Fishing Record Board (tsuri_data)", "ヤム・クーの釣り記録 (tsuri_data)", "Yam Koos Angelrekorde (tsuri_data)", "Récords de pesca de Yam Koo (tsuri_data)", "Records de pêche de Yam Koo (tsuri_data)", "Record di pesca di Yam Koo (tsuri_data)", "亚姆库的钓鱼记录 (tsuri_data)", "亞姆庫的釣魚記錄 (tsuri_data)", "Papan Rekor Memancing Yam Koo (tsuri_data)"]),
        "suggestion_box" => pick(["Castle Suggestion Box (Meyasubako / meyasu_data)", "本拠地の目安箱 (meyasu_data)", "Kummerkasten der Burg (meyasu_data)", "Buzón de sugerencias (meyasu_data)", "Boîte à suggestions (meyasu_data)", "Cassetta suggerimenti (meyasu_data)", "本据地意见箱 (meyasu_data)", "本據地意見箱 (meyasu_data)", "Kotak Saran Kastil (meyasu_data)"]),

        // Cooking view
        "cooking_header" => pick(["Cooking & Hai Yo's Restaurant", "料理・ハイ・ヨーのレストラン", "Kochen & Hai Yos Restaurant", "Cocina y restaurante de Hai Yo", "Cuisine et restaurant de Hai Yo", "Cucina e ristorante di Hai Yo", "料理与海约餐厅", "料理與海約餐廳", "Memasak & Restoran Hai Yo"]),
        "cookoff_won" => pick(["Cook-Off Battles Won", "料理対決の勝利数", "Gewonnene Kochduelle", "Duelos de cocina ganados", "Duels culinaires gagnés", "Sfide culinarie vinte", "料理对战胜场", "料理對戰勝場", "Pertandingan Memasak Dimenangkan"]),
        "ingredient_stock" => pick(["Hai Yo's Ingredient Stock (Max 3)", "ハイ・ヨーの食材在庫 (最大3)", "Hai Yos Zutatenvorrat (Max 3)", "Ingredientes de Hai Yo (Máx 3)", "Stock d'ingrédients de Hai Yo (Max 3)", "Scorta ingredienti di Hai Yo (Max 3)", "海约食材库存 (最大 3)", "海約食材庫存 (最大 3)", "Stok Bahan Hai Yo (Maks 3)"]),
        "restaurant_menu" => pick(["Castle Restaurant Menu (food_menu[0..6])", "本拠地レストランメニュー (food_menu[0..6])", "Restaurant-Speisekarte (food_menu[0..6])", "Menú del restaurante (food_menu[0..6])", "Menu du restaurant (food_menu[0..6])", "Menu del ristorante (food_menu[0..6])", "本据地餐厅菜单 (food_menu[0..6])", "本據地餐廳菜單 (food_menu[0..6])", "Menu Restoran Kastil (food_menu[0..6])"]),
        "kitchen_seasonings" => pick(["Hai Yo's Kitchen Seasonings (taste_flag)", "ハイ・ヨーの調味料 (taste_flag)", "Hai Yos Gewürze (taste_flag)", "Condimentos de Hai Yo (taste_flag)", "Assaisonnements de Hai Yo (taste_flag)", "Condimenti di Hai Yo (taste_flag)", "海约厨房调味料 (taste_flag)", "海約廚房調味料 (taste_flag)", "Bumbu Dapur Hai Yo (taste_flag)"]),

        // Investigations view
        "investigations_header" => pick(["Richmond's Detective Investigations", "リッチモンドの探偵調査", "Richmonds Detektiv-Ermittlungen", "Investigaciones de Richmond", "Enquêtes de Richmond", "Indagini di Richmond", "里士满侦探调查", "里士滿偵探調查", "Investigasi Detektif Richmond"]),
        "active_investigation" => pick(["Active Richmond Investigation (tantei_cano & tantei_ca_lv)", "進行中の調査 (tantei_cano & tantei_ca_lv)", "Aktive Ermittlung (tantei_cano & tantei_ca_lv)", "Investigación activa (tantei_cano & tantei_ca_lv)", "Enquête active (tantei_cano & tantei_ca_lv)", "Indagine attiva (tantei_cano & tantei_ca_lv)", "当前进行的调查 (tantei_cano & tantei_ca_lv)", "目前進行的調查 (tantei_cano & tantei_ca_lv)", "Investigasi Aktif (tantei_cano & tantei_ca_lv)"]),
        "unlock_all_clues" => pick(["Unlock All Clues", "全情報を解放", "Alle Hinweise freischalten", "Desbloquear todas las pistas", "Débloquer tous les indices", "Sblocca tutti gli indizi", "解锁全部情报", "解鎖全部情報", "Buka Semua Petunjuk"]),

        // Experimental & Data Values
        "experimental_header" => pick(["Experimental: World Chests, Story Flags & Castle Flags", "実験的: 宝箱・ストーリーフラグ・本拠地フラグ", "Experimentell: Truhen, Story- & Burg-Flags", "Experimental: Cofres, historia y banderas", "Expérimental : Coffres et drapeaux", "Sperimentale: Forzieri e flag", "实验功能: 宝箱、剧情与本据地标志", "實驗功能: 寶箱、劇情與本據地旗標", "Eksperimental: Peti, Bendera Cerita & Kastil"]),
        "visited_towns_header" => pick(["Visited Towns & Viki Teleport Flags (town_flag[0..70])", "訪問済み町・ビッキー転送フラグ (town_flag[0..70])", "Besuchte Städte & Viki-Teleport (town_flag[0..70])", "Pueblos visitados y teletransporte de Viki (town_flag[0..70])", "Villes visitées et téléportation de Viki (town_flag[0..70])", "Città visitate e teletrasporto di Viki (town_flag[0..70])", "已访问城镇与薇琪传送标志 (town_flag[0..70])", "已造訪城鎮與薇琪傳送旗標 (town_flag[0..70])", "Kota Dikunjungi & Teleport Viki (town_flag[0..70])"]),
        "data_values_header" => pick(["Reference Data Values", "リファレンスデータ一覧", "Referenz-Datenwerte", "Valores de datos de referencia", "Valeurs de référence", "Valori dati di riferimento", "参考数据表", "參考資料表", "Nilai Data Referensi"]),
        "search_ref_data" => pick(["Search reference data by ID, name, or attribute...", "ID・名前・属性で検索...", "Nach ID, Name oder Attribut suchen...", "Buscar por ID, nombre o atributo...", "Rechercher par ID, nom ou attribut...", "Cerca per ID, nome o attributo...", "按 ID、名称或属性搜索...", "按 ID、名稱或屬性搜尋...", "Cari data referensi berdasarkan ID, nama, atau atribut..."]),

        _ => "",
    }
}
