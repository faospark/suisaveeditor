use serde_json::Value;
use std::path::{Path, PathBuf};

pub use suisave_core::backup::{backup_dir_for, backup_path_for_save, migrate_loose_bak_files};

use crate::gamedata::RecruitStatus;

#[derive(Debug, Clone)]
pub struct SaveDocument {
    pub path: PathBuf,
    pub file_name: String,
    pub backup_path: Option<PathBuf>,
    pub data: Value,
    pub dirty: bool,
}

impl SaveDocument {
    /// Open a JSON save file and silently create a `.bak` copy inside `<parent>/backups/`.
    pub fn open_and_backup(path: PathBuf) -> Result<Self, String> {
        let (data, backup_path) = suisave_core::backup::read_save_json_with_backup(&path)?;
        let file_name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        Ok(Self {
            path,
            file_name,
            backup_path,
            data,
            dirty: false,
        })
    }

    /// Save directly to a target path using SuikodenFix-compatible JSON (UTF-8 BOM, \uXXXX escapes, CRLF).
    pub fn save_to(&mut self, target: &Path) -> Result<(), String> {
        if let Some(bak_path) = suisave_core::backup::write_save_json_with_backup(&self.data, target)? {
            self.backup_path = Some(bak_path);
        }

        self.path = target.to_path_buf();
        self.file_name = target
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        self.dirty = false;
        Ok(())
    }

    // ---- Generic Root / Section Accessors ----

    pub fn get_str(&self, section: Option<&str>, key: &str) -> String {
        let obj = match section {
            Some(s) => self.data.get(s),
            None => Some(&self.data),
        };
        obj.and_then(|v| v.get(key))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    }

    pub fn set_str(&mut self, section: Option<&str>, key: &str, value: String) {
        let target = match section {
            Some(s) => self.data.get_mut(s),
            None => Some(&mut self.data),
        };
        if let Some(Value::Object(map)) = target {
            map.insert(key.to_string(), Value::String(value));
            self.dirty = true;
        }
    }

    pub fn get_i64(&self, section: Option<&str>, key: &str) -> i64 {
        let obj = match section {
            Some(s) => self.data.get(s),
            None => Some(&self.data),
        };
        obj.and_then(|v| v.get(key))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    }

    pub fn set_i64(&mut self, section: Option<&str>, key: &str, value: i64) {
        let target = match section {
            Some(s) => self.data.get_mut(s),
            None => Some(&mut self.data),
        };
        if let Some(Value::Object(map)) = target {
            map.insert(key.to_string(), Value::Number(value.into()));
            self.dirty = true;
        }
    }

    // ---- General Save Metadata ----

    pub fn hero_name(&self) -> String {
        self.get_str(None, "playerName")
    }

    pub fn set_hero_name(&mut self, name: String) {
        self.set_str(None, "playerName", name);
    }

    pub fn castle_name(&self) -> String {
        self.get_str(None, "playerCName")
    }

    pub fn set_castle_name(&mut self, name: String) {
        self.set_str(None, "playerCName", name);
    }

    pub fn potch(&self) -> i64 {
        self.get_i64(Some("party_data"), "mochi_kin")
    }

    pub fn set_potch(&mut self, value: i64) {
        self.set_i64(Some("party_data"), "mochi_kin", value.clamp(0, 99_999_999));
    }

    pub fn play_time_secs(&self) -> i64 {
        self.get_i64(None, "playTime").max(0)
    }

    pub fn set_play_time_secs(&mut self, secs: i64) {
        self.set_i64(None, "playTime", secs.max(0));
    }

    pub fn play_time_hms(&self) -> (i64, i64, i64) {
        let total = self.play_time_secs();
        (total / 3600, (total % 3600) / 60, total % 60)
    }

    pub fn format_play_time(&self) -> String {
        let (h, m, s) = self.play_time_hms();
        format!("{h:02}:{m:02}:{s:02}")
    }

    // ---- Party Data (chara_code[6] + player_kazu sync) ----

    pub fn party_members(&self) -> [i64; 6] {
        let mut out = [-1; 6];
        if let Some(pd) = self.data.get("party_data") {
            let active_count = pd
                .get("player_kazu")
                .and_then(|v| v.as_i64())
                .unwrap_or(6)
                .clamp(0, 6) as usize;
            if let Some(arr) = pd.get("chara_code").and_then(|v| v.as_array()) {
                for i in 0..active_count {
                    if let Some(v) = arr.get(i).and_then(|x| x.as_i64()) {
                        out[i] = v;
                    }
                }
            }
        }
        out
    }

