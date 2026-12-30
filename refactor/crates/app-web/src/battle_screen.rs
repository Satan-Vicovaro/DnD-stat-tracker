use std::collections::BTreeMap;

use clay_layout::{
    ClayLayoutScope, Declaration, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
};
use game_core::{
    ActionCard, DamageType, GameCommand, GameEngine, InventoryItem, ItemCategory, ItemLocation,
    ManaBuffKind, SlotActionResolution, StatKey, ULTIMATE_CARD_VALUE, evaluate_roll_formula,
    resolve_slot_actions,
};
use ui_kit::{
    context::{ElementMeta, OverlayKind, UiContext},
    controls::{
        ButtonConfig, ButtonSize, ButtonStyle, InlineActionConfig, ui_button, ui_button_indexed,
        ui_inline_action,
    },
    display::{
        AnimatedBarConfig, AnimatedBarState, AnimatedProgressBarConfig, ChipStyle,
        DualAnimatedBarConfig, DualBarChamber, ui_animated_bar, ui_animated_progress_bar, ui_chip,
        ui_dual_animated_bar,
    },
    icons::{IconId, ui_icon},
    inputs::{TextInputConfig, ui_text_input},
    layout::{
        CardConfig, PageContainerConfig, RevealMap, RevealState, ui_card, ui_col, ui_collapsible,
        ui_grow, ui_hairline, ui_page_container, ui_row, ui_row_center, ui_row_fit, ui_text,
        ui_text_nowrap, ui_vspacer,
    },
    table::{
        ColumnAlign, DataCell, DataColumn, DataRow, DataTableConfig, TableDensity, TableStyle,
        ui_data_table,
    },
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, Theme, Tone},
};

use crate::item_components::{
    format_compact_f64, item_category_visual, render_turn_statement,
};

pub const FIELD_BATTLE_AP: &str = "battle-ap-input";
pub const FIELD_BATTLE_DMG: &str = "battle-dmg-input";
pub const FIELD_BATTLE_HP_STEP: &str = "battle-hp-step";
pub const FIELD_BATTLE_ARMOR_STEP: &str = "battle-armor-step";

const SIDEBAR_W: f32 = 324.0;
const WIDE_SPLIT_THRESHOLD: f32 = 960.0;
const TOP_ROW_SPLIT_THRESHOLD: f32 = 1140.0;
const THREE_COL_SLOT_THRESHOLD: f32 = 960.0;
const TWO_COL_SLOT_THRESHOLD: f32 = 680.0;
const AP_BAR_MAX_W: f32 = 880.0;
const AP_INPUT_W: f32 = 72.0;
const STEP_INPUT_W: f32 = 56.0;
const STEP_BTN_W: f32 = 34.0;
const SLOT_CARD_INPUT_W: f32 = 68.0;
const MANA_BTN_W: f32 = 30.0;
const MANA_COUNT_W: f32 = 28.0;
const MAIN_BAR_H: f32 = 10.0;
const DUAL_VITAL_BAR_H: f32 = 18.0;
const MANA_BAR_H: f32 = 8.0;
const DMG_TYPE_BTN_H: f32 = 38.0;
const SURVIVAL_COL_FRAC: f32 = 0.58;
const MAGIC_COL_FRAC: f32 = 0.42;
const DMG_AMOUNT_COL_FRAC: f32 = 0.42;
const DMG_TYPE_COL_FRAC: f32 = 0.58;

const MAX_SLOT_INPUTS: usize = 48;
const MAX_VITAL_LOG_ENTRIES: usize = 4;
const SLOT_INPUT_IDS: [&str; MAX_SLOT_INPUTS] = [
    "battle-slot-in-0",  "battle-slot-in-1",  "battle-slot-in-2",  "battle-slot-in-3",
    "battle-slot-in-4",  "battle-slot-in-5",  "battle-slot-in-6",  "battle-slot-in-7",
    "battle-slot-in-8",  "battle-slot-in-9",  "battle-slot-in-10", "battle-slot-in-11",
    "battle-slot-in-12", "battle-slot-in-13", "battle-slot-in-14", "battle-slot-in-15",
    "battle-slot-in-16", "battle-slot-in-17", "battle-slot-in-18", "battle-slot-in-19",
    "battle-slot-in-20", "battle-slot-in-21", "battle-slot-in-22", "battle-slot-in-23",
    "battle-slot-in-24", "battle-slot-in-25", "battle-slot-in-26", "battle-slot-in-27",
    "battle-slot-in-28", "battle-slot-in-29", "battle-slot-in-30", "battle-slot-in-31",
    "battle-slot-in-32", "battle-slot-in-33", "battle-slot-in-34", "battle-slot-in-35",
    "battle-slot-in-36", "battle-slot-in-37", "battle-slot-in-38", "battle-slot-in-39",
    "battle-slot-in-40", "battle-slot-in-41", "battle-slot-in-42", "battle-slot-in-43",
    "battle-slot-in-44", "battle-slot-in-45", "battle-slot-in-46", "battle-slot-in-47",
];

/// Actions emitted by the Battle (`Walka`) tab during Phase 2 layout and processed in Phase 3.
#[derive(Debug, Clone)]
pub enum BattleUiAction {
    Command(GameCommand),
    ApplyDamageDraft,
    SetApFromDraft,
    AdjustHpByDraft { heal: bool },
    AdjustArmorByDraft { repair: bool },
    SetDamageType(DamageType),
    AdjustPlannedMana { kind: ManaBuffKind, delta: i32 },
    ActivatePlannedMana,
    ToggleCheatsheet(u64),
    ToggleQuiverAmmo(u64),
    UseWeaponSlot { item_id: u64, slot_index: usize },
    ClearVitalLog,
}

/// One compact entry in the combat damage / healing history panel.
#[derive(Debug, Clone)]
pub struct VitalLogEntry {
    pub badge: String,
    pub detail: String,
    pub tone: Tone,
}

/// Interactive UI state for the Battle (`Walka`) tab.
#[derive(Debug)]
pub struct BattleScreenState {
    pub ap_draft: String,
    pub damage_draft: String,
    pub damage_type: DamageType,
    pub hp_step_draft: String,
    pub armor_step_draft: String,
    pub planned_mana_buffs: BTreeMap<ManaBuffKind, i32>,
    pub slot_drafts: BTreeMap<(u64, usize), String>,
    pub slot_errors: BTreeMap<(u64, usize), String>,
    pub open_cheatsheets: RevealMap<u64>,
    pub open_quiver_ammo: RevealMap<u64>,
    pub vital_log: Vec<VitalLogEntry>,
    pub total_dmg_taken: i32,
    pub total_healed: i32,
    pub ap_bar: AnimatedBarState,
    pub hp_bar: AnimatedBarState,
    pub armor_bar: AnimatedBarState,
    pub mana_pool_bar: AnimatedBarState,
    pub mana_turn_bar: AnimatedBarState,
    pub actions: Vec<BattleUiAction>,
}

impl Default for BattleScreenState {
    fn default() -> Self {
        Self {
            ap_draft: "1".to_string(),
            damage_draft: "1".to_string(),
            damage_type: DamageType::Physical,
            hp_step_draft: "1".to_string(),
            armor_step_draft: "1".to_string(),
            planned_mana_buffs: BTreeMap::new(),
            slot_drafts: BTreeMap::new(),
            slot_errors: BTreeMap::new(),
            open_cheatsheets: RevealMap::new(),
            open_quiver_ammo: RevealMap::new(),
            vital_log: Vec::new(),
            total_dmg_taken: 0,
            total_healed: 0,
            ap_bar: AnimatedBarState::default(),
            hp_bar: AnimatedBarState::default(),
            armor_bar: AnimatedBarState::default(),
            mana_pool_bar: AnimatedBarState::default(),
            mana_turn_bar: AnimatedBarState::default(),
            actions: Vec::new(),
        }
    }
}

impl BattleScreenState {
    pub fn from_engine(engine: &GameEngine) -> Self {
        let snap = engine.combat_snapshot();
        let mut s = Self {
            ap_draft: format_compact_f64(snap.current_ap),
            ..Self::default()
        };
        s.snap_bars(&snap);
        s
    }

    pub fn snap_bars(&mut self, snap: &game_core::CombatSnapshot) {
        let (ap, hp, armor, mp, mt) = bar_ratios(snap);
        self.ap_bar.snap(ap);
        self.hp_bar.snap(hp);
        self.armor_bar.snap(armor);
        self.mana_pool_bar.snap(mp);
        self.mana_turn_bar.snap(mt);
    }

    pub fn tick_bars(&mut self, engine: &GameEngine, dt: f32) {
        let snap = engine.combat_snapshot();
        let (ap, hp, armor, mp, mt) = bar_ratios(&snap);
        self.ap_bar.tick(ap, dt);
        self.hp_bar.tick(hp, dt);
        self.armor_bar.tick(armor, dt);
        self.mana_pool_bar.tick(mp, dt);
        self.mana_turn_bar.tick(mt, dt);
        self.open_cheatsheets.tick(dt);
        self.open_quiver_ammo.tick(dt);
    }

    pub fn sync_from_engine(&mut self, engine: &GameEngine, ap_focused: bool) {
        let snap = engine.combat_snapshot();
        if !ap_focused {
            self.ap_draft = format_compact_f64(snap.current_ap);
        }
        // Keep planned mana totals within current turn available budget
        let mut remaining = snap.turn_mana_available.max(0);
        for kind in ManaBuffKind::ALL {
            if let Some(v) = self.planned_mana_buffs.get_mut(&kind) {
                let keep = (*v).max(0).min(remaining);
                *v = keep;
                remaining = remaining.saturating_sub(keep);
            }
        }
        self.planned_mana_buffs.retain(|_, v| *v > 0);
    }

    pub fn clear_round_ui(&mut self) {
        self.slot_drafts.clear();
        self.slot_errors.clear();
        self.planned_mana_buffs.clear();
    }

    pub fn push_vital_entry(&mut self, badge: String, detail: String, tone: Tone) {
        self.vital_log.insert(0, VitalLogEntry { badge, detail, tone });
        if self.vital_log.len() > MAX_VITAL_LOG_ENTRIES {
            self.vital_log.truncate(MAX_VITAL_LOG_ENTRIES);
        }
    }

    pub fn clear_vital_log(&mut self) {
        self.vital_log.clear();
        self.total_dmg_taken = 0;
        self.total_healed = 0;
    }

    pub fn record_damage(
        &mut self,
        damage_type: DamageType,
        raw_amount: i32,
        mitigation: i32,
        armor_absorbed: i32,
        base_hp_damage: i32,
    ) {
        let dealt = armor_absorbed + base_hp_damage;
        self.total_dmg_taken = self.total_dmg_taken.saturating_add(dealt);
        let (badge, tone) = match damage_type {
            DamageType::Physical if dealt == 0 => ("0 Fiz.".to_string(), Tone::Amber),
            DamageType::Physical => (format!("-{dealt} Fiz."), Tone::Rose),
            DamageType::Magical => (format!("-{dealt} Mag."), Tone::Purple),
        };
        let mut parts = Vec::new();
        if armor_absorbed > 0 {
            parts.push(format!("Pancerz -{armor_absorbed}"));
        }
        if base_hp_damage > 0 {
            parts.push(format!("HP -{base_hp_damage}"));
        }
        let mut detail = if parts.is_empty() {
            format!("Zablokowane ({raw_amount} fiz.)")
        } else {
            parts.join(" · ")
        };
        if mitigation > 0 {
            detail.push_str(&format!(" (red. {mitigation})"));
        }
        self.push_vital_entry(badge, detail, tone);
    }

    pub fn record_hp_adjust(&mut self, delta: i32) {
        if delta > 0 {
            self.total_healed = self.total_healed.saturating_add(delta);
            self.push_vital_entry(format!("+{delta} HP"), "Leczenie".to_string(), Tone::Emerald);
        } else if delta < 0 {
            let amt = delta.saturating_abs();
            self.total_dmg_taken = self.total_dmg_taken.saturating_add(amt);
            self.push_vital_entry(format!("-{amt} HP"), "Obrażenia ręczne".to_string(), Tone::Rose);
        }
    }

    pub fn record_armor_adjust(&mut self, repair: bool, amount: i32) {
        if repair {
            self.total_healed = self.total_healed.saturating_add(amount);
            self.push_vital_entry(
                format!("+{amount} Panc."),
                "Naprawa pancerza".to_string(),
                Tone::Sky,
            );
        } else {
            self.total_dmg_taken = self.total_dmg_taken.saturating_add(amount);
            self.push_vital_entry(
                format!("-{amount} Panc."),
                "Uszkodzenie pancerza".to_string(),
                Tone::Amber,
            );
        }
    }

    pub fn planned_mana_total(&self) -> i32 {
        self.planned_mana_buffs.values().copied().filter(|&v| v > 0).sum()
    }
}

