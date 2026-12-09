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
    runes: HashMap<i64, String>,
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
        runes: parse_id_map(obj, "runes"),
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

pub fn localized_rune(id: i64) -> Option<&'static str> {
    current_locale_gamedata()?.runes.get(&id).map(String::as_str)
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
        "tab_combatants" => pick(["Combatants", "戦闘メンバー", "Kämpfer", "Combatientes", "Combattants", "Combattenti", "战斗角色", "戰鬥角色", "Petarung"]),
        "tab_stars" => pick(["Recruits", "仲間", "Rekruten", "Reclutados", "Recrues", "Reclute", "已招募", "已招募", "Rekrutan"]),
        "tab_warehouse" => pick(["Warehouse", "倉庫", "Lagerhaus", "Almacén", "Entrepôt", "Magazzino", "仓库", "倉庫", "Gudang"]),
        "tab_castle" => pick(["Castle", "本拠地", "Burg", "Castillo", "Château", "Castello", "本据地", "本據地", "Kastil"]),
        "tab_flags" => pick(["Event Flags", "イベントフラグ", "Event-Flags", "Banderas de evento", "Drapeaux d'événement", "Flag eventi", "事件标志", "事件旗標", "Bendera Event"]),
        "tab_settings" => pick(["Settings", "設定", "Einstellungen", "Ajustes", "Paramètres", "Impostazioni", "设置", "設定", "Pengaturan"]),
        "tab_changelog" => pick(["Changelog", "更新履歴", "Änderungsprotokoll", "Historial", "Journal", "Cronologia", "更新日志", "更新日誌", "Catatan Perubahan"]),
        "tab_about" => pick(["About", "このアプリについて", "Über", "Acerca de", "À propos", "Info", "关于", "關於", "Tentang"]),

        // Top bar & file actions
        "no_file_loaded" => pick(["No file loaded", "ファイル未読み込み", "Keine Datei geladen", "Sin archivo cargado", "Aucun fichier chargé", "Nessun file caricato", "未加载文件", "未載入檔案", "Belum ada file dimuat"]),
        "unsaved_changes" => pick(["Unsaved changes", "未保存の変更", "Ungespeicherte Änderungen", "Cambios sin guardar", "Modifications non enregistrées", "Modifiche non salvate", "未保存的更改", "未儲存的變更", "Perubahan belum disimpan"]),
        "open_save" => pick(["Open Save...", "セーブを開く...", "Spielstand öffnen...", "Abrir partida...", "Ouvrir...", "Apri salvataggio...", "打开存档...", "開啟存檔...", "Buka Simpanan..."]),
        "save" => pick(["Save", "保存", "Speichern", "Guardar", "Enregistrer", "Salva", "保存", "儲存", "Simpan"]),
        "save_as" => pick(["Save As...", "名前を付けて保存...", "Speichern unter...", "Guardar como...", "Enregistrer sous...", "Salva con nome...", "另存为...", "另存新檔...", "Simpan Sebagai..."]),
        "single_file_mode" => pick(["SINGLE FILE MODE", "単一ファイルモード", "EINZELDATEI-MODUS", "MODO ARCHIVO ÚNICO", "MODE FICHIER UNIQUE", "MODALITÀ FILE SINGOLO", "单文件模式", "單一檔案模式", "MODE FILE TUNGGAL"]),

        // Empty state
        "welcome_title" => pick([
            "Welcome to Soul Eater Save Editor",
            "Soul Eater Save Editor へようこそ",
            "Willkommen bei Soul Eater Save Editor",
            "Bienvenido a Soul Eater Save Editor",
            "Bienvenue dans Soul Eater Save Editor",
            "Benvenuto in Soul Eater Save Editor",
            "欢迎使用 Soul Eater Save Editor",
            "歡迎使用 Soul Eater Save Editor",
            "Selamat Datang di Soul Eater Save Editor",
        ]),
        "welcome_desc" => pick([
            "Load a Suikoden I HD Remaster JSON save file to begin editing.\nA silent .bak backup will be created automatically in the same folder.",
            "幻想水滸伝I HDリマスターのJSONセーブファイルを読み込んで編集を開始します。\n同じフォルダに .bak バックアップが自動的に作成されます。",
            "Lade eine Suikoden I HD Remaster JSON-Spielstanddatei zum Bearbeiten.\nEine .bak-Sicherung wird automatisch im selben Ordner erstellt.",
            "Carga un archivo JSON de Suikoden I HD Remaster para empezar a editar.\nSe creará automáticamente una copia .bak en la misma carpeta.",
            "Chargez une sauvegarde JSON de Suikoden I HD Remaster pour commencer.\nUne sauvegarde .bak sera créée automatiquement dans le même dossier.",
            "Carica un file di salvataggio JSON di Suikoden I HD Remaster per iniziare.\nVerrà creato automaticamente un backup .bak nella stessa cartella.",
            "加载《幻想水浒传I HD复刻版》JSON 存档文件以开始编辑。\n系统将在同一文件夹中自动静默创建 .bak 备份。",
            "載入《幻想水滸傳I HD復刻版》JSON 存檔檔案以開始編輯。\n系統將在同一資料夾中自動靜默建立 .bak 備份。",
            "Muat file simpanan JSON Suikoden I HD Remaster untuk mulai mengedit.\nCadangan .bak akan dibuat otomatis secara diam-diam di folder yang sama.",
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
            "Choose the display language for the interface and official Suikoden I HD Remaster character, item, gear, and rune names.",
            "インターフェースおよび幻想水滸伝I HDリマスター公式のキャラクター・アイテム・装備・紋章名の表示言語を選択します。",
            "Wähle die Anzeigesprache für die Oberfläche sowie offizielle Namen von Charakteren, Gegenständen, Ausrüstung und Runen.",
            "Elige el idioma de la interfaz y los nombres oficiales de personajes, objetos, equipo y runas de Suikoden I HD Remaster.",
            "Choisissez la langue de l'interface et des noms officiels des personnages, objets, équipements et runes.",
            "Scegli la lingua dell'interfaccia e dei nomi ufficiali di personaggi, oggetti, equipaggiamento e rune.",
            "选择界面显示语言以及《幻想水浒传I HD复刻版》官方角色、道具、装备与纹章名称。",
            "選擇介面顯示語言以及《幻想水滸傳I HD復刻版》官方角色、道具、裝備與紋章名稱。",
            "Pilih bahasa tampilan untuk antarmuka serta nama karakter, item, perlengkapan, dan rune resmi Suikoden I HD Remaster.",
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
        "saves_title" => pick(["Suikoden I Decrypted Saves", "幻想水滸伝I 復号セーブ一覧", "Suikoden I Entschlüsselte Spielstände", "Partidas descifradas de Suikoden I", "Sauvegardes déchiffrées Suikoden I", "Salvataggi decifrati Suikoden I", "幻想水浒传I 解密存档", "幻想水滸傳I 解密存檔", "Simpanan Terdekripsi Suikoden I"]),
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

        // S1 Item Categories
        "cat_headgear" => pick(["Headgear", "頭装備", "Kopfbedeckung", "Cascos", "Couvre-chefs", "Elmi", "头部装备", "頭部裝備", "Pelindung Kepala"]),
        "cat_armor" => pick(["Armor", "体装備", "Rüstung", "Armaduras", "Armures", "Armature", "身体装备", "身體裝備", "Armor"]),
        "cat_consumable" => pick(["Consumables", "道具", "Verbrauchbar", "Consumibles", "Consommables", "Consumabili", "消耗品", "消耗品", "Konsumsi"]),
        "cat_accessory" => pick(["Accessories", "その他装備", "Accessoires", "Accesorios", "Accessoires", "Accessori", "饰品", "飾品", "Aksesori"]),
        "cat_shield" => pick(["Shields", "盾", "Schilde", "Escudos", "Boucliers", "Scudi", "盾牌", "盾牌", "Perisai"]),
        "cat_rune_piece" => pick(["Rune Pieces", "紋章片", "Runenstücke", "Piezas de runa", "Éclats de rune", "Frammenti runa", "纹章片", "紋章片", "Pecahan Rune"]),
        "cat_key_item" => pick(["Key & Quest", "貴重品", "Schlüssel", "Clave", "Objets clés", "Oggetti chiave", "贵重物品", "貴重物品", "Item Kunci"]),
        "cat_collection" => pick(["Books/Paint/Sets", "本・絵の具・セット", "Bücher/Farben", "Libros/Pintura", "Livres/Peintures", "Libri/Colori", "书籍/颜料/套装", "書籍/顏料/套裝", "Buku/Cat/Set"]),
        "cat_antique" => pick(["Antiques", "掘り出し物", "Antiquitäten", "Antigüedades", "Antiquités", "Antichità", "古董", "古董", "Antik"]),
        "cat_rune_orb" => pick(["Rune Orbs", "封印球", "Runenkugeln", "Orbes de runa", "Orbes de rune", "Sfere runiche", "封印球", "封印球", "Orb Rune"]),

        // Warehouse header
        "warehouse_title" => pick(["Rock's Castle Warehouse Storage", "ロックの倉庫", "Rocks Burglager", "Almacén de Rock", "Entrepôt de Rock", "Magazzino di Rock", "洛克的本据地仓库", "洛克的本據地倉庫", "Gudang Kastil Rock"]),

        // General view
        "general_title" => pick(["General Save Overview", "セーブ全般", "Allgemeine Übersicht", "Resumen general", "Aperçu général", "Panoramica generale", "常规存档概览", "一般存檔概覽", "Ringkasan Simpanan Umum"]),
        "active_party" => pick(["Active Party & Convoy", "パーティメンバー＆同行者", "Aktive Gruppe & Begleiter", "Grupo activo y escolta", "Équipe active et convoi", "Gruppo attivo e scorta", "当前队伍与随行人员", "目前隊伍與隨行人員", "Party Aktif & Pengawal"]),
        "identity_names" => pick(["Identity & Names", "名前・基本情報", "Identität & Namen", "Identidad y nombres", "Identité et noms", "Identità e nomi", "名称与身份", "名稱與身分", "Identitas & Nama"]),
        "resources_castle" => pick(["Resources & Castle Status", "所持金・本拠地ステータス", "Ressourcen & Burgstatus", "Recursos y estado del castillo", "Ressources et château", "Risorse e stato castello", "资源与本据地状态", "資源與本據地狀態", "Sumber Daya & Status Kastil"]),
        "hero_name" => pick(["Hero Name", "主人公名", "Heldenname", "Nombre del héroe", "Nom du héros", "Nome eroe", "主角名称", "主角名稱", "Nama Pahlawan"]),
        "castle_name" => pick(["Castle Name", "本拠地名", "Burgname", "Nombre del castillo", "Nom du château", "Nome castello", "本据地名称", "本據地名稱", "Nama Kastil"]),
        "potch_gold" => pick(["Potch (Gold)", "ポッチ (所持金)", "Potch (Gold)", "Potch (Oro)", "Potch (Or)", "Potch (Oro)", "波奇 (金钱)", "波奇 (金錢)", "Potch (Uang)"]),
        "castle_level" => pick(["Castle Level", "本拠地レベル", "Burgstufe", "Nivel del castillo", "Niveau du château", "Livello castello", "本据地等级", "本據地等級", "Level Kastil"]),

        // Generic values
        "none" => pick(["None", "なし", "Keine", "Ninguno", "Aucun", "Nessuno", "无", "無", "Tidak Ada"]),
        "empty" => pick(["(Empty)", "(空き)", "(Leer)", "(Vacío)", "(Vide)", "(Vuoto)", "(空)", "(空)", "(Kosong)"]),
        "unknown" => pick(["Unknown", "不明", "Unbekannt", "Desconocido", "Inconnu", "Sconosciuto", "未知", "未知", "Tidak Diketahui"]),
        "ok" => pick(["OK", "OK", "OK", "Aceptar", "OK", "OK", "确定", "確定", "OK"]),
        "apply" => pick(["Apply", "適用", "Übernehmen", "Aplicar", "Appliquer", "Applica", "应用", "套用", "Terapkan"]),
        "auto" => pick(["Auto", "自動", "Auto", "Auto", "Auto", "Auto", "自动", "自動", "Otomatis"]),
        "browse" => pick(["Browse...", "参照...", "Durchsuchen...", "Examinar...", "Parcourir...", "Sfoglia...", "浏览...", "瀏覽...", "Telusuri..."]),

        // App Header & Settings extras
        "app_title" => pick(["Soul Eater Save Editor", "Soul Eater セーブエディタ", "Soul Eater Save Editor", "Soul Eater Save Editor", "Soul Eater Save Editor", "Soul Eater Save Editor", "Soul Eater 存档编辑器", "Soul Eater 存檔編輯器", "Soul Eater Save Editor"]),
        "game_install_title" => pick(["Game Installation & SuikodenFix", "ゲームインストール・SuikodenFix", "Spielinstallation & SuikodenFix", "Instalación del juego y SuikodenFix", "Installation du jeu et SuikodenFix", "Installazione gioco e SuikodenFix", "游戏安装与 SuikodenFix", "遊戲安裝與 SuikodenFix", "Instalasi Game & SuikodenFix"]),
        "enable_edit_save" => pick(["Enable EditSave", "EditSaveを有効化", "EditSave aktivieren", "Activar EditSave", "Activer EditSave", "Abilita EditSave", "启用 EditSave", "啟用 EditSave", "Aktifkan EditSave"]),
        "disable_edit_save" => pick(["Disable EditSave", "EditSaveを無効化", "EditSave deaktivieren", "Desactivar EditSave", "Désactiver EditSave", "Disabilita EditSave", "禁用 EditSave", "停用 EditSave", "Nonaktifkan EditSave"]),

        // Saves extras
        "restore_selected" => pick(["Restore Selected", "選択を復元", "Auswahl wiederherstellen", "Restaurar selección", "Restaurer la sélection", "Ripristina selezionati", "恢复所选", "還原所選", "Pulihkan Terpilih"]),
        "snapshots_desc" => pick([
            "Dated ZIP archives of all decrypted gsd1 saves stored inside backups\\.",
            "backups\\ に保存された全 gsd1 セーブの日付付きZIPバックアップ。",
            "Datierte ZIP-Archive aller entschlüsselten gsd1-Spielstände in backups\\.",
            "Archivos ZIP con fecha de todas las partidas gsd1 en backups\\.",
            "Archives ZIP datées de toutes les sauvegardes gsd1 dans backups\\.",
            "Archivi ZIP datati di tutti i salvataggi gsd1 in backups\\.",
            "保存在 backups\\ 中的全部 gsd1 解密存档日期 ZIP 备份。",
            "儲存在 backups\\ 中的全部 gsd1 解密存檔日期 ZIP 備份。",
            "Arsip ZIP bertanggal dari semua simpanan gsd1 di dalam backups\\.",
        ]),
        "no_snapshots_yet" => pick([
            "No full ZIP snapshots yet. Click \"Full Snapshot (.zip)\" to archive all saves.",
            "ZIPスナップショットはまだありません。「全セーブZIPバックアップ」をクリックして作成してください。",
            "Noch keine ZIP-Snapshots. Klicke auf „Voll-Snapshot (.zip)“, um alle Spielstände zu sichern.",
            "Aún no hay copias ZIP. Haz clic en «Copia completa (.zip)» para archivar todas las partidas.",
            "Aucun snapshot ZIP pour le moment. Cliquez sur « Snapshot complet (.zip) » pour archiver.",
            "Nessuno snapshot ZIP ancora. Fai clic su «Snapshot completo (.zip)» per archiviare.",
            "暂无完整 ZIP 快照。点击“全存档快照 (.zip)”以备份全部存档。",
            "尚無完整 ZIP 快照。點擊「全存檔快照 (.zip)」以備份全部存檔。",
            "Belum ada snapshot ZIP. Klik \"Snapshot Penuh (.zip)\" untuk mengarsipkan semua simpanan.",
        ]),

        // General View
        "general_header" => pick(["General & Active Party", "全般・パーティ編成", "Allgemein & Aktive Gruppe", "General y grupo activo", "Général et équipe active", "Generale e gruppo attivo", "常规与当前队伍", "一般與目前隊伍", "Umum & Party Aktif"]),
        "play_time_hours" => pick(["Play Time (Hours)", "プレイ時間 (時間)", "Spielzeit (Stunden)", "Tiempo (Horas)", "Temps de jeu (Heures)", "Tempo di gioco (Ore)", "游戏时间 (小时)", "遊戲時間 (小時)", "Waktu Main (Jam)"]),
        "minutes_label" => pick(["Minutes (0-59)", "分 (0-59)", "Minuten (0-59)", "Minutos (0-59)", "Minutes (0-59)", "Minuti (0-59)", "分钟 (0-59)", "分鐘 (0-59)", "Menit (0-59)"]),
        "seconds_label" => pick(["Seconds (0-59)", "秒 (0-59)", "Sekunden (0-59)", "Segundos (0-59)", "Secondes (0-59)", "Secondi (0-59)", "秒 (0-59)", "秒 (0-59)", "Detik (0-59)"]),
        "active_party_header" => pick(["Active 6-Member Party", "アクティブパーティ (6人)", "Aktive 6er-Gruppe", "Grupo activo de 6 miembros", "Équipe active (6 membres)", "Gruppo attivo (6 membri)", "当前 6 人队伍", "目前 6 人隊伍", "Party Aktif 6 Anggota"]),
        "location_metadata" => pick(["Location & Metadata", "現在地・メタデータ", "Standort & Metadaten", "Ubicación y metadatos", "Emplacement et métadonnées", "Posizione e metadati", "位置与元数据", "位置與中繼資料", "Lokasi & Metadata"]),
        "village_label" => pick(["Village (vil_no)", "村 (vil_no)", "Dorf (vil_no)", "Aldea (vil_no)", "Village (vil_no)", "Villaggio (vil_no)", "村镇 (vil_no)", "村鎮 (vil_no)", "Desa (vil_no)"]),
        "map_label" => pick(["Map (map_no)", "マップ (map_no)", "Karte (map_no)", "Mapa (map_no)", "Carte (map_no)", "Mappa (map_no)", "地图 (map_no)", "地圖 (map_no)", "Peta (map_no)"]),
        "area_label" => pick(["Area (area_no)", "エリア (area_no)", "Gebiet (area_no)", "Área (area_no)", "Zone (area_no)", "Area (area_no)", "区域 (area_no)", "區域 (area_no)", "Area (area_no)"]),

        // 108 Stars View
        "stars_header" => pick(["Recruits (108 Stars, Ted & Odessa)", "仲間一覧 (108星・テッド・オデッサ)", "Rekruten (108 Sterne, Ted & Odessa)", "Reclutas (108 Estrellas, Ted y Odessa)", "Recrues (108 Étoiles, Ted & Odessa)", "Reclute (108 Stelle, Ted & Odessa)", "已招募角色 (108星、泰德与奥黛莎)", "已招募角色 (108星、泰德與奧黛莎)", "Rekrutan (108 Bintang, Ted & Odessa)"]),
        "recruit_all_missing" => pick(["Recruit All Missing (0 -> 9)", "未加入を全員仲間に (0 -> 9)", "Alle fehlenden rekrutieren (0 -> 9)", "Reclutar a todos los faltantes (0 -> 9)", "Recruter tous les manquants (0 -> 9)", "Recluta tutti i mancanti (0 -> 9)", "招募所有未加入角色 (0 -> 9)", "招募所有未加入角色 (0 -> 9)", "Rekrut Semua yang Belum (0 -> 9)"]),
        "search_char_placeholder" => pick(["Search character name or ID...", "キャラクター名またはIDで検索...", "Charaktername oder ID suchen...", "Buscar personaje por nombre o ID...", "Rechercher un personnage par nom ou ID...", "Cerca personaggio per nome o ID...", "按角色名或 ID 搜索...", "按角色名或 ID 搜尋...", "Cari nama karakter atau ID..."]),
        "filter_recruited" => pick(["Recruited (9)", "仲間済み (9)", "Rekrutiert (9)", "Reclutado (9)", "Recruté (9)", "Reclutato (9)", "已招募 (9)", "已招募 (9)", "Direkrut (9)"]),
        "filter_not_recruited" => pick(["Not Recruited (0)", "未加入 (0)", "Nicht rekrutiert (0)", "No reclutado (0)", "Non recruté (0)", "Non reclutato (0)", "未招募 (0)", "未招募 (0)", "Belum Direkrut (0)"]),
        "filter_away" => pick(["Away (8)", "離脱中 (8)", "Abwesend (8)", "Ausente (8)", "Absent (8)", "Assente (8)", "暂时离队 (8)", "暫時離隊 (8)", "Pergi (8)"]),
        "filter_dead" => pick(["Dead (10)", "戦死 (10)", "Gefallen (10)", "Caído (10)", "Mort (10)", "Caduto (10)", "阵亡 (10)", "陣亡 (10)", "Gugur (10)"]),
        "status_not_recruited" => pick(["0 - Not Recruited", "0 - 未加入", "0 - Nicht rekrutiert", "0 - No reclutado", "0 - Non recruté", "0 - Non reclutato", "0 - 未招募", "0 - 未招募", "0 - Belum Direkrut"]),
        "status_away" => pick(["8 - Temporarily Away", "8 - 一時離脱", "8 - Vorübergehend weg", "8 - Temporalmente ausente", "8 - Temporairement absent", "8 - Temporaneamente assente", "8 - 暂时离队", "8 - 暫時離隊", "8 - Pergi Sementara"]),
        "status_recruited" => pick(["9 - Recruited & Alive", "9 - 仲間済み・生存", "9 - Rekrutiert & Lebend", "9 - Reclutado y vivo", "9 - Recruté et vivant", "9 - Reclutato e vivo", "9 - 已招募且存活", "9 - 已招募且存活", "9 - Direkrut & Hidup"]),
        "status_dead" => pick(["10 - Killed in War Battle", "10 - 戦争で戦死", "10 - In Schlacht gefallen", "10 - Caído en batalla", "10 - Tué au combat", "10 - Caduto in battaglia", "10 - 战争中阵亡", "10 - 戰爭中陣亡", "10 - Gugur di Perang"]),

        // Combatants View
        "combatants_header" => pick(["Combatants (player_base)", "戦闘メンバー (player_base)", "Kämpfer (player_base)", "Combatientes (player_base)", "Combattants (player_base)", "Combattenti (player_base)", "战斗角色 (player_base)", "戰鬥角色 (player_base)", "Petarung (player_base)"]),
        "search_combatant_placeholder" => pick(["Search combatant...", "戦闘メンバーを検索...", "Kämpfer suchen...", "Buscar combatiente...", "Rechercher un combattant...", "Cerca combattente...", "搜索战斗角色...", "搜尋戰鬥角色...", "Cari petarung..."]),
        "heal_hp" => pick(["Heal HP", "HP全回復", "HP heilen", "Curar PV", "Soigner PV", "Cura PV", "恢复 HP", "恢復 HP", "Pulihkan HP"]),
        "lv_99" => pick(["Lv 99", "Lv 99", "Lv 99", "Nv 99", "Niv 99", "Lv 99", "Lv 99", "Lv 99", "Lv 99"]),
        "max_stats" => pick(["Max Stats", "能力値MAX", "Max. Werte", "Estad. máx.", "Stats max", "Stat max", "属性拉满", "屬性拉滿", "Stat Maks"]),
        "vitals_level" => pick(["Vitals & Level", "レベル・HP・経験値", "Vitalwerte & Level", "Nivel y vitalidad", "Niveau et vitalité", "Livello e vitalità", "等级与生命值", "等級與生命值", "Vital & Level"]),
        "level_label" => pick(["Level", "レベル", "Level", "Nivel", "Niveau", "Livello", "等级", "等級", "Level"]),
        "exp_label" => pick(["EXP", "経験値", "EXP", "EXP", "EXP", "EXP", "经验值", "經驗值", "EXP"]),
        "hp_label" => pick(["HP", "HP", "HP", "PV", "PV", "PV", "HP", "HP", "HP"]),
        "max_hp_label" => pick(["Max HP", "最大HP", "Max. HP", "PV máx.", "PV max", "PV max", "最大 HP", "最大 HP", "HP Maks"]),
        "attributes_mp" => pick(["Attributes & Magic Points", "ステータス・魔法回数", "Attribute & Magiepunkte", "Atributos y puntos de magia", "Attributs et points de magie", "Attributi e punti magia", "属性与魔法次数", "屬性與魔法次數", "Atribut & Poin Sihir"]),
        "weapon_rune_pieces" => pick(["Weapon, Rune & Rune Pieces", "武器・紋章・紋章片", "Waffe, Rune & Runenstücke", "Arma, runa y piezas de runa", "Arme, rune et éclats", "Arma, runa e frammenti", "武器、纹章与纹章片", "武器、紋章與紋章片", "Senjata, Rune & Pecahan Rune"]),
        "weapon_lv" => pick(["Weapon Lv (1-16)", "武器Lv (1-16)", "Waffen-Lv (1-16)", "Nv. Arma (1-16)", "Niv. Arme (1-16)", "Lv. Arma (1-16)", "武器等级 (1-16)", "武器等級 (1-16)", "Lv Senjata (1-16)"]),
        "active_element" => pick(["Active Element (monsyo[0])", "付与属性 (monsyo[0])", "Aktives Element (monsyo[0])", "Elemento activo (monsyo[0])", "Élément actif (monsyo[0])", "Elemento attivo (monsyo[0])", "当前属性 (monsyo[0])", "目前屬性 (monsyo[0])", "Elemen Aktif (monsyo[0])"]),
        "attached_rune" => pick(["Attached Rune", "宿している紋章", "Angelegte Rune", "Runa equipada", "Rune équipée", "Runa equipaggiata", "装备的纹章", "裝備的紋章", "Rune Terpasang"]),
        "attached_rune_pieces" => pick(["Attached Rune Pieces (buki_data.monsyo[1..5])", "装着中の紋章片 (buki_data.monsyo[1..5])", "Angelegte Runenstücke (buki_data.monsyo[1..5])", "Piezas de runa equipadas (buki_data.monsyo[1..5])", "Éclats de rune équipés (buki_data.monsyo[1..5])", "Frammenti runa equipaggiati (buki_data.monsyo[1..5])", "已镶嵌纹章片 (buki_data.monsyo[1..5])", "已鑲嵌紋章片 (buki_data.monsyo[1..5])", "Pecahan Rune Terpasang (buki_data.monsyo[1..5])"]),
        "equipment_inventory" => pick(["Equipment & Personal Inventory (9 Slots)", "装備・個人持ち物 (9枠)", "Ausrüstung & Inventar (9 Slots)", "Equipo e inventario personal (9 ranuras)", "Équipement et inventaire (9 emplacements)", "Equipaggiamento e inventario (9 slot)", "装备与个人背包 (9 槽位)", "裝備與個人背包 (9 槽位)", "Perlengkapan & Inventaris Pribadi (9 Slot)"]),
        "no_combatant_data" => pick(["No combatant data found in this save.", "このセーブに戦闘メンバーデータが見つかりません。", "Keine Kämpferdaten in diesem Spielstand gefunden.", "No se encontraron datos de combatientes en esta partida.", "Aucune donnée de combattant dans cette sauvegarde.", "Nessun dato combattente in questo salvataggio.", "此存档中未找到战斗角色数据。", "此存檔中未找到戰鬥角色資料。", "Tidak ada data petarung ditemukan di simpanan ini."]),

        // Inventory / Warehouse View
        "inventory_header" => pick(["Key Items & Rock's Warehouse", "貴重品・ロックの倉庫", "Schlüsselitems & Rocks Lager", "Objetos clave y almacén de Rock", "Objets clés et entrepôt de Rock", "Oggetti chiave e magazzino di Rock", "贵重物品与洛克的仓库", "貴重物品與洛克的倉庫", "Item Kunci & Gudang Rock"]),
        "party_key_items" => pick(["Party Key Items (party_data.party_item[8])", "パーティ貴重品 (party_data.party_item[8])", "Gruppen-Schlüsselitems (party_data.party_item[8])", "Objetos clave del grupo (party_data.party_item[8])", "Objets clés d'équipe (party_data.party_item[8])", "Oggetti chiave gruppo (party_data.party_item[8])", "队伍贵重物品 (party_data.party_item[8])", "隊伍貴重物品 (party_data.party_item[8])", "Item Kunci Party (party_data.party_item[8])"]),
        "normal_qty" => pick(["Normal:", "通常:", "Normal:", "Normal:", "Normal :", "Normale:", "普通:", "普通:", "Normal:"]),
        "unappraised_qty" => pick(["Unappraised (?):", "未鑑定 (?):", "Ungeprüft (?):", "Sin tasar (?):", "Non expertisé (?) :", "Non valutato (?):", "未鉴定 (?):", "未鑑定 (?):", "Belum Dinilai (?):"]),

        // Castle HQ View
        "castle_header" => pick(["Castle HQ & Collectibles", "本拠地・コレクション", "Burg-Hauptquartier & Sammlungen", "Castillo y coleccionables", "Château et collections", "Castello e collezionabili", "本据地与收集品", "本據地與收集品", "Kastil HQ & Koleksi"]),
        "window_sets_title" => pick(["Window Sets Collected", "ウィンドウセット", "Fenstersets gesammelt", "Conjuntos de ventana", "Styles de fenêtre", "Set finestre raccolti", "已收集窗口样式", "已收集視窗樣式", "Set Jendela Terkumpul"]),
        "sound_sets_title" => pick(["Sound Sets Collected", "サウンドセット", "Soundsets gesammelt", "Conjuntos de sonido", "Ensembles sonores", "Set sonori raccolti", "已收集音效套装", "已收集音效套裝", "Set Suara Terkumpul"]),
        "old_books_title" => pick(["Library Old Books", "図書館の古い本", "Alte Bücher der Bibliothek", "Libros viejos de la biblioteca", "Vieux livres de la bibliothèque", "Vecchi libri della biblioteca", "图书馆古书", "圖書館古書", "Buku Lama Perpustakaan"]),
        "mural_title" => pick(["Ivanov's Mural & Paints", "イワノフの壁画と絵の具", "Ivanovs Wandgemälde & Farben", "Mural y pinturas de Ivanov", "Fresque et peintures d'Ivanov", "Affresco e colori di Ivanov", "伊万诺夫的壁画与颜料", "伊萬諾夫的壁畫與顏料", "Mural & Cat Ivanov"]),
        "bathhouse_title" => pick(["Sansuke's Bathhouse & Castle Level", "サンスケの風呂・本拠地レベル", "Sansukes Badehaus & Burgstufe", "Baños de Sansuke y nivel del castillo", "Bains de Sansuke et niveau du château", "Terme di Sansuke e livello castello", "三助的澡堂与本据地等级", "三助的澡堂與本據地等級", "Pemandian Sansuke & Level Kastil"]),
        "unlock_all_4" => pick(["Unlock All 4", "4種すべて解放", "Alle 4 freischalten", "Desbloquear los 4", "Tout débloquer (4)", "Sblocca tutti e 4", "全部解锁 (4)", "全部解鎖 (4)", "Buka Semua 4"]),
        "unlock_all_8" => pick(["Unlock All 8", "8巻すべて解放", "Alle 8 freischalten", "Desbloquear los 8", "Tout débloquer (8)", "Sblocca tutti e 8", "全部解锁 (8)", "全部解鎖 (8)", "Buka Semua 8"]),
        "complete_mural" => pick(["Complete Mural", "壁画を完成", "Wandgemälde vollenden", "Completar mural", "Terminer la fresque", "Completa affresco", "完成壁画", "完成壁畫", "Selesaikan Mural"]),
        "wall_painting_1" => pick(["Wall Painting 1 (Slot 7)", "壁の絵 1 (枠7)", "Wandgemälde 1 (Slot 7)", "Cuadro 1 (Ranura 7)", "Tableau 1 (Slot 7)", "Dipinto 1 (Slot 7)", "挂画 1 (槽位 7)", "掛畫 1 (槽位 7)", "Lukisan Dinding 1 (Slot 7)"]),
        "wall_painting_2" => pick(["Wall Painting 2 (Slot 8)", "壁の絵 2 (枠8)", "Wandgemälde 2 (Slot 8)", "Cuadro 2 (Ranura 8)", "Tableau 2 (Slot 8)", "Dipinto 2 (Slot 8)", "挂画 2 (槽位 8)", "掛畫 2 (槽位 8)", "Lukisan Dinding 2 (Slot 8)"]),

        // Event Flags View
        "flags_header" => pick(["Event Flags (tmpEventFlagS)", "イベントフラグ (tmpEventFlagS)", "Event-Flags (tmpEventFlagS)", "Banderas de evento (tmpEventFlagS)", "Drapeaux d'événement (tmpEventFlagS)", "Flag eventi (tmpEventFlagS)", "事件标志 (tmpEventFlagS)", "事件旗標 (tmpEventFlagS)", "Bendera Event (tmpEventFlagS)"]),
        "flags_filter_placeholder" => pick(["Filter by index (e.g. 36)...", "インデックスで絞り込み (例: 36)...", "Nach Index filtern (z. B. 36)...", "Filtrar por índice (ej. 36)...", "Filtrer par index (ex. 36)...", "Filtra per indice (es. 36)...", "按索引筛选 (如 36)...", "按索引篩選 (如 36)...", "Filter berdasarkan indeks (mis. 36)..."]),
        "raw_event_bitfield" => pick(["Raw event bitfield", "生イベントビットフィールド", "Rohes Event-Bitfeld", "Campo de bits de evento", "Champ de bits d'événement", "Campo bit evento grezzo", "原始事件位域", "原始事件位域", "Bitfield event mentah"]),

        // Restore Modal
        "filter_json_paths" => pick(["Filter changed JSON paths...", "変更されたJSONパスで絞り込み...", "Geänderte JSON-Pfade filtern...", "Filtrar rutas JSON cambiadas...", "Filtrer les chemins JSON modifiés...", "Filtra percorsi JSON modificati...", "筛选已更改的 JSON 路径...", "篩選已變更的 JSON 路徑...", "Filter jalur JSON yang berubah..."]),

        _ => "",
    }
}