    pub fn set_party_member(&mut self, slot: usize, char_id: i64) {
        if slot >= 6 {
            return;
        }
        let mut current = self.party_members();
        current[slot] = char_id;
        // Compact active members to the front so player_kazu matches active slots cleanly.
        let mut compacted = [-1i64; 6];
        let mut count = 0usize;
        for id in current {
            if id >= 0 {
                compacted[count] = id;
                count += 1;
            }
        }
        if let Some(party) = self.data.get_mut("party_data").and_then(|v| v.as_object_mut()) {
            if let Some(arr) = party.get_mut("chara_code").and_then(|v| v.as_array_mut()) {
                for i in 0..6 {
                    if let Some(elem) = arr.get_mut(i) {
                        *elem = Value::Number(compacted[i].into());
                    }
                }
                party.insert("player_kazu".to_string(), Value::Number((count as i64).into()));
                self.dirty = true;
            }
        }
    }

    // ---- Party Key Items (party_item[8] + party_item_kazu sync) ----

    pub fn party_items(&self) -> [i64; 8] {
        let mut out = [0; 8];
        if let Some(arr) = self
            .data
            .get("party_data")
            .and_then(|v| v.get("party_item"))
            .and_then(|v| v.as_array())
        {
            for (i, slot) in out.iter_mut().enumerate() {
                if let Some(v) = arr.get(i).and_then(|x| x.as_i64()) {
                    *slot = v;
                }
            }
        }
        out
    }

    pub fn set_party_item(&mut self, slot: usize, item_id: i64) {
        if slot >= 8 {
            return;
        }
        if let Some(party) = self.data.get_mut("party_data").and_then(|v| v.as_object_mut()) {
            if let Some(arr) = party.get_mut("party_item").and_then(|v| v.as_array_mut()) {
                if let Some(elem) = arr.get_mut(slot) {
                    *elem = Value::Number(item_id.max(0).into());
                }
                let count = arr
                    .iter()
                    .take(8)
                    .filter(|v| v.as_i64().unwrap_or(0) > 0)
                    .count() as i64;
                party.insert("party_item_kazu".to_string(), Value::Number(count.into()));
                self.dirty = true;
            }
        }
    }

    // ---- 108 Stars & Recruitment (member_flag[110]) ----

