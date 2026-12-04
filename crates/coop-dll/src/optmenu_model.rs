//! Pure row model of the native "Co-op Settings" options page (v8.34b, T1 of
//! docs/DESIGN-NATIVE-OPTIONS-PAGE.md). No game memory, no FFI: the later glue (optmenu.rs)
//! asks this module what a row shows, whether it can change, and which ini key / text a
//! chosen value becomes. Every row is a combo row whose list has at most 32 items.
#![allow(dead_code)]

use crate::menu::Role;

/// Capacity of the game's combo item list (`0x140CFF3C0` refuses more).
pub const MAX_ITEMS: usize = 32;
/// Rows the page may hold at most.
pub const MAX_ROWS: usize = 48;

pub const PCT_MAX_GRID: i64 = 300;
pub const PCT_STEP: i64 = 10;
/// The ini accepts 0..=1000 for the scaling keys.
pub const PCT_INI_MAX: i64 = 1000;
pub const SCALE_MIN: i64 = 50;
pub const SCALE_MAX: i64 = 200;
pub const SCALE_STEP: i64 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RowKind {
    /// 0..=300 step 10 (31 items) + one slot for an off-grid current value.
    Pct,
    OnOff,
    /// Fixed labels; the value is the index.
    Choice(&'static [&'static str]),
    /// 50..=200 step 10 (+ an off-grid slot).
    Scale,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Authority {
    /// Edited by the host; a client sees the host's value as a 1-item list.
    Host,
    /// Gameplay rule read per machine: editable only when not connected; 1-item list in a session.
    HostOffline,
    /// Per player, live.
    Local,
}

#[derive(Clone, Copy, Debug)]
pub struct RowDef {
    pub id: u16,
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub kind: RowKind,
    pub authority: Authority,
    /// For a Choice row whose ini value is a word: the words by index (empty = the ini holds the index number).
    pub ini_names: &'static [&'static str],
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Item {
    pub value_index: u8,
    pub label: String,
}

use Authority::{Host, HostOffline, Local};
use RowKind::{Choice, OnOff, Pct, Scale};

const fn r(
    id: u16,
    key: &'static str,
    label: &'static str,
    help: &'static str,
    kind: RowKind,
    authority: Authority,
) -> RowDef {
    RowDef { id, key, label, help, kind, authority, ini_names: &[] }
}

const fn rn(
    id: u16,
    key: &'static str,
    label: &'static str,
    help: &'static str,
    kind: RowKind,
    authority: Authority,
    ini_names: &'static [&'static str],
) -> RowDef {
    RowDef { id, key, label, help, kind, authority, ini_names }
}

const MERGE: &[&str] = &["关闭", "合并", "粗略合并"];
const OVERHEAD: &[&str] = &["名称和延迟", "仅名称", "不显示"];
const SPEC_CAM: &[&str] = &["仅死亡画面", "跟随，不显示死亡画面", "跟随并显示死亡画面"];
const SPEC_ORBIT: &[&str] = &["固定在玩家身后", "使用游戏镜头控制", "右摇杆控制"];
const HP_POS: &[&str] = &["头顶", "左侧列表", "顶部列表"];
const HP_CONTENT: &[&str] = &["名称和血条", "仅血条", "血条和数值"];
const PAD_BTN: &[&str] = &["返回键", "开始键", "L3", "R3", "无"];
const TRANSPORT: &[&str] = &["自动（Steam / UDP）", "Steam", "直连 UDP"];