fn bar_ratios(combat: &game_core::CombatSnapshot) -> (f32, f32, f32, f32, f32) {
    let ap = if combat.max_ap > 0.0 {
        (combat.current_ap / combat.max_ap).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let hp = if combat.base_max_hp > 0 {
        (combat.base_current_hp as f32 / combat.base_max_hp as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let armor = if combat.armor_max_hp > 0 {
        (combat.armor_current_hp as f32 / combat.armor_max_hp as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mp = if combat.max_mana > 0 {
        (combat.current_mana as f32 / combat.max_mana as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mt = if combat.turn_mana_max > 0 {
        (combat.turn_mana_current as f32 / combat.turn_mana_max as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (ap, hp, armor, mp, mt)
}

/// Pre-formatted mana buff row.
pub struct FormattedManaBuffRow {
    pub kind: ManaBuffKind,
    pub label: &'static str,
    pub active_val: i32,
    pub active_label: String,
    pub planned_val: i32,
    pub planned_label: String,
    pub can_dec: bool,
    pub can_inc: bool,
}

/// Pre-formatted roll display (`formula` + optional live calculated bonus badge).
pub struct FormattedRoll {
    pub formula: String,
    pub calc_badge: Option<String>,
}

/// Pre-formatted unlocked weapon action card.
pub struct FormattedSlotAction {
    pub action_index: usize,
    pub card_value: i32,
    pub card_badge: String,
    pub name: String,
    pub ap_cost: f64,
    pub ap_badge: String,
    pub use_btn_label: String,
    pub is_ultimate: bool,
    pub hit: FormattedRoll,
    pub dmg: FormattedRoll,
    pub range: Option<String>,
    pub targets: Option<String>,
    pub turn: Option<String>,
    pub bullets: Vec<String>,
}

/// Pre-formatted state of one weapon stamina slot.
pub enum FormattedSlotContent {
    Empty,
    NoActionsDefined,
    TooLow {
        message: String,
    },
    Unlocked {
        primary: Box<FormattedSlotAction>,
        prev_action_index: Option<usize>,
        next_action_index: Option<usize>,
        variant_label: String,
    },
}

/// Pre-formatted single weapon stamina slot.
pub struct FormattedWeaponSlot {
    pub item_id: u64,
    pub slot_index: usize,
    pub input_slot_idx: Option<usize>,
    pub title: String,
    pub draft_value: String,
    pub used: bool,
    pub error_msg: Option<String>,
    pub content: FormattedSlotContent,
}

/// Pre-formatted cheatsheet row for a weapon's action table.
pub struct FormattedCheatsheetRow {
    pub card_badge: String,
    pub is_ultimate: bool,
    pub name: String,
    pub ap_cost: String,
    pub hit: String,
    pub dmg: String,
    pub range: String,
    pub desc: String,
}

/// Pre-formatted quiver ammo effect row.
pub struct FormattedAmmoAction {
    pub name: String,
    pub hit: FormattedRoll,
    pub dmg: FormattedRoll,
    pub range: Option<String>,
    pub desc: String,
}

/// Pre-formatted quiver ammo stack attached to a ranged weapon.
pub struct FormattedQuiverAmmo {
    pub item_id: u64,
    pub name: String,
    pub qty_label: String,
    pub space_label: String,
    pub description: String,
    pub mod_chips: Vec<String>,
    pub actions: Vec<FormattedAmmoAction>,
}

/// Pre-formatted equipped weapon or shield block in `Broń i Ataki`.
pub struct FormattedBattleWeapon {
    pub item_id: u64,
    pub icon: IconId,
    pub name_label: String,
    pub category_label: &'static str,
    pub space_label: String,
    pub description: String,
    pub mod_chips: Vec<String>,
    pub is_ranged: bool,
    pub cheatsheet_reveal: RevealState,
    pub cheatsheet_toggle_label: String,
    pub cheatsheet_rows: Vec<FormattedCheatsheetRow>,
    pub quiver_reveal: RevealState,
    pub quiver_toggle_label: String,
    pub slots_header: String,
    pub slots: Vec<FormattedWeaponSlot>,
}

/// Phase-1 pre-formatted strings for the Battle (`Walka`) tab (`ADR-005`).
#[derive(Default)]
pub struct BattleScreenStrings {
    pub char_name: String,
    pub level_label: String,

    // Sidebar derived + core stats
    pub side_hp_val: String,
    pub side_def_val: String,
    pub side_ap_val: String,
    pub side_stam_val: String,
    pub side_move_val: String,
    pub side_str_val: String,
    pub side_dex_val: String,
    pub side_wis_val: String,
    pub side_cha_val: String,

    // AP bar
    pub ap_ratio_label: String,

    // Health & Damage card
    pub mitigation_val: String,
    pub mitigation_extra: Option<String>,
    pub base_hp_label: String,
    pub armor_hp_label: String,
    pub total_vital_label: Option<String>,
    pub hp_bar_share: f32,
    pub has_armor: bool,
    pub vital_dmg_sum: Option<String>,
    pub vital_heal_sum: Option<String>,

    // Magic card
    pub mana_pool_label: String,
    pub mana_turn_label: String,
    pub mana_rows: Vec<FormattedManaBuffRow>,
    pub mana_planned_cost: String,
    pub mana_can_activate: bool,
    pub mana_has_active_buffs: bool,

    // Weapons & Quiver
    pub weapons: Vec<FormattedBattleWeapon>,
    pub quiver_ammo: Vec<FormattedQuiverAmmo>,
    /// Lookup table from `SLOT_INPUT_IDS[k]` back to `(item_id, slot_index)`.
    pub slot_input_map: Vec<(u64, usize)>,
}

impl BattleScreenStrings {
    pub fn rebuild(&mut self, engine: &GameEngine, ui: &BattleScreenState) {
        let stats = engine.snapshot();
        let combat = engine.combat_snapshot();

        self.char_name = engine.character.name.clone();
        self.level_label = engine.character.level.to_string();

        self.side_hp_val = format!("{} / {}", combat.base_current_hp, combat.base_max_hp);
        self.side_def_val = stats.defense.total.to_string();
        self.side_ap_val = format_compact_f64(combat.max_ap);
        self.side_stam_val = stats.max_stamina.total.to_string();
        self.side_move_val = stats.movement.total.to_string();

        self.side_str_val = stats.str.total.to_string();
        self.side_dex_val = stats.dex.total.to_string();
        self.side_wis_val = stats.wis.total.to_string();
        self.side_cha_val = stats.cha.total.to_string();

        // AP bar
        self.ap_ratio_label = format!(
            "{} / {} PA",
            format_compact_f64(combat.current_ap),
            format_compact_f64(combat.max_ap)
        );

        // Survival & Damage card
        self.mitigation_val = combat.total_mitigation.to_string();
        self.mitigation_extra = if combat.mana_damage_reduction > 0 {
            Some(format!(
                "({}+{} mag.)",
                combat.armor_reduction, combat.mana_damage_reduction
            ))
        } else {
            None
        };
        self.base_hp_label = format!("{} / {}", combat.base_current_hp, combat.base_max_hp);
        self.has_armor = combat.armor_max_hp > 0;
        self.armor_hp_label = if self.has_armor {
            format!("{} / {}", combat.armor_current_hp, combat.armor_max_hp)
        } else {
            "0 / 0".to_string()
        };
        if self.has_armor {
            let total_max = (combat.base_max_hp + combat.armor_max_hp).max(1) as f32;
            self.hp_bar_share = (combat.base_max_hp as f32 / total_max).clamp(0.18, 0.82);
            self.total_vital_label = Some(format!(
                "{} / {}",
                combat.base_current_hp + combat.armor_current_hp,
                combat.base_max_hp + combat.armor_max_hp
            ));
        } else {
            self.hp_bar_share = 1.0;
            self.total_vital_label = None;
        }
        self.vital_dmg_sum = (ui.total_dmg_taken > 0).then(|| format!("-{}", ui.total_dmg_taken));
        self.vital_heal_sum = (ui.total_healed > 0).then(|| format!("+{}", ui.total_healed));

        // Magic card
        self.mana_pool_label = format!("{} / {}", combat.current_mana, combat.max_mana);
        self.mana_turn_label = format!("{} / {}", combat.turn_mana_current, combat.turn_mana_max);

        let planned_total = ui.planned_mana_total();
        let remaining_turn = (combat.turn_mana_available - planned_total).max(0);
        self.mana_rows = ManaBuffKind::ALL
            .iter()
            .map(|&kind| {
                let active_val = combat.mana_buffs.get(&kind).copied().unwrap_or(0).max(0);
                let planned_val = ui.planned_mana_buffs.get(&kind).copied().unwrap_or(0).max(0);
                let active_label = format!("+{active_val}");
                FormattedManaBuffRow {
                    kind,
                    label: kind.display_name(),
                    active_val,
                    active_label,
                    planned_val,
                    planned_label: planned_val.to_string(),
                    can_dec: planned_val > 0,
                    can_inc: remaining_turn > 0,
                }
            })
            .collect();
        self.mana_planned_cost = planned_total.to_string();
        self.mana_can_activate = planned_total > 0
            && planned_total <= combat.current_mana
            && planned_total <= combat.turn_mana_available;
        self.mana_has_active_buffs = combat.mana_buffs.values().any(|&v| v > 0);

        // Quiver ammo (shared for all ranged weapons)
        self.quiver_ammo = engine
            .inventory
            .iter()
            .filter(|i| i.location == ItemLocation::Quiver && i.container.is_none())
            .map(|ammo| format_quiver_ammo(ammo, &stats))
            .collect();

        // Equipped weapons & shields + Stamina Slots
        self.slot_input_map.clear();
        self.weapons = engine
            .inventory
            .iter()
            .filter(|i| {
                i.location == ItemLocation::Equipped
                    && matches!(
                        i.category,
                        ItemCategory::Melee | ItemCategory::Ranged | ItemCategory::Shield
                    )
            })
            .map(|item| {
                format_battle_weapon(
                    item,
                    engine,
                    ui,
                    &stats,
                    combat.stamina_slots,
                    self.quiver_ammo.len(),
                    &mut self.slot_input_map,
                )
            })
            .collect();
    }
}

/// Resolves a `"battle-slot-in-K"` field ID into its slot index `K`.
pub fn parse_slot_input_field(field_id: &str) -> Option<usize> {
    SLOT_INPUT_IDS.iter().position(|&id| id == field_id)
}

fn format_roll(raw: &str, stats: &game_core::CharacterStatsSnapshot) -> FormattedRoll {
    let eval = evaluate_roll_formula(raw, stats);
    FormattedRoll {
        formula: eval.raw.clone(),
        calc_badge: eval.calc_badge(),
    }
}

fn format_range_optional(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "-" || trimmed == "—" {
        return None;
    }
    let lower = trimmed.to_lowercase();
    if matches!(lower.as_str(), "mele" | "melee" | "wręcz" | "broń krótka") {
        return None;
    }
    if trimmed.contains('/') {
        let parts: Vec<&str> = trimmed.split('/').map(str::trim).filter(|s| !s.is_empty()).collect();
        let nums: Vec<&str> = parts
            .iter()
            .copied()
            .filter(|p| p.parse::<f64>().is_ok())
            .collect();
        let texts: Vec<&str> = parts
            .iter()
            .copied()
            .filter(|p| p.parse::<f64>().is_err())
            .collect();
        if nums.len() >= 2 {
            let mut out = format!("Efektywny: {} | Maks: {}", nums[0], nums[1]);
            if !texts.is_empty() {
                out.push_str(&format!(" ({})", texts.join(", ")));
            }
            return Some(out);
        }
    }
    Some(trimmed.to_string())
}

fn format_targets_optional(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "-" || trimmed == "—" || trimmed == "1" {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn format_turn_optional(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "-" || trimmed == "—" {
        return None;
    }
    let normalized = match trimmed {
        "Gracz" => "Gracza",
        "Gracza/Soj" => "Gracza/Sojusznika",
        "Sojusznika/Wro" | "Sojusznka/Wro" => "Sojusznika/Wroga",
        other => other,
    };
    if normalized.eq_ignore_ascii_case("gracza") {
        None
    } else {
        Some(normalized.to_string())
    }
}

fn format_slot_action(
    action_index: usize,
    act: &ActionCard,
    stats: &game_core::CharacterStatsSnapshot,
) -> FormattedSlotAction {
    let ap_str = format_compact_f64(act.action_cost);
    let bullets: Vec<String> = act
        .description
        .split("||")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    FormattedSlotAction {
        action_index,
        card_value: act.card_value,
        card_badge: format!("Karta {}+", act.card_value),
        name: act.action_name.clone(),
        ap_cost: act.action_cost,
        ap_badge: format!("{ap_str} PA"),
        use_btn_label: format!("Użyj Atak ({ap_str} PA)"),
        is_ultimate: act.card_value >= ULTIMATE_CARD_VALUE,
        hit: format_roll(&act.hit_roll, stats),
        dmg: format_roll(&act.damage_roll, stats),
        range: format_range_optional(&act.range),
        targets: format_targets_optional(&act.targets),
        turn: format_turn_optional(&act.turn_execution),
        bullets,
    }
}

fn stat_short_label(stat: &StatKey) -> &str {
    match stat {
        StatKey::Str => "SIŁ",
        StatKey::Dex => "ZWI",
        StatKey::Wis => "WIE",
        StatKey::Cha => "CHA",
        StatKey::MaxHp => "Max HP",
        StatKey::Defense => "Obrona",
        StatKey::MaxAp => "PA",
        StatKey::MaxStamina => "Wytrwałość",
        StatKey::Movement => "Ruch",
        StatKey::MaxMana => "Max Mana",
        StatKey::ManaPerTurn => "Mana/tura",
        StatKey::MaxArmorSlots => "Sloty zbroi",
        StatKey::QuickSpace => "Podręczne",
        StatKey::BackpackSpace => "Plecak",
        StatKey::BackSpace => "Plecy",
        StatKey::QuiverSpace => "Kołczan",
        StatKey::Custom(name) => name.as_str(),
    }
}

fn format_quiver_ammo(
    ammo: &InventoryItem,
    stats: &game_core::CharacterStatsSnapshot,
) -> FormattedQuiverAmmo {
    let mod_chips = ammo
        .modifiers
        .iter()
        .map(|m| {
            format!(
                "{} {:+}",
                stat_short_label(&m.stat),
                m.value.round() as i32
            )
        })
        .collect();
    let actions = ammo
        .actions
        .iter()
        .map(|act| FormattedAmmoAction {
            name: if act.action_name.trim().is_empty() {
                "Efekt amunicji".to_string()
            } else {
                act.action_name.clone()
            },
            hit: format_roll(&act.hit_roll, stats),
            dmg: format_roll(&act.damage_roll, stats),
            range: format_range_optional(&act.range),
            desc: act.description.clone(),
        })
        .collect();
    let space_label = if ammo.space_taken > 0.0 {
        format!("Masa: {}", format_compact_f64(ammo.space_taken))
    } else {
        String::new()
    };
    FormattedQuiverAmmo {
        item_id: ammo.id,
        name: ammo.name.clone(),
        qty_label: ammo.quantity.to_string(),
        space_label,
        description: ammo.description.clone(),
        mod_chips,
        actions,
    }
}

fn format_battle_weapon(
    item: &InventoryItem,
    engine: &GameEngine,
    ui: &BattleScreenState,
    stats: &game_core::CharacterStatsSnapshot,
    stamina_slots: usize,
    quiver_count: usize,
    slot_input_map: &mut Vec<(u64, usize)>,
) -> FormattedBattleWeapon {
    let (icon, _) = item_category_visual(item.category, item.space_taken);
    let name_label = if item.quantity > 1 {
        format!("{} (x{})", item.name, item.quantity)
    } else {
        item.name.clone()
    };
    let mod_chips = item
        .modifiers
        .iter()
        .map(|m| {
            format!(
                "{} {}",
                stat_short_label(&m.stat),
                if m.value >= 0.0 {
                    format!("+{}", format_compact_f64(m.value))
                } else {
                    format_compact_f64(m.value)
                }
            )
        })
        .collect();

    let mut sorted_actions: Vec<&ActionCard> = item.actions.iter().collect();
    sorted_actions.sort_by_key(|a| a.card_value);
    let cheatsheet_reveal = ui.open_cheatsheets.state(&item.id);
    let cs_arrow = if cheatsheet_reveal.open { "▲" } else { "▼" };
    let cheatsheet_toggle_label = format!(
        "{cs_arrow} Ściąga kart akcji ({})",
        sorted_actions.len()
    );
    let cheatsheet_rows = sorted_actions
        .iter()
        .map(|act| {
            let desc_parts: Vec<&str> = act
                .description
                .split("||")
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            let desc = if desc_parts.is_empty() {
                "—".to_string()
            } else {
                desc_parts.join(" · ")
            };
            let hit = if act.hit_roll.trim().is_empty() {
                "—".to_string()
            } else {
                act.hit_roll.clone()
            };
            let dmg = if act.damage_roll.trim().is_empty() {
                "—".to_string()
            } else {
                act.damage_roll.clone()
            };
            let range = if act.range.trim().is_empty() {
                "—".to_string()
            } else {
                act.range.clone()
            };
            FormattedCheatsheetRow {
                card_badge: format!("{}+", act.card_value),
                is_ultimate: act.card_value >= ULTIMATE_CARD_VALUE,
                name: act.action_name.clone(),
                ap_cost: format_compact_f64(act.action_cost),
                hit,
                dmg,
                range,
                desc,
            }
        })
        .collect();

    let is_ranged = item.category == ItemCategory::Ranged;
    let quiver_reveal = ui.open_quiver_ammo.state(&item.id);
    let q_arrow = if quiver_reveal.open { "▲" } else { "▼" };
    let quiver_toggle_label = format!("{q_arrow} Amunicja w kołczanie ({quiver_count})");

    let mut slots = Vec::with_capacity(stamina_slots);
    for slot_index in 0..stamina_slots {
        let key = (item.id, slot_index);
        let input_slot_idx = if slot_input_map.len() < MAX_SLOT_INPUTS {
            let idx = slot_input_map.len();
            slot_input_map.push(key);
            Some(idx)
        } else {
            None
        };

        let engine_slot = engine.combat.slot(item.id, slot_index);
        let draft_value = ui.slot_drafts.get(&key).cloned().unwrap_or_else(|| {
            engine_slot
                .and_then(|s| s.card_input)
                .map(|v| v.to_string())
                .unwrap_or_default()
        });
        let used = engine_slot.is_some_and(|s| s.used);
        let error_msg = ui.slot_errors.get(&key).cloned();

        let resolution = resolve_slot_actions(
            &item.actions,
            engine_slot.and_then(|s| s.card_input),
            engine_slot.and_then(|s| s.override_action_index),
        );

        let content = match resolution {
            SlotActionResolution::Empty => FormattedSlotContent::Empty,
            SlotActionResolution::NoActionsDefined => FormattedSlotContent::NoActionsDefined,
            SlotActionResolution::TooLow {
                entered,
                lowest_required,
            } => FormattedSlotContent::TooLow {
                message: format!(
                    "Wpisana karta ({entered}) jest za niska. Najniższy wariant wymaga karty {lowest_required}+."
                ),
            },
            SlotActionResolution::Unlocked {
                primary_index,
                primary,
                alternatives,
            } => {
                let primary_fmt = format_slot_action(primary_index, primary, stats);
                let mut all_unlocked: Vec<(usize, &ActionCard)> = alternatives;
                all_unlocked.push((primary_index, primary));
                all_unlocked.sort_by_key(|(idx, a)| (a.card_value, *idx));
                let cur_pos = all_unlocked
                    .iter()
                    .position(|(idx, _)| *idx == primary_index)
                    .unwrap_or(0);
                let prev_action_index = cur_pos.checked_sub(1).map(|p| all_unlocked[p].0);
                let next_action_index = all_unlocked.get(cur_pos + 1).map(|(idx, _)| *idx);
                let variant_label = format!("Wariant {} / {}", cur_pos + 1, all_unlocked.len());
                FormattedSlotContent::Unlocked {
                    primary: Box::new(primary_fmt),
                    prev_action_index,
                    next_action_index,
                    variant_label,
                }
            }
        };

        slots.push(FormattedWeaponSlot {
            item_id: item.id,
            slot_index,
            input_slot_idx,
            title: format!("Slot {}", slot_index + 1),
            draft_value,
            used,
            error_msg,
            content,
        });
    }

    FormattedBattleWeapon {
        item_id: item.id,
        icon,
        name_label,
        category_label: item.category.display_name(),
        space_label: format!("Masa: {}", format_compact_f64(item.space_taken)),
        description: item.description.clone(),
        mod_chips,
        is_ranged,
        cheatsheet_reveal,
        cheatsheet_toggle_label,
        cheatsheet_rows,
        quiver_reveal,
        quiver_toggle_label,
        slots_header: format!("Sloty Wytrwałości ({stamina_slots})"),
        slots,
    }
}

/// Renders the sticky top AP & Round bar pinned above the scrollable Battle content.
pub fn render_battle_ap_bar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render BattleScreenState,
    strings: &'render BattleScreenStrings,
    actions_out: &mut Vec<BattleUiAction>,
) {
    let t = ctx.theme;
    let amber = t.palette(Tone::Amber);
    let bar_w = AP_BAR_MAX_W.min((ctx.input.width - f32::from(t.space_xl)).max(320.0));

    let mut center_wrap = Declaration::new();
    center_wrap
        .layout()
        .width(grow!())
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Center,
            LayoutAlignmentY::Top,
        ))
        .direction(LayoutDirection::TopToBottom)
        .end();

    let mut bar = Declaration::new();
    bar.id(clay.id("battle-sticky-ap-bar"))
        .layout()
        .width(fixed!(bar_w))
        .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
        .child_gap(t.space_md)
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Left,
            LayoutAlignmentY::Center,
        ))
        .direction(LayoutDirection::LeftToRight)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(amber.border)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_panel);
    ctx.register_meta(
        clay.id("battle-sticky-ap-bar"),
        Some(ElementMeta::new("battle-ap-bar", "region")),
    );

    clay.with(&center_wrap, |clay| {
        clay.with(&bar, |clay| {
            // Progress gauge block (smooth glide + trailing spend ghost)
            ui_grow(clay, |clay| {
                ui_animated_progress_bar(
                    clay,
                    ctx,
                    &AnimatedProgressBarConfig {
                        id: "battle-ap-progress",
                        label: Some("Punkty Akcji"),
                        value_text: Some(&strings.ap_ratio_label),
                        state: ui.ap_bar,
                        tone: Tone::Amber,
                        trail_tone: Some(Tone::Rose),
                        height: MAIN_BAR_H,
                        meta: Some(ElementMeta::new("battle-ap-progress", "progressbar")),
                    },
                );
            });

            // Manual AP controls: -0.5 | input | Ustaw | +0.5 (uniform toolbar height)
            let ctrl_h = t.toolbar_control_h;
            ui_row_fit(clay, t.space_xs, |clay| {
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig::new("battle-ap-dec", "−0.5")
                        .with_style(ButtonStyle::Subtle(Tone::Neutral))
                        .with_size(ButtonSize::Sm)
                        .with_height(ctrl_h)
                        .with_test_id(),
                ) {
                    actions_out.push(BattleUiAction::Command(GameCommand::ModifyActionPoints {
                        delta: -0.5,
                    }));
                }

                let ap_in = ui_text_input(
                    clay,
                    ctx,
                    &TextInputConfig {
                        kind: OverlayKind::Number,
                        width: fixed!(AP_INPUT_W),
                        height: Some(ctrl_h),
                        font_id: FONT_MONO,
                        meta: Some(ElementMeta::new("battle-ap-input", "textbox")),
                        ..TextInputConfig::new(FIELD_BATTLE_AP, &ui.ap_draft, "PA")
                    },
                );
                if ap_in.focused && ctx.input.key_enter {
                    actions_out.push(BattleUiAction::SetApFromDraft);
                }

                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig::new("battle-ap-set", "Ustaw")
                        .with_style(ButtonStyle::Outline(Tone::Amber))
                        .with_size(ButtonSize::Sm)
                        .with_height(ctrl_h)
                        .with_test_id(),
                ) {
                    actions_out.push(BattleUiAction::SetApFromDraft);
                }

                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig::new("battle-ap-inc", "+0.5")
                        .with_style(ButtonStyle::Subtle(Tone::Neutral))
                        .with_size(ButtonSize::Sm)
                        .with_height(ctrl_h)
                        .with_test_id(),
                ) {
                    actions_out.push(BattleUiAction::Command(GameCommand::ModifyActionPoints {
                        delta: 0.5,
                    }));
                }
            });

            // Next Round CTA (matches toolbar height, no round counter)
            if ui_button(
                clay,
                ctx,
                &ButtonConfig::new("battle-next-round", "Nowa runda →")
                    .with_style(ButtonStyle::Solid(Tone::Emerald))
                    .with_size(ButtonSize::Md)
                    .with_height(ctrl_h)
                    .with_test_id(),
            ) {
                actions_out.push(BattleUiAction::Command(GameCommand::NextRound));
            }
        });
    });
}

/// Renders the scrollable Battle (`Walka`) dashboard body:
/// Left Sidebar (`Statystyki Postaci` + `Szczegóły Zbroi`) + Right Main Column
/// (`Zdrowie & Obrażenia` | `Magia i Efekty`, followed by full-width `Broń i Ataki`).
pub fn render_battle_screen<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render BattleScreenState,
    strings: &'render BattleScreenStrings,
    scroll_offset_y: f32,
    actions_out: &mut Vec<BattleUiAction>,
    render_below_sidebar: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>, Option<f32>),
{
    let t = ctx.theme;
    let wide = ctx.input.width >= WIDE_SPLIT_THRESHOLD;

    let page_cfg = if wide {
        PageContainerConfig {
            id: Some("battle-page-root"),
            ..PageContainerConfig::row(t.space_lg)
        }
    } else {
        PageContainerConfig {
            id: Some("battle-page-root"),
            ..PageContainerConfig::column(t.space_lg)
        }
    };

    ui_page_container(clay, ctx, &page_cfg, |clay, ctx| {
        let t = ctx.theme;

        // 1. Left Sidebar: Statystyki Postaci + Roll20 Feed (sticky on wide layouts, clamped to right column height)
        let sidebar_stack_id = clay.id("battle-sidebar-stack");
        let main_col_id = clay.id("battle-main-col");
        let page_scroll_h = clay
            .bounding_box(clay.id("page-scroll"))
            .map_or(ctx.input.height, |b| b.height);
        let sticky_y = if wide {
            let sidebar_h = clay.bounding_box(sidebar_stack_id).map_or(0.0, |b| b.height);
            let main_h = clay.bounding_box(main_col_id).map_or(0.0, |b| b.height);
            let max_sticky = (main_h - sidebar_h).max(0.0);
            // If the combined sidebar (Stats + Roll20) is taller than the scroll viewport, let the
            // user scroll the bottom of Roll20 (including its bottom border) cleanly into view first.
            let overflow_h = (sidebar_h - page_scroll_h + f32::from(t.space_sm)).max(0.0);
            (scroll_offset_y - overflow_h).clamp(0.0, max_sticky).floor()
        } else {
            0.0
        };

        let mut sidebar_decl = Declaration::new();
        sidebar_decl
            .layout()
            .width(if wide { fixed!(SIDEBAR_W) } else { grow!() })
            .direction(LayoutDirection::TopToBottom)
            .end();
        clay.with(&sidebar_decl, |clay| {
            if sticky_y > 0.5 {
                let mut spacer = Declaration::new();
                spacer.layout().width(grow!()).height(fixed!(sticky_y)).end();
                clay.with(&spacer, |_| {});
            }
            let mut stack_decl = Declaration::new();
            stack_decl
                .id(sidebar_stack_id)
                .layout()
                .width(grow!())
                .child_gap(t.space_md)
                .direction(LayoutDirection::TopToBottom)
                .end();
            clay.with(&stack_decl, |clay| {
                render_battle_sidebar(clay, ctx, strings);
                render_below_sidebar(clay, ctx, None);
            });
        });

        // 2. Right Main Column: Survival + Magic row, then full-width Weapons & Action Card Slots
        let mut main_col = Declaration::new();
        main_col
            .id(main_col_id)
            .layout()
            .width(grow!())
            .child_gap(t.space_lg)
            .direction(LayoutDirection::TopToBottom)
            .end();
        clay.with(&main_col, |clay| {
            let two_col_top = ctx.input.width >= TOP_ROW_SPLIT_THRESHOLD;
            if two_col_top {
                ui_row(clay, t.space_lg, |clay| {
                    let mut left = Declaration::new();
                    left.layout()
                        .width(Sizing::Percent(SURVIVAL_COL_FRAC))
                        .height(grow!())
                        .direction(LayoutDirection::TopToBottom)
                        .end();
                    clay.with(&left, |clay| {
                        render_survival_card(clay, ctx, ui, strings, true, actions_out);
                    });

                    let mut right = Declaration::new();
                    right
                        .layout()
                        .width(Sizing::Percent(MAGIC_COL_FRAC))
                        .height(grow!())
                        .direction(LayoutDirection::TopToBottom)
                        .end();
                    clay.with(&right, |clay| {
                        render_magic_card(clay, ctx, ui, strings, true, actions_out);
                    });
                });
            } else {
                render_survival_card(clay, ctx, ui, strings, false, actions_out);
                render_magic_card(clay, ctx, ui, strings, false, actions_out);
            }

            // 3. Full-width Weapons & Action Card Slots (SUPER IMPORTANT)
            render_weapons_section(clay, ctx, strings, actions_out);
        });
    });
}

fn render_battle_sidebar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    strings: &'render BattleScreenStrings,
) {
    let t = ctx.theme;
    let amber = t.palette(Tone::Amber);

    ui_card(
        clay,
        ctx,
        &CardConfig {
            meta: Some(ElementMeta::new("battle-sidebar-card", "region")),
            ..CardConfig::new("battle-sidebar-card")
        },
        |clay, ctx| {
            // 1. Header: BarChart icon + STATYSTYKI POSTACI + Level numeric Amber pill
            ui_row_center(clay, t.space_sm, |clay| {
                ui_icon(
                    clay,
                    ctx,
                    "battle-side-hdr-ico",
                    0,
                    IconId::BarChart,
                    t.icon_md,
                    amber.text,
                );
                ui_grow(clay, |clay| {
                    ui_text_nowrap(
                        clay,
                        "STATYSTYKI POSTACI",
                        FONT_SANS_BOLD,
                        t.font_sm,
                        t.text_primary,
                    );
                });
                render_stat_value_pill(clay, t, &strings.level_label, Tone::Amber);
            });

            ui_hairline(clay, ctx);

            // 2. Character Name Strip: POSTAĆ: <Name>
            let mut name_row = Declaration::new();
            name_row
                .layout()
                .width(grow!())
                .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
                .child_gap(t.space_sm)
                .child_alignment(Alignment::new(
                    LayoutAlignmentX::Left,
                    LayoutAlignmentY::Center,
                ))
                .direction(LayoutDirection::LeftToRight)
                .end()
                .corner_radius()
                .all(t.radius_md)
                .end()
                .border()
                .color(t.border_subtle)
                .all_directions(t.border_thin)
                .end()
                .background_color(t.bg_sunken);
            clay.with(&name_row, |clay| {
                ui_grow(clay, |clay| {
                    ui_text_nowrap(clay, "POSTAĆ:", FONT_SANS_BOLD, t.font_xs, t.text_muted);
                });
                ui_text_nowrap(clay, &strings.char_name, FONT_SANS_BOLD, t.font_sm, t.text_primary);
            });

            // 3. Derived Combat Stat Pills (Icon + Colored Label + Matching Value Badge)
            let derived_rows = [
                (IconId::Heart, "Zdrowie", strings.side_hp_val.as_str(), Tone::Emerald),
                (IconId::Shield, "Obrona", strings.side_def_val.as_str(), Tone::Primary),
                (IconId::Zap, "Punkty Akcji", strings.side_ap_val.as_str(), Tone::Amber),
                (IconId::Flame, "Wytrwałość", strings.side_stam_val.as_str(), Tone::Rose),
                (IconId::Footprints, "Ruch", strings.side_move_val.as_str(), Tone::Sky),
            ];
            for (idx, (icon, label, val, tone)) in derived_rows.into_iter().enumerate() {
                let pal = t.palette(tone);
                let mut row = Declaration::new();
                row.id(clay.id_index("battle-side-derived", idx as u32))
                    .layout()
                    .width(grow!())
                    .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
                    .child_gap(t.space_sm)
                    .child_alignment(Alignment::new(
                        LayoutAlignmentX::Left,
                        LayoutAlignmentY::Center,
                    ))
                    .direction(LayoutDirection::LeftToRight)
                    .end()
                    .corner_radius()
                    .all(t.radius_md)
                    .end()
                    .border()
                    .color(t.border_subtle)
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(t.bg_sunken);
                clay.with(&row, |clay| {
                    ui_icon(
                        clay,
                        ctx,
                        "battle-side-stat-ico",
                        idx as u32,
                        icon,
                        t.icon_md,
                        pal.text,
                    );
                    ui_grow(clay, |clay| {
                        ui_text_nowrap(clay, label, FONT_SANS_BOLD, t.font_sm, pal.text);
                    });
                    render_stat_value_pill(clay, t, val, tone);
                });
            }

            ui_hairline(clay, ctx);

            // 4. Core Attributes (ATRYBUTY BAZOWE) — 4 full-width colored tinted rows
            ui_text_nowrap(clay, "ATRYBUTY BAZOWE", FONT_SANS_BOLD, t.font_xs, t.text_muted);
            let core_rows = [
                ("SIŁA", strings.side_str_val.as_str(), Tone::Amber),
                ("ZWINNOŚĆ", strings.side_dex_val.as_str(), Tone::Emerald),
                ("WIEDZA", strings.side_wis_val.as_str(), Tone::Purple),
                ("CHARYZMA", strings.side_cha_val.as_str(), Tone::Rose),
            ];
            for (idx, (label, val, tone)) in core_rows.into_iter().enumerate() {
                let pal = t.palette(tone);
                let mut row = Declaration::new();
                row.id(clay.id_index("battle-side-attr", idx as u32))
                    .layout()
                    .width(grow!())
                    .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
                    .child_gap(t.space_sm)
                    .child_alignment(Alignment::new(
                        LayoutAlignmentX::Left,
                        LayoutAlignmentY::Center,
                    ))
                    .direction(LayoutDirection::LeftToRight)
                    .end()
                    .corner_radius()
                    .all(t.radius_md)
                    .end()
                    .border()
                    .color(pal.border)
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(pal.bg_subtle);
                clay.with(&row, |clay| {
                    ui_grow(clay, |clay| {
                        ui_text_nowrap(clay, label, FONT_SANS_BOLD, t.font_sm, pal.text_bright);
                    });
                    render_stat_value_pill(clay, t, val, tone);
                });
            }
        },
    );
}