    pub fn member_flag_len(&self) -> usize {
        self.data
            .get("member_flag")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0)
    }

    pub fn member_flag(&self, char_id: usize) -> i64 {
        self.data
            .get("member_flag")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(char_id))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    }

    pub fn set_member_flag(&mut self, char_id: usize, val: i64) {
        if let Some(arr) = self.data.get_mut("member_flag").and_then(|v| v.as_array_mut()) {
            if let Some(elem) = arr.get_mut(char_id) {
                *elem = Value::Number(val.into());
                self.dirty = true;
            }
        }
    }

    pub fn recruited_star_count(&self) -> usize {
        self.data
            .get("member_flag")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .enumerate()
                    .filter(|(idx, v)| {
                        *idx != 108
                            && *idx != 109
                            && RecruitStatus::from_flag(v.as_i64().unwrap_or(0)).is_recruited()
                    })
                    .count()
            })
            .unwrap_or(0)
    }

    // ---- Combatants (player_base[78]) ----

    pub fn player_base_len(&self) -> usize {
        self.data
            .get("player_base")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0)
    }

    pub fn player_base_chara_no(&self, idx: usize) -> i64 {
        self.data
            .get("player_base")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(idx))
            .and_then(|o| o.get("chara_no"))
            .and_then(|v| v.as_i64())
            .unwrap_or(-1)
    }

    pub fn player_base_i64(&self, idx: usize, key: &str) -> i64 {
        self.data
            .get("player_base")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(idx))
            .and_then(|o| o.get(key))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    }

    pub fn set_player_base_i64(&mut self, idx: usize, key: &str, value: i64) {
        if let Some(obj) = self
            .data
            .get_mut("player_base")
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(idx))
            .and_then(|v| v.as_object_mut())
        {
            obj.insert(key.to_string(), Value::Number(value.into()));
            self.dirty = true;
        }
    }

    pub fn player_base_stat(&self, idx: usize, stat_idx: usize) -> i64 {
        self.data
            .get("player_base")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(idx))
            .and_then(|o| o.get("noryoku"))
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(stat_idx))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    }

    pub fn set_player_base_stat(&mut self, idx: usize, stat_idx: usize, value: i64) {
        if let Some(elem) = self
            .data
            .get_mut("player_base")
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(idx))
            .and_then(|o| o.get_mut("noryoku"))
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(stat_idx))
        {
            *elem = Value::Number(value.clamp(0, 999).into());
            self.dirty = true;
        }
    }

    pub fn player_base_mp(&self, idx: usize, mp_idx: usize) -> i64 {
        self.data
            .get("player_base")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(idx))
            .and_then(|o| o.get("magic_point"))
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(mp_idx))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    }

    pub fn set_player_base_mp(&mut self, idx: usize, mp_idx: usize, value: i64) {
        if let Some(elem) = self
            .data
            .get_mut("player_base")
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(idx))
            .and_then(|o| o.get_mut("magic_point"))
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(mp_idx))
        {
            *elem = Value::Number(value.clamp(0, 9).into());
            self.dirty = true;
        }
    }

    pub fn player_base_weapon_level(&self, idx: usize) -> i64 {
        self.data
            .get("player_base")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(idx))
            .and_then(|o| o.get("buki_data"))
            .and_then(|b| b.get("level"))
            .and_then(|v| v.as_i64())
            .unwrap_or(1)
    }

    pub fn set_player_base_weapon_level(&mut self, idx: usize, level: i64) {
        if let Some(buki) = self
            .data
            .get_mut("player_base")
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(idx))
            .and_then(|o| o.get_mut("buki_data"))
            .and_then(|b| b.as_object_mut())
        {
            buki.insert("level".to_string(), Value::Number(level.clamp(1, 16).into()));
            self.dirty = true;
        }
    }

    pub fn player_base_weapon_element(&self, idx: usize) -> i64 {
        self.data
            .get("player_base")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(idx))
            .and_then(|o| o.get("buki_data"))
            .and_then(|b| b.get("monsyo"))
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    }

    pub fn set_player_base_weapon_element(&mut self, idx: usize, elem_id: i64) {
        if let Some(elem) = self
            .data
            .get_mut("player_base")
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(idx))
            .and_then(|o| o.get_mut("buki_data"))
            .and_then(|b| b.get_mut("monsyo"))
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(0))
        {
            *elem = Value::Number(elem_id.clamp(0, 5).into());
            self.dirty = true;
        }
    }

    pub fn player_base_rune_piece(&self, idx: usize, piece_idx: usize) -> i64 {
        if !(1..=5).contains(&piece_idx) {
            return 0;
        }
        self.data
            .get("player_base")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(idx))
            .and_then(|o| o.get("buki_data"))
            .and_then(|b| b.get("monsyo"))
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(piece_idx))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    }

    pub fn set_player_base_rune_piece(&mut self, idx: usize, piece_idx: usize, count: i64) {
        if !(1..=5).contains(&piece_idx) {
            return;
        }
        if let Some(elem) = self
            .data
            .get_mut("player_base")
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(idx))
            .and_then(|o| o.get_mut("buki_data"))
            .and_then(|b| b.get_mut("monsyo"))
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(piece_idx))
        {
            *elem = Value::Number(count.clamp(0, 99).into());
            self.dirty = true;
        }
    }

    pub fn player_base_rune(&self, idx: usize) -> i64 {
        self.data
            .get("player_base")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(idx))
            .and_then(|o| o.get("monsyo_data"))
            .and_then(|m| m.get("monsyo_id"))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    }

    pub fn set_player_base_rune(&mut self, idx: usize, rune_id: i64) {
        if let Some(monsyo) = self
            .data
            .get_mut("player_base")
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(idx))
            .and_then(|o| o.get_mut("monsyo_data"))
            .and_then(|m| m.as_object_mut())
        {
            monsyo.insert("monsyo_id".to_string(), Value::Number(rune_id.clamp(0, 33).into()));
            self.dirty = true;
        }
    }

    pub fn player_base_item(&self, idx: usize, slot: usize) -> (i64, i64, i64) {
        let Some(item) = self
            .data
            .get("player_base")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(idx))
            .and_then(|o| o.get("item"))
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(slot))
        else {
            return (0, 0, 0);
        };
        (
            item.get("item_id").and_then(|v| v.as_i64()).unwrap_or(0),
            item.get("soubi").and_then(|v| v.as_i64()).unwrap_or(0),
            item.get("data").and_then(|v| v.as_i64()).unwrap_or(0),
        )
    }

    pub fn set_player_base_item(&mut self, idx: usize, slot: usize, item_id: i64, soubi: i64, data: i64) {
        if slot >= 9 {
            return;
        }
        if let Some(pb) = self
            .data
            .get_mut("player_base")
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(idx))
            .and_then(|o| o.as_object_mut())
        {
            if let Some(items) = pb.get_mut("item").and_then(|v| v.as_array_mut()) {
                if let Some(obj) = items.get_mut(slot).and_then(|v| v.as_object_mut()) {
                    obj.insert("item_id".to_string(), Value::Number(item_id.max(0).into()));
                    obj.insert("soubi".to_string(), Value::Number(soubi.clamp(0, 255).into()));
                    obj.insert("data".to_string(), Value::Number(data.max(0).into()));
                }
                let count = items
                    .iter()
                    .filter(|it| it.get("item_id").and_then(|v| v.as_i64()).unwrap_or(0) > 0)
                    .count() as i64;
                pb.insert("item_kazu".to_string(), Value::Number(count.into()));
                self.dirty = true;
            }
        }
    }

    // ---- Rock's Warehouse (shiro_data.azukari_kantei[256][2]) ----

    pub fn warehouse_len(&self) -> usize {
        self.data
            .get("shiro_data")
            .and_then(|s| s.get("azukari_kantei"))
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0)
    }

    pub fn warehouse_entry(&self, item_id: usize) -> (i64, i64) {
        let Some(pair) = self
            .data
            .get("shiro_data")
            .and_then(|s| s.get("azukari_kantei"))
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(item_id))
            .and_then(|v| v.as_array())
        else {
            return (0, 0);
        };
        (
            pair.first().and_then(|v| v.as_i64()).unwrap_or(0),
            pair.get(1).and_then(|v| v.as_i64()).unwrap_or(0),
        )
    }

    pub fn set_warehouse_entry(&mut self, item_id: usize, normal_qty: i64, unappraised_qty: i64) {
        if let Some(pair) = self
            .data
            .get_mut("shiro_data")
            .and_then(|s| s.get_mut("azukari_kantei"))
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(item_id))
            .and_then(|v| v.as_array_mut())
        {
            if let Some(n) = pair.get_mut(0) {
                *n = Value::Number(normal_qty.clamp(0, 99).into());
            }
            if let Some(u) = pair.get_mut(1) {
                *u = Value::Number(unappraised_qty.clamp(0, 99).into());
            }
            self.dirty = true;
        }
    }

    // ---- Castle HQ (shiro_data) ----

    pub fn castle_level(&self) -> i64 {
        self.get_i64(Some("shiro_data"), "level")
    }

    pub fn set_castle_level(&mut self, level: i64) {
        self.set_i64(Some("shiro_data"), "level", level.clamp(0, 4));
    }

    pub fn tosyokan(&self) -> i64 {
        self.get_i64(Some("shiro_data"), "tosyokan")
    }

    pub fn set_tosyokan(&mut self, mask: i64) {
        self.set_i64(Some("shiro_data"), "tosyokan", mask.clamp(0, 255));
    }

    pub fn hekiga(&self, idx: usize) -> i64 {
        self.data
            .get("shiro_data")
            .and_then(|s| s.get("hekiga"))
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(idx))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    }

    pub fn set_hekiga(&mut self, idx: usize, mask: i64) {
        if let Some(elem) = self
            .data
            .get_mut("shiro_data")
            .and_then(|s| s.get_mut("hekiga"))
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(idx))
        {
            *elem = Value::Number(mask.clamp(0, 255).into());
            self.dirty = true;
        }
    }

    pub fn furo(&self, slot: usize) -> i64 {
        self.data
            .get("shiro_data")
            .and_then(|s| s.get("furo"))
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(slot))
            .and_then(|v| v.as_i64())
            .unwrap_or(255)
    }

    pub fn set_furo(&mut self, slot: usize, val: i64) {
        if let Some(elem) = self
            .data
            .get_mut("shiro_data")
            .and_then(|s| s.get_mut("furo"))
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(slot))
        {
            *elem = Value::Number(val.clamp(0, 255).into());
            self.dirty = true;
        }
    }

    // ---- tmpEventFlagS (64-byte array) + Window/Sound Sets ----

    pub fn tmp_event_flag_len(&self) -> usize {
        self.data
            .get("tmpEventFlagS")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0)
    }

    pub fn tmp_event_flag(&self, idx: usize) -> i64 {
        self.data
            .get("tmpEventFlagS")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(idx))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    }

    pub fn set_tmp_event_flag(&mut self, idx: usize, val: i64) {
        if let Some(elem) = self
            .data
            .get_mut("tmpEventFlagS")
            .and_then(|v| v.as_array_mut())
            .and_then(|a| a.get_mut(idx))
        {
            *elem = Value::Number(val.clamp(0, 255).into());
            self.dirty = true;
        }
    }

    pub fn window_set(&self) -> i64 {
        self.tmp_event_flag(36) & 0x0F
    }

    pub fn set_window_set(&mut self, set_id: i64) {
        let cur = self.tmp_event_flag(36);
        let next = (cur & !0x0F) | (set_id & 0x0F);
        self.set_tmp_event_flag(36, next);
    }

    pub fn sound_set(&self) -> i64 {
        (self.tmp_event_flag(36) >> 4) & 0x0F
    }

    pub fn set_sound_set(&mut self, set_id: i64) {
        let cur = self.tmp_event_flag(36);
        let next = (cur & !0xF0) | ((set_id & 0x0F) << 4);
        self.set_tmp_event_flag(36, next);
    }
}