static ROWS: [RowDef; 42] = [
    rn(41, "transport", "连接方式", "自动模式先尝试 Steam，失败后改用 UDP；也可指定 Steam 或 UDP。", Choice(TRANSPORT), HostOffline, &["auto", "steam", "udp"]),
    r(42, "steam_invites", "Steam 邀请", "开启：使用 Steam 私人邀请房间；关闭：使用密码匹配房间。", OnOff, HostOffline),
    r(1, "enemy_health_scaling", "敌人生命值", "每增加一名玩家，敌人额外获得的生命值。由房主设置。", Pct, Host),
    r(2, "enemy_posture_scaling", "敌人架势槽", "每增加一名玩家，敌人额外获得的架势值。由房主设置。", Pct, Host),
    r(3, "boss_health_scaling", "Boss 生命值", "每增加一名玩家，Boss 额外获得的生命值。由房主设置。", Pct, Host),
    r(4, "boss_posture_scaling", "Boss 架势槽", "每增加一名玩家，Boss 额外获得的架势值。由房主设置。", Pct, Host),
    r(5, "death_debuffs", "死亡惩罚", "每次联机死亡都会使生命值上限和架势上限降低 10%。", OnOff, Host),
    r(6, "share_loot", "共享掉落物", "击败敌人后，双方都能获得掉落物。", OnOff, HostOffline),
    r(7, "share_exp", "共享经验和金钱", "击败敌人后，双方都能获得经验值和金币。", OnOff, HostOffline),
    r(8, "share_key_items", "共享关键道具", "给予其中一名玩家的剧情道具，也会给予另一名玩家。", OnOff, HostOffline),
    r(9, "share_resurrect_unlock", "共享复生次数", "任意一名玩家击杀敌人，都会解锁下一次复生机会。", OnOff, HostOffline),
    r(10, "boss_spectate", "Boss 战观战", "在 Boss 战中死亡后，可以等待并观战队友。", OnOff, HostOffline),
    r(11, "boss_reward", "双方获得 Boss 奖励", "队友也会获得 Boss 战的道具奖励。", OnOff, HostOffline),
    r(12, "death_refill", "死亡后补满资源", "死亡后重新载入时，生命值、葫芦和道具使用次数恢复满值。", OnOff, HostOffline),
    r(13, "join_rest", "加入时休息", "加入房间时会在抵达的鬼佛处休息（敌人会重生）。", OnOff, HostOffline),
    r(14, "boss_start_gate", "Boss 战开启限制", "距离较远时不会开始 Boss 战，直到你靠近为止。", OnOff, HostOffline),
    r(15, "boss_persist_on_death", "保留 Boss 伤害", "一名玩家死亡并重新载入时，Boss 会保留已受到的伤害。", OnOff, HostOffline),
    r(16, "merge_quests", "支线进度", "加入者：沿用房主世界中的 NPC 支线进度。", Choice(MERGE), HostOffline),
    r(17, "quest_choices_host_only", "房主控制支线对话", "加入房间后，只有房主可以与支线 NPC 对话。", OnOff, HostOffline),
    r(18, "shared_npc_intros", "共享 NPC 初见剧情", "NPC 初次相遇剧情由双方同步触发，而非各自触发。", OnOff, HostOffline),
    r(19, "sync_posture", "同步敌人架势", "队友造成的攻击也会累积房主视角中的敌人架势槽。", OnOff, HostOffline),
    r(20, "block_quit_in_coop", "联机时禁止退出", "有队友连接时，取消“退出游戏”操作。", OnOff, HostOffline),
    r(21, "block_ng_in_coop", "联机时禁止开启二周目", "有队友连接时，禁止开启新游戏+。", OnOff, HostOffline),
    r(22, "no_pause_in_coop", "联机时不暂停", "联机期间打开菜单不会暂停游戏。", OnOff, HostOffline),
    r(23, "allow_cross_cycle", "允许不同周目联机", "允许处于不同新游戏+周目的玩家进行联机。", OnOff, HostOffline),
    r(24, "party_hp_bars", "队友生命值条", "显示其他玩家的生命值条。", OnOff, Local),
    rn(25, "party_hp_position", "血条位置", "设置其他玩家生命值条的显示位置。", Choice(HP_POS), Local, &["head", "left", "top"]),
    rn(26, "party_hp_content", "血条显示内容", "设置其他玩家生命值条显示的信息。", Choice(HP_CONTENT), Local, &["name_hp", "hp", "hp_numbers"]),
    r(27, "party_hp_scale", "血条大小", "设置队友生命值条的缩放比例。", Scale, Local),
    r(28, "show_status_overlay", "状态信息", "在屏幕左上角显示联机状态信息。", OnOff, Local),
    r(29, "overhead_player_display", "玩家头顶名称", "设置队友头顶显示的内容。", Choice(OVERHEAD), Local),
    r(30, "spectate_camera", "观战镜头", "在 Boss 战中死亡后等待期间使用的观战镜头。", Choice(SPEC_CAM), Local),
    r(31, "spectate_orbit", "观战镜头控制", "设置观战镜头的控制方式。", Choice(SPEC_ORBIT), Local),
    r(32, "spectate_lock", "观战锁定目标", "观战时是否自动锁定目标。", OnOff, Local),
    r(33, "auto_follow", "跟随鬼佛传送", "队友通过鬼佛传送时，自动跟随传送。", OnOff, Local),
    rn(34, "f11_pad_button", "手柄菜单按键", "设置用于写入调试 MARK 标记的手柄按键。", Choice(PAD_BTN), Local, &["back", "start", "l3", "r3", "none"]),
    r(35, "dialog_default_yes", "默认选中“是”", "联机时出现是/否确认框，默认高亮“是”。", OnOff, Local),
    r(36, "confirm_items", "使用联机道具前确认", "使用联机道具前先弹出是/否确认框。", OnOff, Local),
    r(37, "custom_icons", "自定义图标", "为联机道具使用自定义图片。需要重启游戏。", OnOff, Local),
    r(38, "native_notices", "游戏原生提示", "将部分联机消息显示为游戏原生提示。", OnOff, Local),
    r(39, "fps_unlock", "解锁 120 FPS", "将游戏帧率上限解锁至 120 FPS。", OnOff, Local),
    r(40, "vsync", "垂直同步", "若要在 60 Hz 显示器上达到 120 FPS，需要关闭此选项。", OnOff, Local),
];

