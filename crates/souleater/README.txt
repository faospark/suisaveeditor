Soul Eater Save Editor — Native Rust Desktop Edition
====================================================
Save editor for Suikoden I HD Remaster (Suikoden I & II HD Remaster).

QUICK START
-----------
1. Extract `SoulEater.exe` to any folder of your choice — all 130 character
   portraits and UI fonts are embedded inside the executable.
2. Ensure BepInEx and SuikodenFix (`EditSave = true` in
   `BepInEx\config\d3xMachina.suikoden_fix.cfg`) are installed for your game.
3. Launch `SoulEater.exe`. The editor automatically detects your decrypted
   saves in `<GAME_PATH>\SuikodenFix\Decrypted\gsd1\`.
4. Before any edit, `.bak` backups are silently saved inside `backups\` and can
   be compared and restored at any time from the Saves tab.

SHORTCUTS & ACCESSIBILITY
-------------------------
- Ctrl+O           : Open a standalone .json save file (or drag & drop onto window)
- Ctrl+S           : Save current changes
- Ctrl+Shift+S     : Save As...
- Ctrl+1..Ctrl+8   : Jump directly to any sidebar tab
- Ctrl+Tab / PgUp / PgDn / Alt+Up / Alt+Down : Step between tabs
- Tab / Shift+Tab / Up / Down : Keyboard focus navigation across controls
- Esc              : Close any open modal dialog

THIRD-PARTY LICENSES & ACKNOWLEDGMENTS
--------------------------------------

1. Noto Sans & Noto Sans CJK (Embedded UI Fonts)
   - Fonts: Noto Sans (Variable Regular–Bold) and Noto Sans CJK JP Regular
     (covering Latin/European scripts, Japanese, Simplified Chinese, and
     Traditional Chinese)
   - Sources:
       https://github.com/notofonts/latin-greek-cyrillic
       https://github.com/notofonts/noto-cjk
   - Copyright:
       Copyright 2014-2023 Adobe (http://www.adobe.com/), with Reserved Font
       Name 'Source'.
       Copyright 2014-2023 Google LLC. All Rights Reserved.
   - License: SIL Open Font License, Version 1.1 (OFL-1.1)
   - The full text of the SIL Open Font License 1.1 is included in this archive
     as `OFL.txt` and is also available at https://scripts.sil.org/OFL.

2. Material Symbols Rounded (Embedded Icon Font)
   - Font: Material Symbols Rounded (Google Fonts)
   - Source: https://github.com/google/material-design-icons
   - Copyright: Copyright Google LLC.
   - License: Apache License, Version 2.0
   - The full text of the Apache License 2.0 is included in this archive as
     `LICENSE-APACHE.txt` and is also available at
     https://www.apache.org/licenses/LICENSE-2.0.

3. iced (GUI Framework)
   - Source: https://github.com/iced-rs/iced
   - License: MIT License