fn render_stat_value_pill<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    value: &'render str,
    tone: Tone,
) {
    let pal = t.palette(tone);
    let mut pill = Declaration::new();
    pill.layout()
        .padding(Padding::new(t.space_sm, t.space_sm, t.space_3xs, t.space_3xs))
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Center,
            LayoutAlignmentY::Center,
        ))
        .end()
        .corner_radius()
        .all(t.radius_xs)
        .end()
        .border()
        .color(pal.border)
        .all_directions(t.border_thin)
        .end()
        .background_color(pal.bg_subtle);
    clay.with(&pill, |clay| {
        ui_text_nowrap(clay, value, FONT_MONO, t.font_sm, pal.text_bright);
    });
}

fn render_survival_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render BattleScreenState,
    strings: &'render BattleScreenStrings,
    stretch_height: bool,
    actions_out: &mut Vec<BattleUiAction>,
) {
    let t = ctx.theme;
    let rose = t.palette(Tone::Rose);
    let amber = t.palette(Tone::Amber);
    let emerald = t.palette(Tone::Emerald);
    let sky = t.palette(Tone::Sky);

    ui_card(
        clay,
        ctx,
        &CardConfig {
            height: if stretch_height {
                grow!()
            } else {
                Sizing::Fit(0.0, f32::MAX)
            },
            meta: Some(ElementMeta::new("battle-survival-card", "region")),
            ..CardConfig::new("battle-survival-card")
        },
        |clay, ctx| {
            // 1. Header: Heart icon + ZDROWIE & OBRAŻENIA (Rose) | Amber Redukcja Obrażeń pill
            ui_row_center(clay, t.space_sm, |clay| {
                ui_icon(
                    clay,
                    ctx,
                    "battle-surv-ico",
                    0,
                    IconId::Heart,
                    t.icon_md,
                    rose.text,
                );
                ui_grow(clay, |clay| {
                    ui_text_nowrap(
                        clay,
                        "ZDROWIE & OBRAŻENIA",
                        FONT_SANS_BOLD,
                        t.font_md,
                        rose.text,
                    );
                });

                let mut mit_pill = Declaration::new();
                mit_pill
                    .layout()
                    .padding(Padding::new(t.space_sm, t.space_sm, t.space_xs, t.space_xs))
                    .child_gap(t.space_xs)
                    .child_alignment(Alignment::new(
                        LayoutAlignmentX::Center,
                        LayoutAlignmentY::Center,
                    ))
                    .direction(LayoutDirection::LeftToRight)
                    .end()
                    .corner_radius()
                    .all(t.radius_sm)
                    .end()
                    .border()
                    .color(amber.border)
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(amber.bg_subtle);
                clay.with(&mit_pill, |clay| {
                    ui_icon(
                        clay,
                        ctx,
                        "battle-mit-ico",
                        0,
                        IconId::Shield,
                        t.icon_sm,
                        amber.text,
                    );
                    ui_text_nowrap(
                        clay,
                        "Redukcja Obrażeń:",
                        FONT_SANS_BOLD,
                        t.font_xs,
                        amber.text,
                    );
                    ui_text_nowrap(
                        clay,
                        &strings.mitigation_val,
                        FONT_MONO,
                        t.font_sm,
                        amber.text_bright,
                    );
                    if let Some(extra) = &strings.mitigation_extra {
                        ui_text_nowrap(clay, extra, FONT_MONO, t.font_2xs, amber.text);
                    }
                });
            });

            ui_hairline(clay, ctx);

            // 2. Unified Dual-Part ZDROWIE + PANCERZ Tactical Gauge
            render_merged_vital_bar(clay, ctx, ui, strings);

            // 3. Inner Box: OTRZYMANE OBRAŻENIA
            let mut dmg_panel = Declaration::new();
            dmg_panel
                .layout()
                .width(grow!())
                .padding(Padding::all(t.space_md))
                .child_gap(t.space_sm)
                .direction(LayoutDirection::TopToBottom)
                .end()
                .corner_radius()
                .all(t.radius_md)
                .end()
                .border()
                .color(t.border_subtle)
                .all_directions(t.border_thin)
                .end()
                .background_color(t.bg_sunken);

            clay.with(&dmg_panel, |clay| {
                // Panel header + right note
                ui_row_center(clay, t.space_sm, |clay| {
                    ui_icon(
                        clay,
                        ctx,
                        "battle-dmg-hdr-ico",
                        0,
                        IconId::ShieldAlert,
                        t.icon_sm,
                        rose.text,
                    );
                    ui_grow(clay, |clay| {
                        ui_text_nowrap(
                            clay,
                            "OTRZYMANE OBRAŻENIA",
                            FONT_SANS_BOLD,
                            t.font_xs,
                            rose.text,
                        );
                    });
                });

                ui_hairline(clay, ctx);

                // Two-column row: ILOŚĆ OBRAŻEŃ | TYP OBRAŻEŃ (Fizyczne / Magiczne)
                ui_row(clay, t.space_md, |clay| {
                    // Left: Amount input
                    let mut left = Declaration::new();
                    left.layout()
                        .width(Sizing::Percent(DMG_AMOUNT_COL_FRAC))
                        .child_gap(t.space_xs)
                        .direction(LayoutDirection::TopToBottom)
                        .end();
                    clay.with(&left, |clay| {
                        ui_text_nowrap(
                            clay,
                            "ILOŚĆ OBRAŻEŃ",
                            FONT_SANS_BOLD,
                            t.font_2xs,
                            t.text_muted,
                        );
                        let dmg_in = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                kind: OverlayKind::Number,
                                width: grow!(),
                                font_id: FONT_MONO,
                                meta: Some(ElementMeta::new("battle-dmg-input", "textbox")),
                                ..TextInputConfig::new(FIELD_BATTLE_DMG, &ui.damage_draft, "1")
                            },
                        );
                        if dmg_in.focused && ctx.input.key_enter {
                            actions_out.push(BattleUiAction::ApplyDamageDraft);
                        }
                    });

                    // Right: Damage Type toggle buttons (Fizyczne | Magiczne)
                    let mut right = Declaration::new();
                    right
                        .layout()
                        .width(Sizing::Percent(DMG_TYPE_COL_FRAC))
                        .child_gap(t.space_xs)
                        .direction(LayoutDirection::TopToBottom)
                        .end();
                    clay.with(&right, |clay| {
                        ui_text_nowrap(
                            clay,
                            "TYP OBRAŻEŃ",
                            FONT_SANS_BOLD,
                            t.font_2xs,
                            t.text_muted,
                        );
                        ui_row(clay, t.space_xs, |clay| {
                            if render_damage_type_btn(
                                clay,
                                ctx,
                                "battle-dmg-type-physical",
                                "Fizyczne",
                                ui.damage_type == DamageType::Physical,
                                Tone::Amber,
                            ) {
                                actions_out
                                    .push(BattleUiAction::SetDamageType(DamageType::Physical));
                            }
                            if render_damage_type_btn(
                                clay,
                                ctx,
                                "battle-dmg-type-magical",
                                "Magiczne",
                                ui.damage_type == DamageType::Magical,
                                Tone::Purple,
                            ) {
                                actions_out
                                    .push(BattleUiAction::SetDamageType(DamageType::Magical));
                            }
                        });
                    });
                });

                // Full-width vibrant Rose CTA: ZADAJ OBRAŻENIA
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig::new("battle-apply-dmg-btn", "ZADAJ OBRAŻENIA")
                        .with_style(ButtonStyle::Solid(Tone::Rose))
                        .with_size(ButtonSize::Md)
                        .with_fill_width(true)
                        .with_test_id(),
                ) {
                    actions_out.push(BattleUiAction::ApplyDamageDraft);
                }
            });

            // 4. Inner Box: RĘCZNA ZMIANA HP & PANCERZA
            let mut manual_panel = Declaration::new();
            manual_panel
                .layout()
                .width(grow!())
                .padding(Padding::all(t.space_md))
                .child_gap(t.space_sm)
                .direction(LayoutDirection::TopToBottom)
                .end()
                .corner_radius()
                .all(t.radius_md)
                .end()
                .border()
                .color(t.border_subtle)
                .all_directions(t.border_thin)
                .end()
                .background_color(t.bg_sunken);

            clay.with(&manual_panel, |clay| {
                ui_row_center(clay, t.space_xs, |clay| {
                    ui_icon(
                        clay,
                        ctx,
                        "battle-manual-ico",
                        0,
                        IconId::Sliders,
                        t.icon_sm,
                        t.text_secondary,
                    );
                    ui_text_nowrap(
                        clay,
                        "RĘCZNA ZMIANA HP & PANCERZA",
                        FONT_SANS_BOLD,
                        t.font_xs,
                        t.text_primary,
                    );
                });

                // Side-by-side manual steppers: [Zdrowie: [1] [+] [-]] | [Pancerz: [1] [+] [-]]
                ui_row(clay, t.space_md, |clay| {
                    // Zdrowie manual sub-card
                    if let Some(heal) = render_manual_adjust_box(
                        clay,
                        ctx,
                        "Zdrowie:",
                        emerald.text,
                        FIELD_BATTLE_HP_STEP,
                        "battle-hp-step-input",
                        &ui.hp_step_draft,
                        "battle-hp-inc",
                        "battle-hp-dec",
                        false,
                    ) {
                        actions_out.push(BattleUiAction::AdjustHpByDraft { heal });
                    }

                    // Pancerz manual sub-card
                    if let Some(repair) = render_manual_adjust_box(
                        clay,
                        ctx,
                        "Pancerz:",
                        sky.text,
                        FIELD_BATTLE_ARMOR_STEP,
                        "battle-armor-step-input",
                        &ui.armor_step_draft,
                        "battle-armor-inc",
                        "battle-armor-dec",
                        !strings.has_armor,
                    ) {
                        actions_out.push(BattleUiAction::AdjustArmorByDraft { repair });
                    }
                });
            });

            // 5. Compact Damage & Healing Log (fills remaining height cleanly)
            render_vital_log_panel(clay, ctx, ui, strings, stretch_height, actions_out);
        },
    );
}