/// The game's option list does not scroll past 11 rows (live test 2026-10-26: the selection leaves the view at row 11), so the page shows the first 11.
pub const PAGE_ROWS: usize = 10;

/// The rows the page builds.
pub fn page_rows() -> &'static [RowDef] {
    &ROWS[..PAGE_ROWS]
}

/// All rows in page order.
pub fn rows() -> &'static [RowDef] {
    &ROWS
}

/// Whether the value of this row can be changed on this machine right now.
pub fn can_change(row: &RowDef, role: Role, connected: bool) -> bool {
    match row.authority {
        Authority::Local => true,
        Authority::Host => crate::menu::can_edit(role),
        Authority::HostOffline => crate::menu::can_edit(role) && !connected,
    }
}

/// The value brought into the row's legal range (the ini's ranges).
pub fn clamp_for(row: &RowDef, value: i64) -> i64 {
    match row.kind {
        Pct => value.clamp(0, PCT_INI_MAX),
        OnOff => value.clamp(0, 1),
        Choice(l) => value.clamp(0, l.len() as i64 - 1),
        Scale => value.clamp(SCALE_MIN, SCALE_MAX),
    }
}

fn on_grid(row: &RowDef, v: i64) -> bool {
    match row.kind {
        Pct => (0..=PCT_MAX_GRID).contains(&v) && v % PCT_STEP == 0,
        Scale => (SCALE_MIN..=SCALE_MAX).contains(&v) && v % SCALE_STEP == 0,
        _ => true,
    }
}

fn grid_len(row: &RowDef) -> usize {
    match row.kind {
        Pct => (PCT_MAX_GRID / PCT_STEP + 1) as usize,
        OnOff => 2,
        Choice(l) => l.len(),
        Scale => ((SCALE_MAX - SCALE_MIN) / SCALE_STEP + 1) as usize,
    }
}