fn render_vital_log_panel<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render BattleScreenState,
    strings: &'render BattleScreenStrings,
    stretch_height: bool,
    actions_out: &mut Vec<BattleUiAction>,
) {
    let t = ctx.theme;
    let rose = t.palette(Tone::Rose);
    let emerald = t.palette(Tone::Emerald);

    let panel_id = clay.id("battle-vital-log");
    ctx.register_meta(panel_id, Some(ElementMeta::new("battle-vital-log", "region")));

    let mut panel = Declaration::new();
    panel
        .id(panel_id)
        .layout()
        .width(grow!())
        .height(if stretch_height {
            grow!()
        } else {
            Sizing::Fit(0.0, f32::MAX)
        })
        .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
        .child_gap(t.space_xs)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(t.border_subtle)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_sunken);

    clay.with(&panel, |clay| {
        ui_row_center(clay, t.space_xs, |clay| {
            ui_grow(clay, |clay| {
                ui_text_nowrap(
                    clay,
                    "HISTORIA OBRAŻEŃ I LECZENIA",
                    FONT_SANS_BOLD,
                    t.font_2xs,
                    t.text_muted,
                );
            });
            if let Some(dmg) = &strings.vital_dmg_sum {
                ui_text_nowrap(clay, dmg, FONT_MONO, t.font_2xs, rose.text);
            }
            if let Some(heal) = &strings.vital_heal_sum {
                ui_text_nowrap(clay, heal, FONT_MONO, t.font_2xs, emerald.text);
            }
            if !ui.vital_log.is_empty()
                && ui_inline_action(
                    clay,
                    ctx,
                    &InlineActionConfig {
                        id_prefix: "battle-log-clear",
                        index: 1,
                        icon: None,
                        label: "Wyczyść",
                        style: ButtonStyle::Ghost,
                        disabled: false,
                        bypass_readonly: true,
                        meta: Some(ElementMeta::new("battle-log-clear", "button")),
                    },
                )
            {
                actions_out.push(BattleUiAction::ClearVitalLog);
            }
        });

        ui_hairline(clay, ctx);

        if ui.vital_log.is_empty() {
            ui_text(
                clay,
                "Brak wpisów.",
                FONT_SANS,
                t.font_2xs,
                t.text_muted,
            );
        } else {
            ui_col(clay, t.space_2xs, |clay| {
                for (i, entry) in ui.vital_log.iter().enumerate() {
                    let pal = t.palette(entry.tone);
                    let mut row = Declaration::new();
                    row.id(clay.id_index("battle-vlog-row", i as u32 + 1))
                        .layout()
                        .width(grow!())
                        .padding(Padding::new(t.space_xs, t.space_xs, t.space_3xs, t.space_3xs))
                        .child_gap(t.space_sm)
                        .child_alignment(Alignment::new(
                            LayoutAlignmentX::Left,
                            LayoutAlignmentY::Center,
                        ))
                        .direction(LayoutDirection::LeftToRight)
                        .end()
                        .corner_radius()
                        .all(t.radius_xs)
                        .end()
                        .background_color(t.bg_panel);
                    clay.with(&row, |clay| {
                        let mut badge = Declaration::new();
                        badge
                            .layout()
                            .padding(Padding::new(t.space_xs, t.space_xs, 1, 1))
                            .child_alignment(Alignment::new(
                                LayoutAlignmentX::Center,
                                LayoutAlignmentY::Center,
                            ))
                            .end()
                            .corner_radius()
                            .all(t.radius_xs)
                            .end()
                            .border()
                            .color(pal.border)
                            .all_directions(t.border_thin)
                            .end()
                            .background_color(pal.bg_subtle);
                        clay.with(&badge, |clay| {
                            ui_text_nowrap(
                                clay,
                                &entry.badge,
                                FONT_MONO,
                                t.font_2xs,
                                pal.text_bright,
                            );
                        });
                        ui_grow(clay, |clay| {
                            ui_text_nowrap(
                                clay,
                                &entry.detail,
                                FONT_SANS,
                                t.font_2xs,
                                t.text_secondary,
                            );
                        });
                    });
                }
            });
        }
    });
}