fn grid_value(row: &RowDef, i: usize) -> i64 {
    match row.kind {
        Pct => i as i64 * PCT_STEP,
        Scale => SCALE_MIN + i as i64 * SCALE_STEP,
        _ => i as i64,
    }
}

/// Label of one value of this row.
pub fn label_of(row: &RowDef, v: i64) -> String {
    match row.kind {
        Pct => format!("{v} %"),
        Scale => format!("{v} %"),
        OnOff => (if v != 0 { "On" } else { "关闭" }).to_owned(),
        Choice(l) => l[clamp_for(row, v) as usize].to_owned(),
    }
}

/// The list shown for the row. Locked rows get exactly one item, the current value.
pub fn items(row: &RowDef, current: i64, role: Role, connected: bool) -> Vec<Item> {
    let cur = clamp_for(row, current);
    if !can_change(row, role, connected) {
        return vec![Item { value_index: 0, label: label_of(row, cur) }];
    }
    let n = grid_len(row);
    let mut v: Vec<Item> =
        (0..n).map(|i| Item { value_index: i as u8, label: label_of(row, grid_value(row, i)) }).collect();
    if !on_grid(row, cur) {
        v.push(Item { value_index: n as u8, label: label_of(row, cur) });
    }
    v
}

/// Index of the current value inside `items` (0 for a locked row).
pub fn index_of(row: &RowDef, current: i64, role: Role, connected: bool) -> u8 {
    if !can_change(row, role, connected) {
        return 0;
    }
    let cur = clamp_for(row, current);
    if !on_grid(row, cur) {
        return grid_len(row) as u8;
    }
    match row.kind {
        Pct => (cur / PCT_STEP) as u8,
        Scale => ((cur - SCALE_MIN) / SCALE_STEP) as u8,
        _ => cur as u8,
    }
}

/// The value a chosen list index stands for. `None` when the row is locked or the index is invalid.
pub fn value_at(row: &RowDef, index: u8, current: i64, role: Role, connected: bool) -> Option<i64> {
    if !can_change(row, role, connected) {
        return None;
    }
    let i = index as usize;
    let n = grid_len(row);
    if i < n {
        return Some(grid_value(row, i));
    }
    let cur = clamp_for(row, current);
    (i == n && !on_grid(row, cur)).then_some(cur)
}

/// The `(key, value)` pair `settings::write_keys` / `rewrite_ini` takes.
pub fn ini_update(row: &RowDef, value: i64) -> (&'static str, String) {
    let v = clamp_for(row, value);
    let text = match row.ini_names.get(v as usize) {
        Some(name) if matches!(row.kind, Choice(_)) => (*name).to_owned(),
        _ => v.to_string(),
    };
    (row.key, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROLES: [Role; 3] = [Role::Solo, Role::Host, Role::Client];

    fn row(key: &str) -> &'static RowDef {
        rows().iter().find(|r| r.key == key).unwrap()
    }

    #[test]
    fn ids_unique_and_labels_filled() {
        let mut ids: Vec<u16> = rows().iter().map(|r| r.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), rows().len());
        let mut keys: Vec<&str> = rows().iter().map(|r| r.key).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), rows().len());
        for r in rows() {
            assert!(!r.label.is_empty() && r.label.len() <= 40, "{}", r.key);
            assert!(!r.help.is_empty() && r.help.len() <= 90, "{} help {}", r.key, r.help.len());
        }
    }

    #[test]
    fn keys_exist_in_default_ini_template() {
        // settings::TEMPLATE is private: read the template out of the settings.rs source.
        let src = include_str!("settings.rs");
        for r in rows() {
            let needle = format!("\n{} = ", r.key);
            assert!(src.contains(&needle), "{} not in the default ini template", r.key);
        }
    }

    #[test]
    fn caps_hold_for_all_rows_and_roles() {
        assert!(rows().len() <= MAX_ROWS);
        for r in rows() {
            for role in ROLES {
                for connected in [false, true] {
                    for cur in [-5, 0, 5, 60, 65, 300, 305, 1000, 5000] {
                        let it = items(r, cur, role, connected);
                        assert!(!it.is_empty() && it.len() <= MAX_ITEMS, "{} {}", r.key, it.len());
                        assert!(it.iter().all(|i| !i.label.is_empty()));
                        let idx = index_of(r, cur, role, connected);
                        assert!((idx as usize) < it.len(), "{} idx {idx}", r.key);
                    }
                }
            }
        }
    }

    #[test]
    fn pct_grid_and_off_grid_slot() {
        let r = row("enemy_health_scaling");
        let it = items(r, 60, Role::Host, false);
        assert_eq!(it.len(), 31);
        assert_eq!(it[0].label, "0 %");
        assert_eq!(it[6].label, "60 %");
        assert_eq!(it[30].label, "300 %");
        assert_eq!(index_of(r, 60, Role::Host, false), 6);
        let it = items(r, 65, Role::Host, false);
        assert_eq!(it.len(), 32);
        assert_eq!(it[31].label, "65 %");
        assert_eq!(index_of(r, 65, Role::Host, false), 31);
        assert_eq!(value_at(r, 31, 65, Role::Host, false), Some(65));
        assert_eq!(value_at(r, 31, 60, Role::Host, false), None);
        assert_eq!(value_at(r, 32, 65, Role::Host, false), None);
        // above the grid but inside the ini range
        assert_eq!(items(r, 450, Role::Solo, false)[31].label, "450 %");
        assert_eq!(value_at(r, 31, 450, Role::Solo, false), Some(450));
        assert_eq!(value_at(r, 31, 5000, Role::Solo, false), Some(1000));
    }

    #[test]
    fn scale_row() {
        let r = row("party_hp_scale");
        let it = items(r, 100, Role::Client, true);
        assert_eq!(it.len(), 16);
        assert_eq!(it[0].label, "50 %");
        assert_eq!(it[15].label, "200 %");
        assert_eq!(index_of(r, 100, Role::Client, true), 5);
        assert_eq!(value_at(r, 5, 100, Role::Client, true), Some(100));
        assert_eq!(items(r, 55, Role::Solo, false).len(), 17);
        assert_eq!(value_at(r, 16, 55, Role::Solo, false), Some(55));
        assert_eq!(clamp_for(r, 10), 50);
        assert_eq!(clamp_for(r, 999), 200);
    }

    #[test]
    fn client_sees_host_rows_locked() {
        for r in rows().iter().filter(|r| r.authority != Local) {
            let it = items(r, if matches!(r.kind, Pct) { 60 } else { 1 }, Role::Client, false);
            assert_eq!(it.len(), 1, "{}", r.key);
            assert_eq!(index_of(r, 1, Role::Client, false), 0);
            assert!(!can_change(r, Role::Client, false));
            assert_eq!(value_at(r, 0, 1, Role::Client, false), None);
        }
        assert_eq!(items(row("enemy_health_scaling"), 60, Role::Client, true)[0].label, "60 %");
        assert_eq!(items(row("death_debuffs"), 1, Role::Client, true)[0].label, "On");
    }

    #[test]
    fn host_offline_rows_lock_when_connected() {
        let r = row("share_loot");
        assert!(can_change(r, Role::Solo, false));
        assert!(!can_change(r, Role::Solo, true));
        assert!(!can_change(r, Role::Host, true));
        assert!(can_change(r, Role::Host, false));
        assert_eq!(items(r, 1, Role::Host, true).len(), 1);
        assert_eq!(items(r, 1, Role::Host, false).len(), 2);
        // host rows stay editable for a connected host
        assert!(can_change(row("boss_health_scaling"), Role::Host, true));
    }

    #[test]
    fn local_rows_always_editable() {
        for role in ROLES {
            for connected in [false, true] {
                let r = row("party_hp_bars");
                assert!(can_change(r, role, connected));
                assert_eq!(items(r, 1, role, connected).len(), 2);
            }
        }
    }

    #[test]
    fn value_round_trips() {
        for r in rows() {
            for role in ROLES {
                for connected in [false, true] {
                    for cur in [0, 1, 2, 60, 65, 100, 250] {
                        if !can_change(r, role, connected) {
                            continue;
                        }
                        let c = clamp_for(r, cur);
                        let idx = index_of(r, cur, role, connected);
                        assert_eq!(value_at(r, idx, cur, role, connected), Some(c), "{} cur {cur}", r.key);
                        for it in items(r, cur, role, connected) {
                            let v = value_at(r, it.value_index, cur, role, connected).unwrap();
                            assert_eq!(label_of(r, v), it.label);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn ini_updates_have_the_ini_format() {
        assert_eq!(ini_update(row("death_debuffs"), 1), ("death_debuffs", "1".to_owned()));
        assert_eq!(ini_update(row("share_loot"), 0), ("share_loot", "0".to_owned()));
        assert_eq!(ini_update(row("boss_health_scaling"), 70), ("boss_health_scaling", "70".to_owned()));
        assert_eq!(ini_update(row("boss_health_scaling"), 5000), ("boss_health_scaling", "1000".to_owned()));
        assert_eq!(ini_update(row("party_hp_position"), 2), ("party_hp_position", "top".to_owned()));
        assert_eq!(ini_update(row("party_hp_content"), 2), ("party_hp_content", "hp_numbers".to_owned()));
        assert_eq!(ini_update(row("f11_pad_button"), 4), ("f11_pad_button", "none".to_owned()));
        assert_eq!(ini_update(row("merge_quests"), 2), ("merge_quests", "2".to_owned()));
        assert_eq!(ini_update(row("party_hp_scale"), 10), ("party_hp_scale", "50".to_owned()));
        assert_eq!(ini_update(row("spectate_camera"), 9), ("spectate_camera", "2".to_owned()));
        assert_eq!(ini_update(row("transport"), 0), ("transport", "auto".to_owned()));
        assert_eq!(ini_update(row("transport"), 1), ("transport", "steam".to_owned()));
        assert_eq!(ini_update(row("transport"), 2), ("transport", "udp".to_owned()));
        assert_eq!(ini_update(row("steam_invites"), 0), ("steam_invites", "0".to_owned()));
        assert_eq!(ini_update(row("steam_invites"), 1), ("steam_invites", "1".to_owned()));
    }

    #[test]
    fn ini_names_match_choice_labels() {
        for r in rows() {
            if let Choice(l) = r.kind {
                assert!(r.ini_names.is_empty() || r.ini_names.len() == l.len(), "{}", r.key);
            }
        }
    }

    #[test]
    fn rewrite_ini_takes_our_updates() {
        let text = "[GAMEPLAY]\nshare_loot = 1\nboss_health_scaling = 50 ; c\n[DISPLAY]\nparty_hp_position = head\n";
        let upd = [
            ini_update(row("share_loot"), 0),
            ini_update(row("boss_health_scaling"), 80),
            ini_update(row("party_hp_position"), 1),
        ];
        let out = crate::settings::rewrite_ini(text, &upd);
        assert_eq!(
            out,
            "[GAMEPLAY]\nshare_loot = 0\nboss_health_scaling = 80 ; c\n[DISPLAY]\nparty_hp_position = left\n"
        );
    }

    #[test]
    fn menu_values_keys_match_our_rows() {
        let v = crate::menu::Values::default();
        for (k, s) in crate::menu::ini_updates(v) {
            let r = row(k);
            let cur: i64 = s.parse().unwrap();
            assert_eq!(ini_update(r, cur), (k, s));
        }
    }
}