fn render_merged_vital_bar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render BattleScreenState,
    strings: &'render BattleScreenStrings,
) {
    let t = ctx.theme;
    let emerald = t.palette(Tone::Emerald);
    let sky = t.palette(Tone::Sky);

    let mut card = Declaration::new();
    card.id(clay.id("battle-vital-card"))
        .layout()
        .width(grow!())
        .padding(Padding::all(t.space_md))
        .child_gap(t.space_sm)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(t.border_subtle)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_sunken);

    clay.with(&card, |clay| {
        // Telemetry header: [Heart ZDROWIE 38/39]  [RAZEM 58/69]  [Shield PANCERZ 20/30]
        ui_row_center(clay, t.space_sm, |clay| {
            ui_row_fit(clay, t.space_xs, |clay| {
                ui_icon(clay, ctx, "battle-vital-ico", 1, IconId::Heart, t.icon_sm, emerald.text);
                ui_text_nowrap(clay, "ZDROWIE", FONT_SANS_BOLD, t.font_xs, emerald.text);
                let mut hp_pill = Declaration::new();
                hp_pill
                    .layout()
                    .padding(Padding::new(t.space_xs, t.space_xs, t.space_3xs, t.space_3xs))
                    .child_alignment(Alignment::new(
                        LayoutAlignmentX::Center,
                        LayoutAlignmentY::Center,
                    ))
                    .end()
                    .corner_radius()
                    .all(t.radius_xs)
                    .end()
                    .border()
                    .color(emerald.border)
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(emerald.bg_subtle);
                clay.with(&hp_pill, |clay| {
                    ui_text_nowrap(
                        clay,
                        &strings.base_hp_label,
                        FONT_MONO,
                        t.font_xs,
                        emerald.text_bright,
                    );
                });
            });

            let mut mid = Declaration::new();
            mid.layout()
                .width(grow!())
                .child_alignment(Alignment::new(
                    LayoutAlignmentX::Center,
                    LayoutAlignmentY::Center,
                ))
                .direction(LayoutDirection::LeftToRight)
                .child_gap(t.space_2xs)
                .end();
            clay.with(&mid, |clay| {
                if let Some(tot) = &strings.total_vital_label {
                    ui_text_nowrap(clay, "RAZEM", FONT_SANS_BOLD, t.font_2xs, t.text_muted);
                    ui_text_nowrap(clay, tot, FONT_MONO, t.font_xs, t.text_primary);
                }
            });

            ui_row_fit(clay, t.space_xs, |clay| {
                ui_icon(
                    clay,
                    ctx,
                    "battle-vital-ico",
                    2,
                    IconId::Shield,
                    t.icon_sm,
                    if strings.has_armor { sky.text } else { t.text_muted },
                );
                ui_text_nowrap(
                    clay,
                    "PANCERZ",
                    FONT_SANS_BOLD,
                    t.font_xs,
                    if strings.has_armor { sky.text } else { t.text_muted },
                );
                let mut armor_pill = Declaration::new();
                armor_pill
                    .layout()
                    .padding(Padding::new(t.space_xs, t.space_xs, t.space_3xs, t.space_3xs))
                    .child_alignment(Alignment::new(
                        LayoutAlignmentX::Center,
                        LayoutAlignmentY::Center,
                    ))
                    .end()
                    .corner_radius()
                    .all(t.radius_xs)
                    .end()
                    .border()
                    .color(if strings.has_armor { sky.border } else { t.border_subtle })
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(if strings.has_armor { sky.bg_subtle } else { t.bg_panel });
                clay.with(&armor_pill, |clay| {
                    ui_text_nowrap(
                        clay,
                        &strings.armor_hp_label,
                        FONT_MONO,
                        t.font_xs,
                        if strings.has_armor { sky.text_bright } else { t.text_muted },
                    );
                });
            });
        });

        // Merged dual-chamber animated bar (Emerald HP + Sky Armor)
        let secondary = if strings.has_armor {
            Some(DualBarChamber {
                state: ui.armor_bar,
                share: 1.0 - strings.hp_bar_share,
                tone: Tone::Sky,
                trail_tone: Some(Tone::Amber),
                meta: Some(ElementMeta::new("battle-armor-hp-bar", "progressbar")),
            })
        } else {
            None
        };
        ui_dual_animated_bar(
            clay,
            ctx,
            &DualAnimatedBarConfig {
                id: "battle-vital-bar",
                primary: DualBarChamber {
                    state: ui.hp_bar,
                    share: strings.hp_bar_share,
                    tone: Tone::Emerald,
                    trail_tone: Some(Tone::Rose),
                    meta: Some(ElementMeta::new("battle-base-hp-bar", "progressbar")),
                },
                secondary,
                height: DUAL_VITAL_BAR_H,
                meta: Some(ElementMeta::new("battle-vital-bar", "progressbar")),
            },
        );
    });
}

fn render_damage_type_btn<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: &'static str,
    label: &'static str,
    selected: bool,
    selected_tone: Tone,
) -> bool {
    let t = ctx.theme;
    let pal = t.palette(selected_tone);
    let btn_id = clay.id(id);
    ctx.register_meta(btn_id, Some(ElementMeta::new(id, "radio")));
    let interactive = ctx.can_interact(false);
    let hovered = interactive && clay.pointer_over(btn_id);

    let (bg, border, fg) = if selected {
        (pal.bg_subtle, pal.border, pal.text_bright)
    } else if hovered {
        (t.bg_elevated, t.border_strong, t.text_primary)
    } else {
        (t.bg_panel, t.border_subtle, t.text_primary)
    };

    let mut decl = Declaration::new();
    decl.id(btn_id)
        .layout()
        .width(grow!())
        .height(fixed!(DMG_TYPE_BTN_H))
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Center,
            LayoutAlignmentY::Center,
        ))
        .end()
        .corner_radius()
        .all(t.radius_sm)
        .end()
        .border()
        .color(border)
        .all_directions(t.border_thin)
        .end()
        .background_color(bg);

    let mut clicked = false;
    clay.with(&decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        ui_text_nowrap(clay, label, FONT_SANS_BOLD, t.font_xs, fg);
    });
    clicked
}

/// Returns `Some(true)` on `+` click, `Some(false)` on `−` click.
#[allow(clippy::too_many_arguments)]
fn render_manual_adjust_box<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    label: &'static str,
    label_color: clay_layout::Color,
    field_id: &'static str,
    input_test_id: &'static str,
    draft_value: &'render str,
    inc_id: &'static str,
    dec_id: &'static str,
    disabled: bool,
) -> Option<bool> {
    let t = ctx.theme;
    let mut box_decl = Declaration::new();
    box_decl
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
        .child_gap(t.space_xs)
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Left,
            LayoutAlignmentY::Center,
        ))
        .direction(LayoutDirection::LeftToRight)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(t.border_subtle)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_panel);

    let mut result = None;
    clay.with(&box_decl, |clay| {
        ui_grow(clay, |clay| {
            ui_text_nowrap(clay, label, FONT_SANS_BOLD, t.font_sm, label_color);
        });

        let ctrl_h = t.toolbar_control_h;
        ui_text_input(
            clay,
            ctx,
            &TextInputConfig {
                kind: OverlayKind::Number,
                width: fixed!(STEP_INPUT_W),
                height: Some(ctrl_h),
                font_id: FONT_MONO,
                disabled,
                meta: Some(ElementMeta::new(input_test_id, "textbox")),
                ..TextInputConfig::new(field_id, draft_value, "1")
            },
        );

        let mut inc_wrap = Declaration::new();
        inc_wrap.layout().width(fixed!(STEP_BTN_W)).end();
        clay.with(&inc_wrap, |clay| {
            if ui_button(
                clay,
                ctx,
                &ButtonConfig::new(inc_id, "+")
                    .with_style(ButtonStyle::Subtle(Tone::Neutral))
                    .with_size(ButtonSize::Sm)
                    .with_height(ctrl_h)
                    .with_fill_width(true)
                    .with_disabled(disabled)
                    .with_test_id(),
            ) {
                result = Some(true);
            }
        });

        let mut dec_wrap = Declaration::new();
        dec_wrap.layout().width(fixed!(STEP_BTN_W)).end();
        clay.with(&dec_wrap, |clay| {
            if ui_button(
                clay,
                ctx,
                &ButtonConfig::new(dec_id, "−")
                    .with_style(ButtonStyle::Subtle(Tone::Neutral))
                    .with_size(ButtonSize::Sm)
                    .with_height(ctrl_h)
                    .with_fill_width(true)
                    .with_disabled(disabled)
                    .with_test_id(),
            ) {
                result = Some(false);
            }
        });
    });
    result
}

fn render_magic_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render BattleScreenState,
    strings: &'render BattleScreenStrings,
    stretch_height: bool,
    actions_out: &mut Vec<BattleUiAction>,
) {
    let t = ctx.theme;
    let purple = t.palette(Tone::Purple);
    let amber = t.palette(Tone::Amber);

    ui_card(
        clay,
        ctx,
        &CardConfig {
            height: if stretch_height {
                grow!()
            } else {
                Sizing::Fit(0.0, f32::MAX)
            },
            meta: Some(ElementMeta::new("battle-magic-card", "region")),
            ..CardConfig::new("battle-magic-card")
        },
        |clay, ctx| {
            // 1. Header: Sparkles icon (Purple) + MAGIA I EFEKTY
            ui_row_center(clay, t.space_sm, |clay| {
                ui_icon(
                    clay,
                    ctx,
                    "battle-mag-ico",
                    0,
                    IconId::Sparkles,
                    t.icon_md,
                    purple.text,
                );
                ui_text_nowrap(
                    clay,
                    "MAGIA I EFEKTY",
                    FONT_SANS_BOLD,
                    t.font_md,
                    t.text_primary,
                );
            });

            ui_hairline(clay, ctx);

            // 2. Stacked Rounded Progress Sub-Cards: PULA MANA (Purple) & MANA NA TURĘ (Sky)
            render_mana_bar_subcard(
                clay,
                ctx,
                "battle-mana-pool-bar",
                0,
                IconId::Sparkles,
                "PULA MANA:",
                &strings.mana_pool_label,
                ui.mana_pool_bar,
                Tone::Purple,
                Some(Tone::Amber),
            );
            render_mana_bar_subcard(
                clay,
                ctx,
                "battle-mana-turn-bar",
                1,
                IconId::Hourglass,
                "MANA NA TURĘ:",
                &strings.mana_turn_label,
                ui.mana_turn_bar,
                Tone::Sky,
                Some(Tone::Purple),
            );

            // 3. 8 Stacked Dark Sunken Buff Rows with Right-Aligned Controls
            ui_col(clay, t.space_xs, |clay| {
                for (i, row) in strings.mana_rows.iter().enumerate() {
                    let mut strip = Declaration::new();
                    strip
                        .id(clay.id_index("battle-mana-row", i as u32))
                        .layout()
                        .width(grow!())
                        .padding(Padding::new(t.space_md, t.space_md, t.space_xs, t.space_xs))
                        .child_gap(t.space_sm)
                        .child_alignment(Alignment::new(
                            LayoutAlignmentX::Left,
                            LayoutAlignmentY::Center,
                        ))
                        .direction(LayoutDirection::LeftToRight)
                        .end()
                        .corner_radius()
                        .all(t.radius_md)
                        .end()
                        .border()
                        .color(if row.planned_val > 0 {
                            purple.border
                        } else {
                            t.border_subtle
                        })
                        .all_directions(t.border_thin)
                        .end()
                        .background_color(t.bg_sunken);

                    clay.with(&strip, |clay| {
                        ui_grow(clay, |clay| {
                            ui_row_center(clay, t.space_xs, |clay| {
                                ui_text_nowrap(
                                    clay,
                                    row.label,
                                    FONT_SANS_BOLD,
                                    t.font_sm,
                                    t.text_primary,
                                );
                                if row.active_val > 0 {
                                    ui_chip(
                                        clay,
                                        ctx,
                                        &row.active_label,
                                        Tone::Emerald,
                                        ChipStyle::Subtle,
                                    );
                                } else {
                                    ui_text_nowrap(
                                        clay,
                                        &row.active_label,
                                        FONT_MONO,
                                        t.font_xs,
                                        t.text_muted,
                                    );
                                }
                            });
                        });

                        // Right-aligned controls: [ − ]  0  [ + ]
                        ui_row_fit(clay, t.space_xs, |clay| {
                            let dec_meta = match row.kind {
                                ManaBuffKind::Defense => Some(ElementMeta::new("battle-mana-dec-def", "button")),
                                ManaBuffKind::ActionPoints => Some(ElementMeta::new("battle-mana-dec-ap", "button")),
                                ManaBuffKind::Stamina => Some(ElementMeta::new("battle-mana-dec-stam", "button")),
                                ManaBuffKind::Movement => Some(ElementMeta::new("battle-mana-dec-move", "button")),
                                ManaBuffKind::DamageReduction => Some(ElementMeta::new("battle-mana-dec-dr", "button")),
                                ManaBuffKind::Heal => Some(ElementMeta::new("battle-mana-dec-heal", "button")),
                                ManaBuffKind::RerollDice => Some(ElementMeta::new("battle-mana-dec-reroll", "button")),
                                ManaBuffKind::Other => Some(ElementMeta::new("battle-mana-dec-other", "button")),
                            };
                            let inc_meta = match row.kind {
                                ManaBuffKind::Defense => Some(ElementMeta::new("battle-mana-inc-def", "button")),
                                ManaBuffKind::ActionPoints => Some(ElementMeta::new("battle-mana-inc-ap", "button")),
                                ManaBuffKind::Stamina => Some(ElementMeta::new("battle-mana-inc-stam", "button")),
                                ManaBuffKind::Movement => Some(ElementMeta::new("battle-mana-inc-move", "button")),
                                ManaBuffKind::DamageReduction => Some(ElementMeta::new("battle-mana-inc-dr", "button")),
                                ManaBuffKind::Heal => Some(ElementMeta::new("battle-mana-inc-heal", "button")),
                                ManaBuffKind::RerollDice => Some(ElementMeta::new("battle-mana-inc-reroll", "button")),
                                ManaBuffKind::Other => Some(ElementMeta::new("battle-mana-inc-other", "button")),
                            };

                            let mut dec_wrap = Declaration::new();
                            dec_wrap.layout().width(fixed!(MANA_BTN_W)).end();
                            clay.with(&dec_wrap, |clay| {
                                if ui_button_indexed(
                                    clay,
                                    ctx,
                                    i as u32,
                                    &ButtonConfig::new("battle-mana-dec", "−")
                                        .with_style(ButtonStyle::Subtle(Tone::Rose))
                                        .with_size(ButtonSize::Sm)
                                        .with_fill_width(true)
                                        .with_disabled(!row.can_dec)
                                        .with_meta(dec_meta),
                                ) {
                                    actions_out.push(BattleUiAction::AdjustPlannedMana {
                                        kind: row.kind,
                                        delta: -1,
                                    });
                                }
                            });

                            let mut cnt_box = Declaration::new();
                            cnt_box
                                .layout()
                                .width(fixed!(MANA_COUNT_W))
                                .child_alignment(Alignment::new(
                                    LayoutAlignmentX::Center,
                                    LayoutAlignmentY::Center,
                                ))
                                .end();
                            clay.with(&cnt_box, |clay| {
                                ui_text_nowrap(
                                    clay,
                                    &row.planned_label,
                                    FONT_MONO,
                                    t.font_sm,
                                    if row.planned_val > 0 {
                                        amber.text_bright
                                    } else {
                                        t.text_muted
                                    },
                                );
                            });

                            let mut inc_wrap = Declaration::new();
                            inc_wrap.layout().width(fixed!(MANA_BTN_W)).end();
                            clay.with(&inc_wrap, |clay| {
                                if ui_button_indexed(
                                    clay,
                                    ctx,
                                    i as u32,
                                    &ButtonConfig::new("battle-mana-inc", "+")
                                        .with_style(ButtonStyle::Subtle(Tone::Emerald))
                                        .with_size(ButtonSize::Sm)
                                        .with_fill_width(true)
                                        .with_disabled(!row.can_inc)
                                        .with_meta(inc_meta),
                                ) {
                                    actions_out.push(BattleUiAction::AdjustPlannedMana {
                                        kind: row.kind,
                                        delta: 1,
                                    });
                                }
                            });
                        });
                    });
                }
            });

            ui_hairline(clay, ctx);

            // 4. Footer: Planowany Koszt: <N> MP  |  [Anuluj]  [Aktywuj]
            ui_row_center(clay, t.space_sm, |clay| {
                ui_grow(clay, |clay| {
                    ui_row_center(clay, t.space_2xs, |clay| {
                        ui_text_nowrap(
                            clay,
                            "Planowany Koszt:",
                            FONT_SANS_BOLD,
                            t.font_sm,
                            t.text_primary,
                        );
                        ui_text_nowrap(
                            clay,
                            &strings.mana_planned_cost,
                            FONT_MONO,
                            t.font_sm,
                            amber.text_bright,
                        );
                        ui_text_nowrap(clay, "MP", FONT_SANS_BOLD, t.font_sm, t.text_primary);
                    });
                });

                if strings.mana_has_active_buffs
                    && ui_button(
                        clay,
                        ctx,
                        &ButtonConfig::new("battle-mana-cancel-btn", "Anuluj")
                            .with_style(ButtonStyle::Outline(Tone::Rose))
                            .with_size(ButtonSize::Sm)
                            .with_test_id(),
                    )
                {
                    actions_out.push(BattleUiAction::Command(GameCommand::CancelManaEffects));
                }

                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig::new("battle-mana-activate-btn", "Aktywuj")
                        .with_style(ButtonStyle::Solid(Tone::Purple))
                        .with_size(ButtonSize::Md)
                        .with_disabled(!strings.mana_can_activate)
                        .with_test_id(),
                ) {
                    actions_out.push(BattleUiAction::ActivatePlannedMana);
                }
            });
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn render_mana_bar_subcard<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: &'static str,
    icon_idx: u32,
    icon: IconId,
    title: &'static str,
    value_label: &'render str,
    bar_state: AnimatedBarState,
    tone: Tone,
    trail_tone: Option<Tone>,
) {
    let t = ctx.theme;
    let pal = t.palette(tone);
    let elem_id = clay.id(id);
    ctx.register_meta(elem_id, Some(ElementMeta::new(id, "progressbar")));

    let mut card = Declaration::new();
    card.id(elem_id)
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
        .child_gap(t.space_xs)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(t.border_subtle)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_sunken);

    clay.with(&card, |clay| {
        ui_row_center(clay, t.space_xs, |clay| {
            ui_icon(clay, ctx, "battle-mana-sub-ico", icon_idx, icon, t.icon_sm, pal.text);
            ui_grow(clay, |clay| {
                ui_text_nowrap(clay, title, FONT_SANS_BOLD, t.font_xs, pal.text_bright);
            });
            ui_text_nowrap(clay, value_label, FONT_MONO, t.font_sm, t.text_primary);
        });
        ui_animated_bar(
            clay,
            ctx,
            &AnimatedBarConfig {
                state: bar_state,
                tone,
                trail_tone,
                height: MANA_BAR_H,
            },
        );
    });
}

fn render_weapons_section<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    strings: &'render BattleScreenStrings,
    actions_out: &mut Vec<BattleUiAction>,
) {
    let t = ctx.theme;

    ui_col(clay, t.space_md, |clay| {
        // Section Title
        ui_row_center(clay, t.space_sm, |clay| {
            ui_icon(clay, ctx, "battle-wpn-hdr-ico", 0, IconId::Sword, t.icon_md, t.palette(Tone::Amber).text);
            ui_text_nowrap(clay, "Broń i Ataki", FONT_SANS_BOLD, t.font_lg, t.text_primary);
        });

        if strings.weapons.is_empty() {
            ui_card(clay, ctx, &CardConfig::new("battle-weapons-empty"), |clay, _ctx| {
                ui_text(
                    clay,
                    "Brak broni lub tarczy w sekcji Podręczne (W rękach).",
                    FONT_SANS_BOLD,
                    t.font_md,
                    t.text_secondary,
                );
                ui_text(
                    clay,
                    "Przejdź do zakładki Przedmioty i przenieś broń lub tarczę do sekcji Podręczne, aby korzystać ze slotów Wytrwałości i kart akcji.",
                    FONT_SANS,
                    t.font_sm,
                    t.text_muted,
                );
            });
            return;
        }

        for (w_idx, weapon) in strings.weapons.iter().enumerate() {
            render_weapon_block(clay, ctx, w_idx, weapon, &strings.quiver_ammo, actions_out);
        }
    });
}

fn render_weapon_block<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    w_idx: usize,
    weapon: &'render FormattedBattleWeapon,
    quiver_ammo: &'render [FormattedQuiverAmmo],
    actions_out: &mut Vec<BattleUiAction>,
) {
    let t = ctx.theme;
    let card_id = clay.id_index("battle-weapon-card", w_idx as u32);
    let mut card = Declaration::new();
    card.id(card_id)
        .layout()
        .width(grow!())
        .padding(Padding::all(t.space_lg))
        .child_gap(t.space_md)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(t.border_subtle)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_panel);

    clay.with(&card, |clay| {
        // Weapon Header
        ui_row_center(clay, t.space_sm, |clay| {
            ui_icon(
                clay,
                ctx,
                "battle-wpn-ico",
                w_idx as u32,
                weapon.icon,
                t.icon_md,
                t.palette(Tone::Amber).text,
            );
            ui_grow(clay, |clay| {
                ui_row_center(clay, t.space_sm, |clay| {
                    ui_text(clay, &weapon.name_label, FONT_SANS_BOLD, t.font_lg, t.text_primary);
                    ui_chip(clay, ctx, weapon.category_label, Tone::Neutral, ChipStyle::Subtle);
                });
            });
        });

        // Modifiers + Description
        if !weapon.mod_chips.is_empty() {
            ui_row_center(clay, t.space_xs, |clay| {
                for chip in &weapon.mod_chips {
                    ui_chip(clay, ctx, chip, Tone::Sky, ChipStyle::Subtle);
                }
            });
        }
        if !weapon.description.is_empty() {
            ui_text(clay, &weapon.description, FONT_SANS, t.font_xs, t.text_secondary);
        }

        // Toolbar: Cheatsheet toggle + Quiver Ammo toggle
        if !weapon.cheatsheet_rows.is_empty() || (weapon.is_ranged && !quiver_ammo.is_empty()) {
            ui_row_center(clay, t.space_sm, |clay| {
                if !weapon.cheatsheet_rows.is_empty()
                    && ui_button_indexed(
                        clay,
                        ctx,
                        w_idx as u32,
                        &ButtonConfig::new("battle-cs-toggle", &weapon.cheatsheet_toggle_label)
                            .with_style(ButtonStyle::Outline(Tone::Amber))
                            .with_size(ButtonSize::Sm)
                            .with_meta(if w_idx == 0 {
                                Some(ElementMeta::new("battle-cheatsheet-toggle-0", "button"))
                            } else {
                                None
                            }),
                    )
                {
                    actions_out.push(BattleUiAction::ToggleCheatsheet(weapon.item_id));
                }

                if weapon.is_ranged
                    && !quiver_ammo.is_empty()
                    && ui_button_indexed(
                        clay,
                        ctx,
                        w_idx as u32,
                        &ButtonConfig::new("battle-quiver-toggle", &weapon.quiver_toggle_label)
                            .with_style(ButtonStyle::Subtle(Tone::Rose))
                            .with_size(ButtonSize::Sm)
                            .with_meta(match w_idx {
                                0 => Some(ElementMeta::new("battle-quiver-toggle-0", "button")),
                                1 => Some(ElementMeta::new("battle-quiver-toggle-1", "button")),
                                _ => None,
                            }),
                    )
                {
                    actions_out.push(BattleUiAction::ToggleQuiverAmmo(weapon.item_id));
                }
            });
        }

        // Collapsible Cheatsheet Table
        if weapon.cheatsheet_reveal.is_visible() && !weapon.cheatsheet_rows.is_empty() {
            let clip_id = clay.id_index("battle-cs-clip", (w_idx + 1) as u32);
            let inner_id = clay.id_index("battle-cs-inner", (w_idx + 1) as u32);
            ui_collapsible(clay, ctx, clip_id, inner_id, weapon.cheatsheet_reveal, |clay, ctx| {
                render_weapon_cheatsheet(clay, ctx, w_idx, &weapon.cheatsheet_rows);
            });
        }

        // Collapsible Quiver Ammo Section (for ranged weapons)
        if weapon.is_ranged && weapon.quiver_reveal.is_visible() && !quiver_ammo.is_empty() {
            let clip_id = clay.id_index("battle-qv-clip", (w_idx + 1) as u32);
            let inner_id = clay.id_index("battle-qv-inner", (w_idx + 1) as u32);
            ui_collapsible(clay, ctx, clip_id, inner_id, weapon.quiver_reveal, |clay, ctx| {
                render_quiver_ammo_panel(clay, ctx, w_idx, quiver_ammo, actions_out);
            });
        }

        ui_hairline(clay, ctx);

        // Stamina Slots Grid
        let cols = if ctx.input.width >= THREE_COL_SLOT_THRESHOLD {
            3
        } else if ctx.input.width >= TWO_COL_SLOT_THRESHOLD {
            2
        } else {
            1
        };

        let col_frac = 1.0 / cols as f32;
        for chunk in weapon.slots.chunks(cols) {
            ui_row(clay, t.space_md, |clay| {
                for slot in chunk {
                    render_weapon_slot_card(clay, ctx, w_idx, col_frac, slot, actions_out);
                }
                // Fill trailing columns so every card keeps identical 1/cols width
                for _ in chunk.len()..cols {
                    let mut spacer = Declaration::new();
                    spacer.layout().width(Sizing::Percent(col_frac)).end();
                    clay.with(&spacer, |_| {});
                }
            });
        }
    });
}

fn render_weapon_cheatsheet<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    w_idx: usize,
    rows: &'render [FormattedCheatsheetRow],
) {
    let columns = [
        DataColumn {
            align: ColumnAlign::Center,
            ..DataColumn::new("Karta", fixed!(68.0))
        },
        DataColumn::new("Nazwa akcji", fixed!(150.0)),
        DataColumn {
            align: ColumnAlign::Center,
            ..DataColumn::new("PA", fixed!(54.0))
        },
        DataColumn::new("Trafienie", fixed!(110.0)),
        DataColumn::new("Obrażenia", fixed!(120.0)),
        DataColumn::new("Zasięg", fixed!(82.0)),
        DataColumn::new("Opis / Efekt", grow!()),
    ];

    let cell_rows: Vec<[DataCell<'render>; 7]> = rows
        .iter()
        .map(|r| {
            [
                DataCell::badge(
                    r.card_badge.as_str(),
                    if r.is_ultimate { Tone::Amber } else { Tone::Neutral },
                ),
                if r.is_ultimate {
                    DataCell::bold(r.name.as_str(), Some(Tone::Amber))
                } else {
                    DataCell::bold(r.name.as_str(), None)
                },
                DataCell::badge(r.ap_cost.as_str(), Tone::Amber),
                DataCell::mono(r.hit.as_str(), Some(Tone::Sky)),
                DataCell::mono(r.dmg.as_str(), Some(Tone::Rose)),
                DataCell::mono(r.range.as_str(), None),
                DataCell::text(r.desc.as_str()),
            ]
        })
        .collect();

    let data_rows: Vec<DataRow<'_, '_>> = cell_rows
        .iter()
        .map(|cells| DataRow::new(cells.as_slice()))
        .collect();

    let table_id = if w_idx == 0 {
        "battle-cheatsheet-0"
    } else if w_idx == 1 {
        "battle-cheatsheet-1"
    } else if w_idx == 2 {
        "battle-cheatsheet-2"
    } else {
        "battle-cheatsheet-n"
    };

    ui_data_table(
        clay,
        ctx,
        &DataTableConfig {
            style: TableStyle::Grid,
            density: TableDensity::Compact,
            empty_message: "Brak kart akcji",
            meta: if w_idx == 0 {
                Some(ElementMeta::new("battle-cheatsheet-table-0", "table"))
            } else {
                None
            },
            ..DataTableConfig::new(table_id, &columns, &data_rows)
        },
        None,
    );
}

fn render_quiver_ammo_panel<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    w_idx: usize,
    ammo_list: &'render [FormattedQuiverAmmo],
    actions_out: &mut Vec<BattleUiAction>,
) {
    let t = ctx.theme;
    let rose = t.palette(Tone::Rose);

    let cols = if ctx.input.width >= THREE_COL_SLOT_THRESHOLD {
        3
    } else if ctx.input.width >= TWO_COL_SLOT_THRESHOLD {
        2
    } else {
        1
    };

    let col_frac = 1.0 / cols as f32;
    ui_col(clay, t.space_xs, |clay| {
        for (chunk_idx, chunk) in ammo_list.chunks(cols).enumerate() {
            ui_row(clay, t.space_sm, |clay| {
                for (a_sub, ammo) in chunk.iter().enumerate() {
                    let ammo_idx = chunk_idx * cols + a_sub;
                    let unique_idx = (w_idx * 32 + ammo_idx) as u32;
                    let mut card = Declaration::new();
                    card.id(clay.id_index("battle-ammo-card", unique_idx))
                        .layout()
                        .width(Sizing::Percent(col_frac))
                        .height(grow!())
                        .padding(Padding::all(t.space_sm))
                        .child_gap(t.space_xs)
                        .direction(LayoutDirection::TopToBottom)
                        .end()
                        .corner_radius()
                        .all(t.radius_sm)
                        .end()
                        .border()
                        .color(rose.border)
                        .all_directions(t.border_thin)
                        .end()
                        .background_color(t.bg_sunken);

                    clay.with(&card, |clay| {
                        // Top row: ammo name + [- qty +]
                        ui_row_center(clay, t.space_xs, |clay| {
                            ui_grow(clay, |clay| {
                                ui_text(clay, &ammo.name, FONT_SANS_BOLD, t.font_sm, rose.text_bright);
                            });
                            if ui_inline_action(
                                clay,
                                ctx,
                                &InlineActionConfig {
                                    id_prefix: "battle-ammo-dec",
                                    index: unique_idx,
                                    icon: None,
                                    label: "−",
                                    style: ButtonStyle::Subtle(Tone::Rose),
                                    disabled: false,
                                    bypass_readonly: false,
                                    meta: if ammo_idx == 0 {
                                        Some(ElementMeta::new("battle-ammo-dec-0", "button"))
                                    } else {
                                        None
                                    },
                                },
                            ) {
                                actions_out.push(BattleUiAction::Command(
                                    GameCommand::ModifyItemQuantity {
                                        id: ammo.item_id,
                                        delta: -1,
                                    },
                                ));
                            }
                            ui_text_nowrap(
                                clay,
                                &ammo.qty_label,
                                FONT_MONO,
                                t.font_sm,
                                t.palette(Tone::Amber).text_bright,
                            );
                            if ui_inline_action(
                                clay,
                                ctx,
                                &InlineActionConfig {
                                    id_prefix: "battle-ammo-inc",
                                    index: unique_idx,
                                    icon: None,
                                    label: "+",
                                    style: ButtonStyle::Subtle(Tone::Emerald),
                                    disabled: false,
                                    bypass_readonly: false,
                                    meta: if ammo_idx == 0 {
                                        Some(ElementMeta::new("battle-ammo-inc-0", "button"))
                                    } else {
                                        None
                                    },
                                },
                            ) {
                                actions_out.push(BattleUiAction::Command(
                                    GameCommand::ModifyItemQuantity {
                                        id: ammo.item_id,
                                        delta: 1,
                                    },
                                ));
                            }
                        });

                        if !ammo.space_label.is_empty() {
                            ui_text_nowrap(clay, &ammo.space_label, FONT_MONO, t.font_2xs, t.text_muted);
                        }
                        if !ammo.description.is_empty() {
                            ui_text(clay, &ammo.description, FONT_SANS, t.font_xs, t.text_secondary);
                        }
                        if !ammo.mod_chips.is_empty() {
                            ui_row_center(clay, t.space_2xs, |clay| {
                                for chip in &ammo.mod_chips {
                                    ui_chip(clay, ctx, chip, Tone::Rose, ChipStyle::Subtle);
                                }
                            });
                        }
                        for act in &ammo.actions {
                            let mut act_box = Declaration::new();
                            act_box
                                .layout()
                                .width(grow!())
                                .padding(Padding::all(t.space_xs))
                                .child_gap(t.space_3xs)
                                .direction(LayoutDirection::TopToBottom)
                                .end()
                                .corner_radius()
                                .all(t.radius_xs)
                                .end()
                                .background_color(t.bg_elevated);
                            clay.with(&act_box, |clay| {
                                ui_text(clay, &act.name, FONT_SANS_BOLD, t.font_xs, t.palette(Tone::Amber).text);
                                render_roll_row(clay, t, "Trafienie", &act.hit, Tone::Sky);
                                render_roll_row(clay, t, "Obrażenia", &act.dmg, Tone::Rose);
                                if let Some(range) = &act.range {
                                    render_kv_row(clay, t, "Zasięg", range, t.text_primary);
                                }
                                if !act.desc.is_empty() {
                                    ui_text(clay, &act.desc, FONT_SANS, t.font_2xs, t.text_muted);
                                }
                            });
                        }
                    });
                }
                for _ in chunk.len()..cols {
                    let mut spacer = Declaration::new();
                    spacer.layout().width(Sizing::Percent(col_frac)).end();
                    clay.with(&spacer, |_| {});
                }
            });
        }
    });
}

fn render_weapon_slot_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    w_idx: usize,
    col_frac: f32,
    slot: &'render FormattedWeaponSlot,
    actions_out: &mut Vec<BattleUiAction>,
) {
    let t = ctx.theme;
    let unique_slot = (w_idx * 32 + slot.slot_index) as u32;
    let card_id = clay.id_index("battle-slot-card", unique_slot);
    if unique_slot == 0 {
        ctx.register_meta(card_id, Some(ElementMeta::new("battle-slot-card-0", "region")));
    } else if unique_slot == 1 {
        ctx.register_meta(card_id, Some(ElementMeta::new("battle-slot-card-1", "region")));
    }

    // Clicking anywhere on the card (outside its interactive action/swap buttons or the input box
    // itself, which handles its own click) immediately focuses the slot's card-value input.
    if !slot.used
        && ctx.can_interact(true)
        && ctx.input.pressed
        && clay.pointer_over(card_id)
        && let Some(in_idx) = slot.input_slot_idx
    {
        let field_id = SLOT_INPUT_IDS[in_idx];
        let input_id = clay.id(field_id);
        let prev_id = clay.id_index("battle-slot-prev", unique_slot);
        let next_id = clay.id_index("battle-slot-next", unique_slot);
        let use_id = clay.id_index("battle-slot-use", unique_slot);
        let undo_id = clay.id_index("battle-slot-undo", unique_slot);
        let over_interactive_child = clay.pointer_over(input_id)
            || clay.pointer_over(prev_id)
            || clay.pointer_over(next_id)
            || clay.pointer_over(use_id)
            || clay.pointer_over(undo_id);
        if !over_interactive_child {
            ctx.focus.request_focus(field_id);
        }
    }

    let mut outer = Declaration::new();
    outer
        .id(card_id)
        .layout()
        .width(Sizing::Percent(col_frac))
        .height(grow!())
        .padding(Padding::all(t.space_md))
        .child_gap(t.space_sm)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(if slot.used {
            t.border_subtle
        } else {
            t.border_strong
        })
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_sunken);

    clay.with(&outer, |clay| {
        // Slot Header: "Slot N" + "Karta: [ input ]"
        ui_row_center(clay, t.space_xs, |clay| {
            ui_grow(clay, |clay| {
                ui_text_nowrap(
                    clay,
                    &slot.title,
                    FONT_SANS_BOLD,
                    t.font_sm,
                    t.palette(Tone::Amber).text,
                );
            });
            ui_text_nowrap(clay, "Karta:", FONT_SANS_BOLD, t.font_xs, t.text_muted);
            if let Some(in_idx) = slot.input_slot_idx {
                let field_id = SLOT_INPUT_IDS[in_idx];
                ui_text_input(
                    clay,
                    ctx,
                    &TextInputConfig {
                        kind: OverlayKind::Number,
                        width: fixed!(SLOT_CARD_INPUT_W),
                        font_id: FONT_MONO,
                        disabled: slot.used,
                        meta: Some(ElementMeta::new(field_id, "textbox")),
                        ..TextInputConfig::new(field_id, &slot.draft_value, "np. 8")
                    },
                );
            }
        });

        // Resolved Slot Body
        match &slot.content {
            FormattedSlotContent::Empty => {
                let mut empty = Declaration::new();
                empty
                    .layout()
                    .width(grow!())
                    .height(grow!())
                    .padding(Padding::all(t.space_md))
                    .child_alignment(Alignment::new(
                        LayoutAlignmentX::Center,
                        LayoutAlignmentY::Center,
                    ))
                    .end()
                    .corner_radius()
                    .all(t.radius_sm)
                    .end()
                    .border()
                    .color(t.border_subtle)
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(t.bg_panel);
                clay.with(&empty, |clay| {
                    ui_text(
                        clay,
                        "Wpisz wartość zrzuconej karty, aby aktywować wariant ataku.",
                        FONT_SANS,
                        t.font_xs,
                        t.text_muted,
                    );
                });
            }
            FormattedSlotContent::NoActionsDefined => {
                ui_text(
                    clay,
                    "Brak zdefiniowanych kart akcji dla tej broni.",
                    FONT_SANS,
                    t.font_xs,
                    t.text_muted,
                );
            }
            FormattedSlotContent::TooLow { message } => {
                let rose = t.palette(Tone::Rose);
                let mut warn = Declaration::new();
                warn.layout()
                    .width(grow!())
                    .height(grow!())
                    .padding(Padding::all(t.space_sm))
                    .end()
                    .corner_radius()
                    .all(t.radius_sm)
                    .end()
                    .border()
                    .color(rose.border)
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(rose.bg_subtle);
                clay.with(&warn, |clay| {
                    ui_text(clay, message, FONT_SANS_BOLD, t.font_xs, rose.text_bright);
                });
            }
            FormattedSlotContent::Unlocked {
                primary,
                prev_action_index,
                next_action_index,
                variant_label,
            } => {
                let amber = t.palette(Tone::Amber);
                let border_col = if slot.used {
                    t.border_subtle
                } else if primary.is_ultimate {
                    amber.fill
                } else {
                    amber.border
                };
                let border_w = if !slot.used && primary.is_ultimate {
                    t.border_thick
                } else {
                    t.border_thin
                };

                let mut act_card = Declaration::new();
                act_card
                    .layout()
                    .width(grow!())
                    .height(grow!())
                    .padding(Padding::all(t.space_md))
                    .child_gap(t.space_xs)
                    .direction(LayoutDirection::TopToBottom)
                    .end()
                    .corner_radius()
                    .all(t.radius_sm)
                    .end()
                    .border()
                    .color(border_col)
                    .all_directions(border_w)
                    .end()
                    .background_color(if slot.used { t.bg_sunken } else { t.bg_panel });

                clay.with(&act_card, |clay| {
                    // Action Header: Name + Karta X+ + PA badge
                    ui_row_center(clay, t.space_xs, |clay| {
                        ui_grow(clay, |clay| {
                            ui_text(
                                clay,
                                &primary.name,
                                FONT_SANS_BOLD,
                                t.font_md,
                                if slot.used { t.text_muted } else { amber.text_bright },
                            );
                        });
                        ui_chip(
                            clay,
                            ctx,
                            &primary.card_badge,
                            if primary.is_ultimate { Tone::Amber } else { Tone::Neutral },
                            ChipStyle::Subtle,
                        );
                        ui_chip(clay, ctx, &primary.ap_badge, Tone::Amber, ChipStyle::Subtle);
                    });

                    ui_hairline(clay, ctx);

                    // Telemetry rows
                    render_roll_row(clay, t, "Trafienie", &primary.hit, Tone::Sky);
                    render_roll_row(clay, t, "Obrażenia", &primary.dmg, Tone::Rose);
                    if let Some(range) = &primary.range {
                        render_kv_row(clay, t, "Zasięg", range, t.text_primary);
                    }
                    if let Some(targets) = &primary.targets {
                        render_kv_row(clay, t, "Cel", targets, t.palette(Tone::Purple).text);
                    }
                    if let Some(turn) = &primary.turn {
                        let mut turn_row = Declaration::new();
                        turn_row
                            .layout()
                            .width(grow!())
                            .padding(Padding::new(t.space_xs, t.space_xs, t.space_3xs, t.space_3xs))
                            .child_alignment(Alignment::new(
                                LayoutAlignmentX::Left,
                                LayoutAlignmentY::Center,
                            ))
                            .direction(LayoutDirection::LeftToRight)
                            .end()
                            .corner_radius()
                            .all(t.radius_xs)
                            .end()
                            .background_color(t.bg_elevated);
                        clay.with(&turn_row, |clay| {
                            ui_grow(clay, |clay| {
                                ui_text_nowrap(clay, "Tura:", FONT_SANS_BOLD, t.font_2xs, t.text_muted);
                            });
                            render_turn_statement(clay, ctx, turn);
                        });
                    }

                    // Bullet descriptions
                    for bullet in &primary.bullets {
                        ui_text(
                            clay,
                            bullet,
                            FONT_SANS,
                            t.font_xs,
                            if slot.used { t.text_muted } else { t.text_secondary },
                        );
                    }

                    // Push footer CTA & variant switcher cleanly to the bottom of equal-height cards
                    ui_vspacer(clay);

                    // Footer: Use Attack or Used + Undo
                    if slot.used {
                        ui_row_center(clay, t.space_sm, |clay| {
                            ui_grow(clay, |clay| {
                                ui_chip(clay, ctx, "WYKORZYSTANE", Tone::Neutral, ChipStyle::Subtle);
                            });
                            if ui_button_indexed(
                                clay,
                                ctx,
                                unique_slot,
                                &ButtonConfig::new("battle-slot-undo", "Cofnij")
                                    .with_style(ButtonStyle::Subtle(Tone::Amber))
                                    .with_size(ButtonSize::Sm)
                                    .with_meta(if unique_slot == 0 {
                                        Some(ElementMeta::new("battle-slot-undo-0", "button"))
                                    } else {
                                        None
                                    }),
                            ) {
                                actions_out.push(BattleUiAction::Command(
                                    GameCommand::UndoWeaponSlotAction {
                                        item_id: slot.item_id,
                                        slot_index: slot.slot_index,
                                    },
                                ));
                            }
                        });
                    } else {
                        if ui_button_indexed(
                            clay,
                            ctx,
                            unique_slot,
                            &ButtonConfig::new("battle-slot-use", &primary.use_btn_label)
                                .with_style(ButtonStyle::Solid(Tone::Rose))
                                .with_size(ButtonSize::Sm)
                                .with_fill_width(true)
                                .with_meta(if unique_slot == 0 {
                                    Some(ElementMeta::new("battle-slot-use-0", "button"))
                                } else {
                                    None
                                }),
                        ) {
                            actions_out.push(BattleUiAction::UseWeaponSlot {
                                item_id: slot.item_id,
                                slot_index: slot.slot_index,
                            });
                        }
                        if prev_action_index.is_some() || next_action_index.is_some() {
                            ui_row_center(clay, t.space_xs, |clay| {
                                if ui_button_indexed(
                                    clay,
                                    ctx,
                                    unique_slot,
                                    &ButtonConfig::new("battle-slot-prev", "◀")
                                        .with_style(ButtonStyle::Outline(Tone::Amber))
                                        .with_size(ButtonSize::Sm)
                                        .with_disabled(prev_action_index.is_none())
                                        .with_meta(if unique_slot == 0 {
                                            Some(ElementMeta::new("battle-slot-prev-0", "button"))
                                        } else {
                                            None
                                        }),
                                ) && let Some(action_index) = prev_action_index
                                {
                                    actions_out.push(BattleUiAction::Command(
                                        GameCommand::SelectWeaponSlotAction {
                                            item_id: slot.item_id,
                                            slot_index: slot.slot_index,
                                            action_index: *action_index,
                                        },
                                    ));
                                }
                                let mut center_lbl = Declaration::new();
                                center_lbl
                                    .layout()
                                    .width(grow!())
                                    .child_alignment(Alignment::new(
                                        LayoutAlignmentX::Center,
                                        LayoutAlignmentY::Center,
                                    ))
                                    .end();
                                clay.with(&center_lbl, |clay| {
                                    ui_text_nowrap(
                                        clay,
                                        variant_label,
                                        FONT_SANS_BOLD,
                                        t.font_2xs,
                                        t.text_muted,
                                    );
                                });
                                if ui_button_indexed(
                                    clay,
                                    ctx,
                                    unique_slot,
                                    &ButtonConfig::new("battle-slot-next", "▶")
                                        .with_style(ButtonStyle::Outline(Tone::Amber))
                                        .with_size(ButtonSize::Sm)
                                        .with_disabled(next_action_index.is_none())
                                        .with_meta(if unique_slot == 0 {
                                            Some(ElementMeta::new("battle-slot-next-0", "button"))
                                        } else {
                                            None
                                        }),
                                ) && let Some(action_index) = next_action_index
                                {
                                    actions_out.push(BattleUiAction::Command(
                                        GameCommand::SelectWeaponSlotAction {
                                            item_id: slot.item_id,
                                            slot_index: slot.slot_index,
                                            action_index: *action_index,
                                        },
                                    ));
                                }
                            });
                        }
                        if let Some(err) = &slot.error_msg {
                            ui_text(
                                clay,
                                err,
                                FONT_SANS_BOLD,
                                t.font_2xs,
                                t.palette(Tone::Rose).text,
                            );
                        }
                    }
                });
            }
        }
    });
}

fn render_roll_row<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    label: &'static str,
    roll: &'render FormattedRoll,
    formula_tone: Tone,
) {
    let emerald = t.palette(Tone::Emerald);
    let mut row = Declaration::new();
    row.layout()
        .width(grow!())
        .padding(Padding::new(t.space_xs, t.space_xs, t.space_3xs, t.space_3xs))
        .child_gap(t.space_xs)
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Left,
            LayoutAlignmentY::Center,
        ))
        .direction(LayoutDirection::LeftToRight)
        .end()
        .corner_radius()
        .all(t.radius_xs)
        .end()
        .background_color(t.bg_elevated);
    clay.with(&row, |clay| {
        ui_grow(clay, |clay| {
            ui_text_nowrap(clay, label, FONT_SANS_BOLD, t.font_2xs, t.text_muted);
        });
        ui_text_nowrap(
            clay,
            &roll.formula,
            FONT_MONO,
            t.font_xs,
            if roll.formula == "—" {
                t.text_muted
            } else {
                t.palette(formula_tone).text
            },
        );
        if let Some(badge) = &roll.calc_badge {
            let mut pill = Declaration::new();
            pill.layout()
                .padding(Padding::new(t.space_xs, t.space_xs, 2, 2))
                .child_alignment(Alignment::new(
                    LayoutAlignmentX::Center,
                    LayoutAlignmentY::Center,
                ))
                .end()
                .corner_radius()
                .all(t.radius_xs)
                .end()
                .border()
                .color(emerald.border)
                .all_directions(t.border_thin)
                .end()
                .background_color(emerald.bg_subtle);
            clay.with(&pill, |clay| {
                ui_text_nowrap(clay, badge, FONT_MONO, t.font_xs, emerald.text_bright);
            });
        }
    });
}

fn render_kv_row<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    label: &'static str,
    value: &'render str,
    val_color: clay_layout::Color,
) {
    let mut row = Declaration::new();
    row.layout()
        .width(grow!())
        .padding(Padding::new(t.space_xs, t.space_xs, t.space_3xs, t.space_3xs))
        .child_gap(t.space_xs)
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Left,
            LayoutAlignmentY::Center,
        ))
        .direction(LayoutDirection::LeftToRight)
        .end()
        .corner_radius()
        .all(t.radius_xs)
        .end()
        .background_color(t.bg_elevated);
    clay.with(&row, |clay| {
        ui_grow(clay, |clay| {
            ui_text_nowrap(clay, label, FONT_SANS_BOLD, t.font_2xs, t.text_muted);
        });
        ui_text_nowrap(clay, value, FONT_MONO, t.font_xs, val_color);
    });
}
