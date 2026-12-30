use clay_layout::{
    ClayLayoutScope, Declaration, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
};
use game_core::{
    BonusScope, CoreStat, GameCommand, GameEngine, Modifier, ModifierOp, StatBreakdown, StatKey,
};
use ui_kit::{
    context::{ElementMeta, UiContext},
    controls::{
        ButtonConfig, ButtonSize, ButtonStyle, ChoiceOption, ToggleConfig, ToggleState, ui_button,
        ui_toggle,
    },
    display::{
        AnimatedBarState, AnimatedProgressBarConfig, BarSegment, ChipStyle,
        ui_animated_progress_bar, ui_badge, ui_chip, ui_segmented_bar,
    },
    icons::{IconId, ui_icon},
    inputs::{
        SelectConfig, SelectState, StepperAction, StepperConfig, StepperSize, TextAreaConfig,
        TextInputConfig, ui_select, ui_stepper, ui_text_area, ui_text_input,
    },
    layout::{
        CardConfig, PageContainerConfig, ScrollAreaConfig, ScrollState, SectionHeaderConfig,
        ui_card, ui_col, ui_divider, ui_grow, ui_page_container, ui_row, ui_row_aligned,
        ui_row_center, ui_scroll_area, ui_section_header, ui_text, ui_text_nowrap,
    },
    overlays::{
        ModalConfig, ModalSize, TooltipBoxConfig, TooltipPlacement, TooltipRow, ui_modal,
        ui_tooltip_box,
    },
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, Tone},
};

const DERIVED_TILE_H: f32 = 74.0;
const ATTR_ROW_H: f32 = 48.0;
const VALUE_INPUT_W: f32 = 120.0;
const MODAL_DRAFT_LIST_H: f32 = 140.0;
const MODAL_DESC_ROWS: u16 = 3;

const DEFAULT_MOD_VALUE: &str = "1";
const MOD_OP_MULT_IDX: usize = 1;
const MOD_SCOPE_ATTR_ONLY_IDX: usize = 1;
const ROUND_EPSILON: f64 = 1e-6;
const RAW_DIFF_THRESHOLD: f64 = 0.005;

const FIELD_CHAR_NAME: &str = "char-name";
const FIELD_CHAR_LEVEL: &str = "char-level";
const FIELD_SE_TITLE: &str = "se-input-title";
const FIELD_SE_DESC: &str = "se-input-desc";
const FIELD_SE_CUSTOM_NAME: &str = "se-mod-custom-name";
const FIELD_SE_VALUE: &str = "se-mod-value";

const MAX_STATUS_SLOTS: usize = 16;
const STATUS_CARD_IDS: [&str; MAX_STATUS_SLOTS] = [
    "se-card-0", "se-card-1", "se-card-2", "se-card-3", "se-card-4", "se-card-5", "se-card-6",
    "se-card-7", "se-card-8", "se-card-9", "se-card-10", "se-card-11", "se-card-12", "se-card-13",
    "se-card-14", "se-card-15",
];
const STATUS_TOGGLE_IDS: [&str; MAX_STATUS_SLOTS] = [
    "se-toggle-0", "se-toggle-1", "se-toggle-2", "se-toggle-3", "se-toggle-4", "se-toggle-5",
    "se-toggle-6", "se-toggle-7", "se-toggle-8", "se-toggle-9", "se-toggle-10", "se-toggle-11",
    "se-toggle-12", "se-toggle-13", "se-toggle-14", "se-toggle-15",
];
const STATUS_EDIT_IDS: [&str; MAX_STATUS_SLOTS] = [
    "se-edit-0", "se-edit-1", "se-edit-2", "se-edit-3", "se-edit-4", "se-edit-5", "se-edit-6",
    "se-edit-7", "se-edit-8", "se-edit-9", "se-edit-10", "se-edit-11", "se-edit-12", "se-edit-13",
    "se-edit-14", "se-edit-15",
];
const STATUS_DEL_IDS: [&str; MAX_STATUS_SLOTS] = [
    "se-del-0", "se-del-1", "se-del-2", "se-del-3", "se-del-4", "se-del-5", "se-del-6", "se-del-7",
    "se-del-8", "se-del-9", "se-del-10", "se-del-11", "se-del-12", "se-del-13", "se-del-14",
    "se-del-15",
];
const DRAFT_MOD_RM_IDS: [&str; MAX_STATUS_SLOTS] = [
    "se-draft-rm-0", "se-draft-rm-1", "se-draft-rm-2", "se-draft-rm-3", "se-draft-rm-4",
    "se-draft-rm-5", "se-draft-rm-6", "se-draft-rm-7", "se-draft-rm-8", "se-draft-rm-9",
    "se-draft-rm-10", "se-draft-rm-11", "se-draft-rm-12", "se-draft-rm-13", "se-draft-rm-14",
    "se-draft-rm-15",
];

const CORE_STAT_OPTION_COUNT: usize = 4;
const CUSTOM_STAT_OPTION_IDX: usize = STAT_SELECT_OPTS.len() - 1;

const STAT_SELECT_OPTS: [ChoiceOption<'static>; 17] = [
    ChoiceOption {
        label: "Siła (SIŁ)",
        meta: Some(ElementMeta::new("se-stat-str", "option")),
    },
    ChoiceOption {
        label: "Zwinność (ZWI)",
        meta: Some(ElementMeta::new("se-stat-dex", "option")),
    },
    ChoiceOption {
        label: "Wiedza (WIEDZ)",
        meta: Some(ElementMeta::new("se-stat-wis", "option")),
    },
    ChoiceOption {
        label: "Charyzma (CHA)",
        meta: Some(ElementMeta::new("se-stat-cha", "option")),
    },
    ChoiceOption {
        label: "Max HP",
        meta: Some(ElementMeta::new("se-stat-hp", "option")),
    },
    ChoiceOption {
        label: "Obrona",
        meta: Some(ElementMeta::new("se-stat-def", "option")),
    },
    ChoiceOption {
        label: "Punkty Akcji",
        meta: Some(ElementMeta::new("se-stat-ap", "option")),
    },
    ChoiceOption {
        label: "Wytrwałość",
        meta: Some(ElementMeta::new("se-stat-stam", "option")),
    },
    ChoiceOption {
        label: "Ruch (ft)",
        meta: Some(ElementMeta::new("se-stat-move", "option")),
    },
    ChoiceOption {
        label: "Max Mana",
        meta: Some(ElementMeta::new("se-stat-mana", "option")),
    },
    ChoiceOption {
        label: "Mana na turę",
        meta: Some(ElementMeta::new("se-stat-mana-turn", "option")),
    },
    ChoiceOption {
        label: "Maks. sloty zbroi",
        meta: Some(ElementMeta::new("se-stat-armor-slots", "option")),
    },
    ChoiceOption {
        label: "Miejsce: Podręczne",
        meta: Some(ElementMeta::new("se-stat-quick", "option")),
    },
    ChoiceOption {
        label: "Miejsce: Plecak",
        meta: Some(ElementMeta::new("se-stat-backpack", "option")),
    },
    ChoiceOption {
        label: "Miejsce: Plecy",
        meta: Some(ElementMeta::new("se-stat-back", "option")),
    },
    ChoiceOption {
        label: "Miejsce: Kołczan",
        meta: Some(ElementMeta::new("se-stat-quiver", "option")),
    },
    ChoiceOption {
        label: "Własny atrybut…",
        meta: Some(ElementMeta::new("se-stat-custom", "option")),
    },
];

const MOD_OP_OPTS: [ChoiceOption<'static>; 2] = [
    ChoiceOption {
        label: "+ Dodaj",
        meta: Some(ElementMeta::new("se-op-add", "option")),
    },
    ChoiceOption {
        label: "× Mnożnik",
        meta: Some(ElementMeta::new("se-op-mult", "option")),
    },
];

const MOD_SCOPE_OPTS: [ChoiceOption<'static>; 2] = [
    ChoiceOption {
        label: "+ Pochodne",
        meta: Some(ElementMeta::new("se-scope-full", "option")),
    },
    ChoiceOption {
        label: "Tylko atrybut",
        meta: Some(ElementMeta::new("se-scope-direct", "option")),
    },
];

/// `Copy` widget states used inside the Status Effect modal so Phase 2 can borrow `CharacterScreenState` immutably.
#[derive(Debug, Clone, Copy)]
pub struct StatusModalControls {
    pub active_toggle: ToggleState,
    pub stat_select: SelectState,
    pub op_select: SelectState,
    pub scope_select: SelectState,
    pub draft_scroll: ScrollState,
}

impl Default for StatusModalControls {
    fn default() -> Self {
        Self {
            active_toggle: ToggleState::new(true),
            stat_select: SelectState::default(),
            op_select: SelectState::default(),
            scope_select: SelectState::default(),
            draft_scroll: ScrollState::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModalDropdown {
    Stat,
    Op,
    Scope,
}

impl StatusModalControls {
    pub fn any_dropdown_open(&self) -> bool {
        self.stat_select.open || self.op_select.open || self.scope_select.open
    }

    pub fn close_dropdowns(&mut self) {
        self.stat_select.open = false;
        self.op_select.open = false;
        self.scope_select.open = false;
    }

    fn select_mut(&mut self, which: ModalDropdown) -> &mut SelectState {
        match which {
            ModalDropdown::Stat => &mut self.stat_select,
            ModalDropdown::Op => &mut self.op_select,
            ModalDropdown::Scope => &mut self.scope_select,
        }
    }

    fn close_other_dropdowns(&mut self, keep: ModalDropdown) {
        if keep != ModalDropdown::Stat {
            self.stat_select.open = false;
        }
        if keep != ModalDropdown::Op {
            self.op_select.open = false;
        }
        if keep != ModalDropdown::Scope {
            self.scope_select.open = false;
        }
    }
}

/// Draft state for the Status Effect create/edit modal.
pub struct StatusModalState {
    pub open: bool,
    pub editing_id: Option<u64>,
    pub title: String,
    pub description: String,
    pub controls: StatusModalControls,
    pub modifiers: Vec<Modifier>,
    pub stat_idx: usize,
    pub custom_stat_name: String,
    pub op_idx: usize,
    pub scope_idx: usize,
    pub value_input: String,
}

impl Default for StatusModalState {
    fn default() -> Self {
        Self {
            open: false,
            editing_id: None,
            title: String::new(),
            description: String::new(),
            controls: StatusModalControls::default(),
            modifiers: Vec::new(),
            stat_idx: 0,
            custom_stat_name: String::new(),
            op_idx: 0,
            scope_idx: 0,
            value_input: DEFAULT_MOD_VALUE.to_string(),
        }
    }
}

impl StatusModalState {
    pub fn open_new(&mut self) {
        *self = Self {
            open: true,
            ..Self::default()
        };
    }

    pub fn open_edit(&mut self, effect: &game_core::StatusEffect) {
        *self = Self {
            open: true,
            editing_id: Some(effect.id),
            title: effect.title.clone(),
            description: effect.description.clone(),
            controls: StatusModalControls {
                active_toggle: ToggleState::new(effect.active),
                ..StatusModalControls::default()
            },
            modifiers: effect.modifiers.clone(),
            ..Self::default()
        };
    }

    pub fn close(&mut self) {
        self.open = false;
        self.controls.close_dropdowns();
    }

    pub fn selected_stat_key(&self) -> Option<StatKey> {
        match self.stat_idx {
            0 => Some(StatKey::Str),
            1 => Some(StatKey::Dex),
            2 => Some(StatKey::Wis),
            3 => Some(StatKey::Cha),
            4 => Some(StatKey::MaxHp),
            5 => Some(StatKey::Defense),
            6 => Some(StatKey::MaxAp),
            7 => Some(StatKey::MaxStamina),
            8 => Some(StatKey::Movement),
            9 => Some(StatKey::MaxMana),
            10 => Some(StatKey::ManaPerTurn),
            11 => Some(StatKey::MaxArmorSlots),
            12 => Some(StatKey::QuickSpace),
            13 => Some(StatKey::BackpackSpace),
            14 => Some(StatKey::BackSpace),
            15 => Some(StatKey::QuiverSpace),
            _ => {
                let trimmed = self.custom_stat_name.trim();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(StatKey::custom(trimmed))
                }
            }
        }
    }

    pub fn try_add_draft_modifier(&mut self) -> Result<(), String> {
        let Some(stat) = self.selected_stat_key() else {
            return Err("Podaj nazwę własnego atrybutu.".to_string());
        };
        let normalized = self.value_input.trim().replace(',', ".");
        let value = normalized
            .parse::<f64>()
            .map_err(|_| "Wpisz poprawną liczbę (np. 2, -1, 1.5).".to_string())?;
        let op = if self.op_idx == MOD_OP_MULT_IDX {
            ModifierOp::Mult
        } else {
            ModifierOp::Add
        };
        let scope = if stat.as_core_stat().is_some() && self.scope_idx == MOD_SCOPE_ATTR_ONLY_IDX {
            BonusScope::AttributeOnly
        } else {
            BonusScope::WithDerivatives
        };
        self.modifiers.push(Modifier {
            source: self.title.trim().to_string(),
            stat,
            value,
            op,
            scope,
        });
        self.value_input = DEFAULT_MOD_VALUE.to_string();
        if self.stat_idx == CUSTOM_STAT_OPTION_IDX {
            self.custom_stat_name.clear();
        }
        Ok(())
    }

    pub fn build_save_command(&self) -> GameCommand {
        let title = self.title.clone();
        let description = self.description.clone();
        let active = self.controls.active_toggle.on;
        let modifiers = self.modifiers.clone();
        match self.editing_id {
            Some(id) => GameCommand::UpdateStatusEffect {
                id,
                title,
                description,
                active,
                modifiers,
            },
            None => GameCommand::AddStatusEffect {
                title,
                description,
                active,
                modifiers,
            },
        }
    }
}

/// UI-only state for the `Postać` screen (game truth lives in [`GameEngine`]).
pub struct CharacterScreenState {
    pub name_draft: String,
    pub status_modal: StatusModalState,
    pub mana_bar: AnimatedBarState,
    pub actions: Vec<CharacterUiAction>,
}

fn current_mana_ratio(engine: &GameEngine) -> f32 {
    let combat = engine.combat_snapshot();
    if combat.max_mana > 0 {
        (combat.current_mana as f32 / combat.max_mana as f32).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

impl CharacterScreenState {
    pub fn from_engine(engine: &GameEngine) -> Self {
        Self {
            name_draft: engine.character.name.clone(),
            status_modal: StatusModalState::default(),
            mana_bar: AnimatedBarState::new(current_mana_ratio(engine)),
            actions: Vec::new(),
        }
    }

    pub fn tick_bars(&mut self, engine: &GameEngine, dt: f32) {
        self.mana_bar.tick(current_mana_ratio(engine), dt);
    }

    pub fn snap_bars(&mut self, engine: &GameEngine) {
        self.mana_bar.snap(current_mana_ratio(engine));
    }

    /// Handles native text-overlay edits belonging to the character screen or status modal.
    /// Returns `true` if `field_id` matched a character-screen field.
    pub fn handle_text_input(
        &mut self,
        engine: &mut GameEngine,
        field_id: &str,
        text: &str,
    ) -> bool {
        match field_id {
            FIELD_CHAR_NAME => {
                self.name_draft = text.to_string();
                if !text.trim().is_empty() {
                    let _ = engine.apply(GameCommand::Rename {
                        name: text.to_string(),
                    });
                }
            }
            FIELD_CHAR_LEVEL => {
                if let Ok(lvl) = text.trim().parse::<u32>()
                    && lvl >= 1
                {
                    let _ = engine.apply(GameCommand::SetLevel { level: lvl });
                }
            }
            FIELD_SE_TITLE => self.status_modal.title = text.to_string(),
            FIELD_SE_DESC => self.status_modal.description = text.to_string(),
            FIELD_SE_CUSTOM_NAME => self.status_modal.custom_stat_name = text.to_string(),
            FIELD_SE_VALUE => self.status_modal.value_input = text.to_string(),
            _ => return false,
        }
        true
    }
}

/// Actions emitted during immediate-mode layout and applied in Phase 3.
#[derive(Debug, Clone)]
pub enum CharacterUiAction {
    Command(GameCommand),
    OpenNewStatusModal,
    OpenEditStatusModal(u64),
    CloseStatusModal,
    SetModalStat(usize),
    SetModalOp(usize),
    SetModalScope(usize),
    AddDraftModifier,
    RemoveDraftModifier(usize),
    SaveStatusModal,
}

#[derive(Default)]
struct FormattedTooltip {
    title: String,
    total: String,
    rows: Vec<(String, String, Tone)>,
}

#[derive(Default)]
struct FormattedCoreAttr {
    total: String,
    deriv_badge: Option<String>,
    tooltip: FormattedTooltip,
}

struct FormattedStatusItem {
    id: u64,
    title: String,
    description: String,
    active: bool,
    chips: Vec<(String, Tone)>,
}

/// Pre-formatted strings rebuilt in Phase 1 so Phase 2 borrows immutably (`ADR-005`).
struct FormattedArmorFragment {
    name: String,
    tier_label: &'static str,
    tier_tone: Tone,
    hp_label: String,
    hp_ratio: f32,
    destroyed: bool,
    meta_label: String,
}

#[derive(Default)]
pub struct CharacterScreenStrings {
    level: String,
    unspent_badge: String,
    unspent_tone: Option<Tone>,
    derived: [FormattedTooltip; 5],
    core: [FormattedCoreAttr; 4],
    armor_slots_ratio: String,
    armor_used_num: String,
    armor_max_num: String,
    armor_free_num: String,
    armor_warning: Option<String>,
    armor_intact_ratio: f32,
    armor_broken_ratio: f32,
    armor_fragments: Vec<FormattedArmorFragment>,
    max_mana: FormattedTooltip,
    mana_per_turn: FormattedTooltip,
    mana_ratio: String,
    can_heal_with_mana: bool,
    statuses: Vec<FormattedStatusItem>,
    draft_mod_labels: Vec<(String, Tone)>,
}

struct CoreMeta {
    stat: CoreStat,
    label: &'static str,
    tooltip_title: &'static str,
    tone: Tone,
    row_id: &'static str,
    deriv_badge_id: &'static str,
    tip_id: &'static str,
    tip_test_id: &'static str,
    base_id: &'static str,
    base_dec: &'static str,
    base_val: &'static str,
    base_inc: &'static str,
}

const CORE_META: [CoreMeta; 4] = [
    CoreMeta {
        stat: CoreStat::Str,
        label: "Siła (SIŁ)",
        tooltip_title: "Szczegóły Siły",
        tone: Tone::Orange,
        row_id: "char-attr-str",
        deriv_badge_id: "char-str-deriv-b",
        tip_id: "char-tip-str",
        tip_test_id: "char-tip-str-pop",
        base_id: "char-str-base",
        base_dec: "char-str-dec",
        base_val: "char-str-val",
        base_inc: "char-str-inc",
    },
    CoreMeta {
        stat: CoreStat::Dex,
        label: "Zwinność (ZWI)",
        tooltip_title: "Szczegóły Zwinności",
        tone: Tone::Emerald,
        row_id: "char-attr-dex",
        deriv_badge_id: "char-dex-deriv-b",
        tip_id: "char-tip-dex",
        tip_test_id: "char-tip-dex-pop",
        base_id: "char-dex-base",
        base_dec: "char-dex-dec",
        base_val: "char-dex-val",
        base_inc: "char-dex-inc",
    },
    CoreMeta {
        stat: CoreStat::Wis,
        label: "Wiedza (WIEDZ)",
        tooltip_title: "Szczegóły Wiedzy",
        tone: Tone::Purple,
        row_id: "char-attr-wis",
        deriv_badge_id: "char-wis-deriv-b",
        tip_id: "char-tip-wis",
        tip_test_id: "char-tip-wis-pop",
        base_id: "char-wis-base",
        base_dec: "char-wis-dec",
        base_val: "char-wis-val",
        base_inc: "char-wis-inc",
    },
    CoreMeta {
        stat: CoreStat::Cha,
        label: "Charyzma (CHA)",
        tooltip_title: "Szczegóły Charyzmy",
        tone: Tone::Pink,
        row_id: "char-attr-cha",
        deriv_badge_id: "char-cha-deriv-b",
        tip_id: "char-tip-cha",
        tip_test_id: "char-tip-cha-pop",
        base_id: "char-cha-base",
        base_dec: "char-cha-dec",
        base_val: "char-cha-val",
        base_inc: "char-cha-inc",
    },
];

struct DerivedMeta {
    label: &'static str,
    tooltip_title: &'static str,
    tone: Tone,
    cell_id: &'static str,
    tip_id: &'static str,
    tip_test_id: &'static str,
}

const DERIVED_META: [DerivedMeta; 5] = [
    DerivedMeta {
        label: "ZDROWIE",
        tooltip_title: "Szczegóły HP",
        tone: Tone::Emerald,
        cell_id: "char-stat-hp",
        tip_id: "char-tip-hp",
        tip_test_id: "char-tip-hp-pop",
    },
    DerivedMeta {
        label: "OBRONA",
        tooltip_title: "Szczegóły Obrony",
        tone: Tone::Sky,
        cell_id: "char-stat-def",
        tip_id: "char-tip-def",
        tip_test_id: "char-tip-def-pop",
    },
    DerivedMeta {
        label: "PUNKTY AKCJI",
        tooltip_title: "Szczegóły PA",
        tone: Tone::Amber,
        cell_id: "char-stat-ap",
        tip_id: "char-tip-ap",
        tip_test_id: "char-tip-ap-pop",
    },
    DerivedMeta {
        label: "WYTRWAŁOŚĆ",
        tooltip_title: "Szczegóły Wytrwałości",
        tone: Tone::Rose,
        cell_id: "char-stat-stam",
        tip_id: "char-tip-stam",
        tip_test_id: "char-tip-stam-pop",
    },
    DerivedMeta {
        label: "RUCH (FT)",
        tooltip_title: "Szczegóły Ruchu",
        tone: Tone::Teal,
        cell_id: "char-stat-move",
        tip_id: "char-tip-move",
        tip_test_id: "char-tip-move-pop",
    },
];

fn stat_short_label(stat: &StatKey) -> String {
    match stat {
        StatKey::Str => "SIŁ".to_string(),
        StatKey::Dex => "ZWI".to_string(),
        StatKey::Wis => "WIE".to_string(),
        StatKey::Cha => "CHA".to_string(),
        StatKey::MaxHp => "Max HP".to_string(),
        StatKey::Defense => "Obrona".to_string(),
        StatKey::MaxAp => "PA".to_string(),
        StatKey::MaxStamina => "Wytrwałość".to_string(),
        StatKey::Movement => "Ruch".to_string(),
        StatKey::MaxMana => "Max Mana".to_string(),
        StatKey::ManaPerTurn => "Mana/t".to_string(),
        StatKey::MaxArmorSlots => "Sloty zbroi".to_string(),
        StatKey::QuickSpace => "Podręczne".to_string(),
        StatKey::BackpackSpace => "Plecak".to_string(),
        StatKey::BackSpace => "Plecy".to_string(),
        StatKey::QuiverSpace => "Kołczan".to_string(),
        StatKey::Custom(name) => name.clone(),
    }
}

fn format_signed_f64(val: f64) -> String {
    let rounded_two = (val * 100.0).round() / 100.0;
    if (rounded_two - rounded_two.round()).abs() < ROUND_EPSILON {
        let i = rounded_two.round() as i64;
        if i >= 0 {
            format!("+{i}")
        } else {
            format!("{i}")
        }
    } else if rounded_two >= 0.0 {
        format!("+{rounded_two:.2}")
    } else {
        format!("{rounded_two:.2}")
    }
}

fn format_modifier_chip(m: &Modifier) -> (String, Tone) {
    let stat_lbl = stat_short_label(&m.stat);
    let val_str = match m.op {
        ModifierOp::Add => format_signed_f64(m.value),
        ModifierOp::Mult => format!("×{:.2}", m.value),
    };
    let scope_suffix = if m.scope == BonusScope::AttributeOnly {
        " (tylko atr.)"
    } else {
        ""
    };
    let tone = if m.scope == BonusScope::AttributeOnly {
        Tone::Amber
    } else if matches!(m.stat, StatKey::Custom(_)) {
        Tone::Purple
    } else if m.op == ModifierOp::Add && m.value < 0.0 {
        Tone::Rose
    } else {
        Tone::Emerald
    };
    (format!("{val_str} {stat_lbl}{scope_suffix}"), tone)
}

fn build_tooltip(title: &str, bd: &StatBreakdown, deriv_total: Option<i32>) -> FormattedTooltip {
    let mut rows = Vec::with_capacity(bd.contributions.len() + 2);
    for c in &bd.contributions {
        let label = match c.scope {
            BonusScope::WithDerivatives => c.source.clone(),
            BonusScope::AttributeOnly => format!("{} (tylko atr.)", c.source),
        };
        let value = match (c.op, c.factor) {
            (ModifierOp::Mult, Some(f)) => format!("×{f:.2} ({})", format_signed_f64(c.value)),
            _ => format_signed_f64(c.value),
        };
        let tone = if c.scope == BonusScope::AttributeOnly {
            Tone::Amber
        } else if c.value < 0.0 {
            Tone::Rose
        } else {
            Tone::Emerald
        };
        rows.push((label, value, tone));
    }
    if (bd.raw_total - f64::from(bd.total)).abs() > RAW_DIFF_THRESHOLD {
        rows.push((
            "Przed zaokr.".to_string(),
            format!("{:.2}", bd.raw_total),
            Tone::Neutral,
        ));
    }
    if let Some(d) = deriv_total
        && d != bd.total
    {
        rows.push(("Do pochodnych".to_string(), d.to_string(), Tone::Amber));
    }
    if rows.is_empty() {
        rows.push(("Baza".to_string(), "0".to_string(), Tone::Neutral));
    }
    FormattedTooltip {
        title: title.to_string(),
        total: bd.total.to_string(),
        rows,
    }
}

fn tooltip_rows<'render>(tip: &'render FormattedTooltip) -> Vec<TooltipRow<'render>> {
    tip.rows
        .iter()
        .map(|(l, v, tone)| TooltipRow {
            label: l.as_str(),
            value: v.as_str(),
            tone: *tone,
        })
        .collect()
}

impl CharacterScreenStrings {
    pub fn rebuild(&mut self, engine: &GameEngine, ui: &CharacterScreenState) {
        let snap = engine.snapshot();
        self.level = snap.level.to_string();

        let unspent = snap.unspent_stat_points;
        self.unspent_badge = format!("Punkty: {unspent}");
        self.unspent_tone = Some(if unspent > 0 {
            Tone::Amber
        } else if unspent < 0 {
            Tone::Rose
        } else {
            Tone::Neutral
        });

        let derived_bds = [
            &snap.max_hp,
            &snap.defense,
            &snap.max_ap,
            &snap.max_stamina,
            &snap.movement,
        ];
        for (i, meta) in DERIVED_META.iter().enumerate() {
            self.derived[i] = build_tooltip(meta.tooltip_title, derived_bds[i], None);
        }

        let core_bds = [&snap.str, &snap.dex, &snap.wis, &snap.cha];
        for (i, meta) in CORE_META.iter().enumerate() {
            let bd = core_bds[i];
            let deriv = engine.stat_total_for_derivatives(&meta.stat.to_stat_key());
            self.core[i] = FormattedCoreAttr {
                total: bd.total.to_string(),
                deriv_badge: if deriv != bd.total {
                    Some(format!("poch: {deriv}"))
                } else {
                    None
                },
                tooltip: build_tooltip(meta.tooltip_title, bd, Some(deriv)),
            };
        }

        let armor = engine.armor_snapshot();
        let max_slots = armor.max_slots.max(0);
        let used_slots = armor.worn_slots as i32;
        let free_slots = (max_slots - used_slots).max(0);
        self.armor_slots_ratio = format!("{used_slots} / {max_slots}");
        self.armor_used_num = used_slots.to_string();
        self.armor_max_num = max_slots.to_string();
        self.armor_free_num = free_slots.to_string();

        // Distribute pooled armor damage sequentially across fragments for clear per-card HP display.
        let mut remaining_dmg = armor.armor_damage_taken.max(0);
        let mut destroyed_count = 0usize;
        self.armor_fragments = armor
            .worn_fragments
            .iter()
            .map(|f| {
                let frag_max = f.max_hp.max(0);
                let taken = remaining_dmg.min(frag_max);
                remaining_dmg -= taken;
                let curr_hp = (frag_max - taken).max(0);
                let destroyed = frag_max > 0 && curr_hp == 0;
                if destroyed {
                    destroyed_count += 1;
                }
                let hp_ratio = if frag_max > 0 {
                    (curr_hp as f32 / frag_max as f32).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let tier_tone = match f.tier {
                    game_core::ArmorTier::Leather => Tone::Amber,
                    game_core::ArmorTier::HalfPlate => Tone::Emerald,
                    game_core::ArmorTier::Plate => Tone::Primary,
                    game_core::ArmorTier::Steel => Tone::Purple,
                };
                FormattedArmorFragment {
                    name: f.name.clone(),
                    tier_label: f.tier.display_name(),
                    tier_tone,
                    hp_label: format!("{curr_hp}/{frag_max} HP"),
                    hp_ratio,
                    destroyed,
                    meta_label: format!("Redukcja: {} · Slot: 1", f.reduction),
                }
            })
            .collect();

        self.armor_warning = if destroyed_count > 0 {
            Some(format!(
                "⚠ {destroyed_count} zniszczonych! (Naprawa całości: {} Ag)",
                armor.full_repair_cost_silver
            ))
        } else if armor.armor_damage_taken > 0 {
            Some(format!(
                "⚠ Uszkodzony pancerz (-{} HP · Naprawa: {} Ag)",
                armor.armor_damage_taken, armor.full_repair_cost_silver
            ))
        } else {
            None
        };

        if max_slots > 0 {
            let intact_slots = (used_slots as usize).saturating_sub(destroyed_count) as f32;
            let broken_slots = destroyed_count as f32;
            self.armor_intact_ratio = (intact_slots / max_slots as f32).clamp(0.0, 1.0);
            self.armor_broken_ratio = (broken_slots / max_slots as f32).clamp(0.0, 1.0);
        } else {
            self.armor_intact_ratio = 0.0;
            self.armor_broken_ratio = 0.0;
        }

        self.max_mana = build_tooltip("Szczegóły Max Many", &snap.max_mana, None);
        self.mana_per_turn = build_tooltip("Szczegóły Mana na turę", &snap.mana_per_turn, None);
        let combat = engine.combat_snapshot();
        self.derived[0].total = format!("{} / {}", combat.base_current_hp, combat.base_max_hp);
        self.mana_ratio = format!("{} / {}", combat.current_mana, combat.max_mana);
        self.can_heal_with_mana =
            combat.current_mana > 0 && combat.base_current_hp < combat.base_max_hp;

        self.statuses = engine
            .status_effects
            .iter()
            .map(|se| FormattedStatusItem {
                id: se.id,
                title: se.title.clone(),
                description: se.description.clone(),
                active: se.active,
                chips: se.modifiers.iter().map(format_modifier_chip).collect(),
            })
            .collect();

        self.draft_mod_labels = ui
            .status_modal
            .modifiers
            .iter()
            .map(format_modifier_chip)
            .collect();
    }
}

pub fn render_character_screen<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    engine: &'render GameEngine,
    ui: &'render CharacterScreenState,
    strings: &'render CharacterScreenStrings,
    actions_out: &mut Vec<CharacterUiAction>,
) {
    let t = ctx.theme;
    let unspent = engine.character.unspent_stat_points(&engine.rules);

    // Center the 3-column dashboard on wide viewports (matching client's centered layout)
    let page_cfg = PageContainerConfig {
        id: Some("char-3col-grid"),
        ..PageContainerConfig::row(t.space_lg)
    };
    ui_page_container(clay, ctx, &page_cfg, |clay, ctx| {
        let t = ctx.theme;
        // COL 1: Character Card
        ui_col(clay, 0, |clay| {
            render_col1_character_card(clay, ctx, engine, ui, strings, unspent, actions_out);
        });

        // COL 2: Armor + Magia
        ui_col(clay, t.space_lg, |clay| {
            render_col2_armor_card(clay, ctx, strings);
            render_col2_magia_card(clay, ctx, ui, strings, actions_out);
        });

        // COL 3: Statusy
        ui_col(clay, 0, |clay| {
            render_col3_status_card(clay, ctx, strings, actions_out);
        });
    });
}

fn render_col1_character_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    engine: &'render GameEngine,
    ui: &'render CharacterScreenState,
    strings: &'render CharacterScreenStrings,
    unspent: i32,
    actions_out: &mut Vec<CharacterUiAction>,
) {
    let t = ctx.theme;

    ui_card(clay, ctx, &CardConfig::new("char-sheet-card"), |clay, ctx| {
        // 1. Editable Character Name
        let name_empty = ui.name_draft.trim().is_empty();
        let mut name_cfg =
            TextInputConfig::new(FIELD_CHAR_NAME, ui.name_draft.as_str(), "Imię postaci…");
        name_cfg.width = grow!();
        name_cfg.font_id = FONT_SANS_BOLD;
        name_cfg.error = name_empty;
        name_cfg.meta = Some(ElementMeta::new("char-name-input", "textbox"));
        ui_text_input(clay, ctx, &name_cfg);

        // 2. Centered Poziom - N +
        ui_row_aligned(
            clay,
            t.space_md,
            LayoutAlignmentX::Center,
            LayoutAlignmentY::Center,
            |clay| {
                ui_text_nowrap(clay, "Poziom", FONT_SANS_BOLD, t.font_sm, t.text_secondary);
                match ui_stepper(
                    clay,
                    ctx,
                    &StepperConfig {
                        id: FIELD_CHAR_LEVEL,
                        value_text: strings.level.as_str(),
                        tone: Tone::Amber,
                        size: StepperSize::Md,
                        can_decrement: engine.character.level > 1,
                        can_increment: true,
                        editable: true,
                        disabled: false,
                        dec_meta: Some(ElementMeta::new("char-level-dec", "button")),
                        val_meta: Some(ElementMeta::new("char-level-val", "spinbutton")),
                        inc_meta: Some(ElementMeta::new("char-level-inc", "button")),
                    },
                ) {
                    StepperAction::Decrement => actions_out.push(CharacterUiAction::Command(
                        GameCommand::ModifyLevel { delta: -1 },
                    )),
                    StepperAction::Increment => actions_out.push(CharacterUiAction::Command(
                        GameCommand::ModifyLevel { delta: 1 },
                    )),
                    StepperAction::None | StepperAction::FocusInput => {}
                }
            },
        );

        // 3. Derived Stats 2x2 + 1 Grid (with hover breakdown popovers!)
        render_derived_stats_grid(clay, ctx, strings);

        // 4. Podstawowe Atrybuty (ONE single - / val / + per row + hover popover!)
        render_core_attributes_list(clay, ctx, engine, strings, unspent, actions_out);
    });
}

fn render_derived_stats_grid<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    strings: &'render CharacterScreenStrings,
) {
    let t = ctx.theme;
    ui_col(clay, t.space_sm, |clay| {
        for pair in [(0usize, Some(1usize)), (2, Some(3)), (4, None)] {
            ui_row(clay, t.space_sm, |clay| {
                render_derived_tile(
                    clay,
                    ctx,
                    &DERIVED_META[pair.0],
                    &strings.derived[pair.0],
                    TooltipPlacement::BelowStart,
                );
                if let Some(right_idx) = pair.1 {
                    render_derived_tile(
                        clay,
                        ctx,
                        &DERIVED_META[right_idx],
                        &strings.derived[right_idx],
                        TooltipPlacement::Below,
                    );
                } else {
                    ui_grow(clay, |_| {});
                }
            });
        }
    });
}

fn render_core_attributes_list<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    engine: &'render GameEngine,
    strings: &'render CharacterScreenStrings,
    unspent: i32,
    actions_out: &mut Vec<CharacterUiAction>,
) {
    let t = ctx.theme;
    ui_section_header(
        clay,
        ctx,
        &SectionHeaderConfig {
            id: "char-attrs-hdr",
            title: "PODSTAWOWE ATRYBUTY",
            subtitle: None,
            badge: Some((
                strings.unspent_badge.as_str(),
                strings.unspent_tone.unwrap_or(Tone::Neutral),
            )),
            tone: Some(Tone::Amber),
        },
    );

    ui_col(clay, t.space_sm, |clay| {
        for (i, meta) in CORE_META.iter().enumerate() {
            render_core_attr_row(
                clay,
                ctx,
                meta,
                &strings.core[i],
                engine.character.attributes.base(meta.stat),
                unspent,
                actions_out,
            );
        }
    });
}

fn render_core_attr_row<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    meta: &CoreMeta,
    fmt: &'render FormattedCoreAttr,
    base_val: i32,
    unspent: i32,
    actions_out: &mut Vec<CharacterUiAction>,
) {
    let t = ctx.theme;
    let pal = t.palette(meta.tone);
    let tip_rows = tooltip_rows(&fmt.tooltip);

    ui_tooltip_box(
        clay,
        ctx,
        &TooltipBoxConfig {
            id: meta.tip_id,
            tooltip_title: fmt.tooltip.title.as_str(),
            rows: &tip_rows,
            placement: TooltipPlacement::Above,
            meta: None,
            popup_meta: Some(ElementMeta::new(meta.tip_test_id, "tooltip")),
        },
        |clay, ctx| {
            let row_id = clay.id(meta.row_id);
            ctx.register_meta(row_id, Some(ElementMeta::new(meta.row_id, "region")));

            let mut row_decl = Declaration::new();
            row_decl
                .id(row_id)
                .layout()
                .width(grow!())
                .height(fixed!(ATTR_ROW_H))
                .padding(Padding::horizontal(t.space_md))
                .child_gap(t.space_sm)
                .child_alignment(Alignment::new(
                    LayoutAlignmentX::Left,
                    LayoutAlignmentY::Center,
                ))
                .direction(LayoutDirection::LeftToRight)
                .end()
                .corner_radius()
                .all(t.radius_sm)
                .end()
                .border()
                .color(pal.border)
                .all_directions(t.border_thin)
                .end()
                .background_color(pal.bg_subtle);

            clay.with(&row_decl, |clay| {
                ui_grow(clay, |clay| {
                    ui_row_center(clay, t.space_xs, |clay| {
                        ui_text_nowrap(clay, meta.label, FONT_SANS_BOLD, t.font_sm, pal.text);
                        if let Some(deriv_str) = fmt.deriv_badge.as_deref() {
                            ui_badge(
                                clay,
                                ctx,
                                meta.deriv_badge_id,
                                deriv_str,
                                Tone::Amber,
                                None,
                            );
                        }
                    });
                });

                match ui_stepper(
                    clay,
                    ctx,
                    &StepperConfig {
                        id: meta.base_id,
                        value_text: fmt.total.as_str(),
                        tone: meta.tone,
                        size: StepperSize::Sm,
                        can_decrement: base_val > 0,
                        can_increment: unspent > 0,
                        editable: false,
                        disabled: false,
                        dec_meta: Some(ElementMeta::new(meta.base_dec, "button")),
                        val_meta: Some(ElementMeta::new(meta.base_val, "status")),
                        inc_meta: Some(ElementMeta::new(meta.base_inc, "button")),
                    },
                ) {
                    StepperAction::Decrement => {
                        actions_out.push(CharacterUiAction::Command(GameCommand::ModifyBaseStat {
                            stat: meta.stat,
                            delta: -1,
                        }));
                    }
                    StepperAction::Increment => {
                        actions_out.push(CharacterUiAction::Command(GameCommand::ModifyBaseStat {
                            stat: meta.stat,
                            delta: 1,
                        }));
                    }
                    StepperAction::None | StepperAction::FocusInput => {}
                }
            });
        },
    );
}

fn render_derived_tile<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    meta: &DerivedMeta,
    fmt: &'render FormattedTooltip,
    placement: TooltipPlacement,
) {
    let t = ctx.theme;
    let pal = t.palette(meta.tone);
    let tip_rows = tooltip_rows(fmt);

    ui_grow(clay, |clay| {
        ui_tooltip_box(
            clay,
            ctx,
            &TooltipBoxConfig {
                id: meta.tip_id,
                tooltip_title: fmt.title.as_str(),
                rows: &tip_rows,
                placement,
                meta: None,
                popup_meta: Some(ElementMeta::new(meta.tip_test_id, "tooltip")),
            },
            |clay, ctx| {
                let cell_id = clay.id(meta.cell_id);
                ctx.register_meta(cell_id, Some(ElementMeta::new(meta.cell_id, "status")));
                let hovered = clay.pointer_over(cell_id);

                let mut cell_decl = Declaration::new();
                cell_decl
                    .id(cell_id)
                    .layout()
                    .width(grow!())
                    .height(fixed!(DERIVED_TILE_H))
                    .padding(Padding::new(t.space_sm, t.space_sm, t.space_xs, t.space_xs))
                    .child_gap(t.space_2xs)
                    .child_alignment(Alignment::new(
                        LayoutAlignmentX::Center,
                        LayoutAlignmentY::Center,
                    ))
                    .direction(LayoutDirection::TopToBottom)
                    .end()
                    .corner_radius()
                    .all(t.radius_sm)
                    .end()
                    .border()
                    .color(if hovered { pal.text } else { pal.border })
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(pal.bg_subtle);

                clay.with(&cell_decl, |clay| {
                    ui_text_nowrap(clay, meta.label, FONT_SANS_BOLD, t.font_2xs, pal.text);
                    ui_text_nowrap(
                        clay,
                        fmt.total.as_str(),
                        FONT_MONO,
                        t.font_xl,
                        pal.text_bright,
                    );
                });
            },
        );
    });
}

fn render_armor_fragment_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    idx: usize,
    frag: &'render FormattedArmorFragment,
) {
    let t = ctx.theme;
    let rose = t.palette(Tone::Rose);
    let (bg, border) = if frag.destroyed {
        (rose.bg_subtle, rose.border)
    } else {
        (t.bg_sunken, t.border_subtle)
    };

    let mut card = Declaration::new();
    card.id(clay.id_index("char-armor-frag", idx as u32 + 1))
        .layout()
        .width(grow!())
        .padding(Padding::all(t.space_md))
        .child_gap(t.space_xs)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_sm)
        .end()
        .border()
        .color(border)
        .all_directions(t.border_thin)
        .end()
        .background_color(bg);

    clay.with(&card, |clay| {
        // Top row: Name + optional ZNISZCZONY pill | Tier pill on right
        ui_row_center(clay, t.space_xs, |clay| {
            ui_grow(clay, |clay| {
                ui_row_center(clay, t.space_xs, |clay| {
                    ui_text_nowrap(
                        clay,
                        frag.name.as_str(),
                        FONT_SANS_BOLD,
                        t.font_sm,
                        t.text_primary,
                    );
                    if frag.destroyed {
                        ui_chip(clay, ctx, "ZNISZCZONY", Tone::Rose, ChipStyle::Subtle);
                    }
                });
            });
            ui_chip(clay, ctx, frag.tier_label, frag.tier_tone, ChipStyle::Subtle);
        });

        // Middle row: Slim HP bar + right-aligned X/Y HP
        ui_row_center(clay, t.space_sm, |clay| {
            let mut track = Declaration::new();
            track
                .layout()
                .width(grow!())
                .height(fixed!(t.progress_h_sm))
                .direction(LayoutDirection::LeftToRight)
                .end()
                .corner_radius()
                .all(t.radius_pill)
                .end()
                .background_color(t.bg_elevated);
            clay.with(&track, |clay| {
                if frag.hp_ratio > 0.001 {
                    let fill_tone = if frag.hp_ratio >= 0.99 {
                        Tone::Emerald
                    } else {
                        Tone::Amber
                    };
                    let mut fill = Declaration::new();
                    fill.layout()
                        .width(Sizing::Percent(frag.hp_ratio))
                        .height(grow!())
                        .end()
                        .corner_radius()
                        .all(t.radius_pill)
                        .end()
                        .background_color(t.palette(fill_tone).fill_hover);
                    clay.with(&fill, |_| {});
                }
            });

            let hp_color = if frag.destroyed {
                rose.text
            } else {
                t.text_secondary
            };
            ui_text_nowrap(clay, frag.hp_label.as_str(), FONT_MONO, t.font_xs, hp_color);
        });

        // Bottom row: reduction + slot metadata
        ui_text_nowrap(
            clay,
            frag.meta_label.as_str(),
            FONT_MONO,
            t.font_2xs,
            t.text_muted,
        );
    });
}

fn render_armor_legend_dot<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    label: &'render str,
    tone: Tone,
) {
    let t = ctx.theme;
    let pal = t.palette(tone);
    ui_row_center(clay, t.space_2xs, |clay| {
        let mut dot = Declaration::new();
        dot.layout()
            .width(fixed!(t.status_dot_size))
            .height(fixed!(t.status_dot_size))
            .end()
            .corner_radius()
            .all(t.radius_pill)
            .end()
            .background_color(pal.fill_hover);
        clay.with(&dot, |_| {});
        ui_text_nowrap(clay, label, FONT_SANS_BOLD, t.font_2xs, pal.text);
    });
}

fn render_col2_armor_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    strings: &'render CharacterScreenStrings,
) {
    let t = ctx.theme;

    ui_card(
        clay,
        ctx,
        &CardConfig {
            meta: Some(ElementMeta::new("char-armor-card", "region")),
            ..CardConfig::new("char-armor-card-el")
        },
        |clay, ctx| {
            // Header: Shield icon + ZBROJA on left, slot ratio badge on right
            ui_row_center(clay, t.space_xs, |clay| {
                ui_icon(
                    clay,
                    ctx,
                    "char-armor-ico",
                    1,
                    IconId::Shield,
                    t.icon_md,
                    t.palette(Tone::Sky).text,
                );
                ui_grow(clay, |clay| {
                    ui_text_nowrap(
                        clay,
                        "ZBROJA",
                        FONT_SANS_BOLD,
                        t.font_md,
                        t.palette(Tone::Sky).text,
                    );
                });
                ui_chip(
                    clay,
                    ctx,
                    strings.armor_slots_ratio.as_str(),
                    Tone::Neutral,
                    ChipStyle::Subtle,
                );
            });

            // Optional Rose warning banner when damaged / destroyed
            if let Some(warn) = &strings.armor_warning {
                let rose = t.palette(Tone::Rose);
                let mut banner = Declaration::new();
                banner
                    .id(clay.id("char-armor-warn"))
                    .layout()
                    .width(grow!())
                    .padding(Padding::new(t.space_md, t.space_md, t.space_xs, t.space_xs))
                    .direction(LayoutDirection::LeftToRight)
                    .end()
                    .corner_radius()
                    .all(t.radius_sm)
                    .end()
                    .border()
                    .color(rose.border)
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(rose.bg_subtle);
                clay.with(&banner, |clay| {
                    ui_text(clay, warn.as_str(), FONT_SANS_BOLD, t.font_xs, rose.text_bright);
                });
            }

            ui_divider(clay, ctx, "char-armor-top-div");

            if strings.armor_fragments.is_empty() {
                ui_text(
                    clay,
                    "Brak założonej zbroi. Załóż fragmenty w zakładce Przedmioty → Na sobie.",
                    FONT_SANS,
                    t.font_xs,
                    t.text_muted,
                );
            } else {
                ui_col(clay, t.space_sm, |clay| {
                    for (idx, frag) in strings.armor_fragments.iter().enumerate() {
                        render_armor_fragment_card(clay, ctx, idx, frag);
                    }
                });
            }

            ui_divider(clay, ctx, "char-armor-div");

            // Footer: ZUŻYWANE: X | MAKS.: Y
            ui_row_center(clay, t.space_sm, |clay| {
                ui_grow(clay, |clay| {
                    ui_row_center(clay, t.space_2xs, |clay| {
                        ui_text_nowrap(clay, "ZUŻYWANE:", FONT_MONO, t.font_xs, t.text_muted);
                        ui_text_nowrap(
                            clay,
                            strings.armor_used_num.as_str(),
                            FONT_MONO,
                            t.font_xs,
                            t.palette(Tone::Sky).text,
                        );
                    });
                });
                ui_row_center(clay, t.space_2xs, |clay| {
                    ui_text_nowrap(clay, "MAKS.:", FONT_MONO, t.font_xs, t.text_muted);
                    ui_text_nowrap(
                        clay,
                        strings.armor_max_num.as_str(),
                        FONT_MONO,
                        t.font_xs,
                        t.text_primary,
                    );
                });
            });

            // Segmented capacity bar: Emerald (CAŁE) + Rose (ZNISZCZONE) + dark free remainder
            let segments = [
                BarSegment {
                    ratio: strings.armor_intact_ratio,
                    tone: Tone::Emerald,
                },
                BarSegment {
                    ratio: strings.armor_broken_ratio,
                    tone: Tone::Rose,
                },
            ];
            ui_segmented_bar(
                clay,
                ctx,
                "char-armor-bar",
                &segments,
                t.progress_h_md,
                Some(ElementMeta::new("char-armor-bar", "progressbar")),
            );

            // Legend row: ● CAŁE  ● ZNISZCZONE  |  Wolne: Z
            ui_row_center(clay, t.space_sm, |clay| {
                ui_grow(clay, |clay| {
                    ui_row_center(clay, t.space_md, |clay| {
                        render_armor_legend_dot(clay, ctx, "CAŁE", Tone::Emerald);
                        render_armor_legend_dot(clay, ctx, "ZNISZCZONE", Tone::Rose);
                    });
                });
                ui_row_center(clay, t.space_2xs, |clay| {
                    ui_text_nowrap(clay, "Wolne:", FONT_SANS, t.font_xs, t.text_muted);
                    ui_text_nowrap(
                        clay,
                        strings.armor_free_num.as_str(),
                        FONT_MONO,
                        t.font_xs,
                        t.palette(Tone::Sky).text,
                    );
                });
            });
        },
    );
}

struct StatSummaryRowSpec<'render> {
    tip_id: &'static str,
    tip_test_id: &'static str,
    row_id: &'static str,
    label: &'static str,
    tone: Tone,
    tooltip: &'render FormattedTooltip,
}

fn render_stat_summary_row<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    spec: &StatSummaryRowSpec<'render>,
) {
    let t = ctx.theme;
    let tip_rows = tooltip_rows(spec.tooltip);

    ui_tooltip_box(
        clay,
        ctx,
        &TooltipBoxConfig {
            id: spec.tip_id,
            tooltip_title: spec.tooltip.title.as_str(),
            rows: &tip_rows,
            placement: TooltipPlacement::Below,
            meta: None,
            popup_meta: Some(ElementMeta::new(spec.tip_test_id, "tooltip")),
        },
        |clay, ctx| {
            let pal = t.palette(spec.tone);
            let row_id = clay.id(spec.row_id);
            ctx.register_meta(row_id, Some(ElementMeta::new(spec.row_id, "status")));

            let mut decl = Declaration::new();
            decl.id(row_id)
                .layout()
                .width(grow!())
                .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
                .child_alignment(Alignment::new(
                    LayoutAlignmentX::Left,
                    LayoutAlignmentY::Center,
                ))
                .direction(LayoutDirection::LeftToRight)
                .end()
                .corner_radius()
                .all(t.radius_sm)
                .end()
                .border()
                .color(pal.border)
                .all_directions(t.border_thin)
                .end()
                .background_color(pal.bg_subtle);

            clay.with(&decl, |clay| {
                ui_grow(clay, |clay| {
                    ui_text_nowrap(clay, spec.label, FONT_SANS_BOLD, t.font_sm, pal.text);
                });
                ui_text_nowrap(
                    clay,
                    spec.tooltip.total.as_str(),
                    FONT_MONO,
                    t.font_md,
                    pal.text_bright,
                );
            });
        },
    );
}

fn render_col2_magia_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render CharacterScreenState,
    strings: &'render CharacterScreenStrings,
    actions_out: &mut Vec<CharacterUiAction>,
) {
    let t = ctx.theme;

    ui_card(
        clay,
        ctx,
        &CardConfig {
            meta: Some(ElementMeta::new("char-magia-card", "region")),
            ..CardConfig::new("char-magia-card-el")
        },
        |clay, ctx| {
            ui_row_center(clay, t.space_sm, |clay| {
                ui_grow(clay, |clay| {
                    ui_text_nowrap(
                        clay,
                        "MAGIA",
                        FONT_SANS_BOLD,
                        t.font_md,
                        t.palette(Tone::Purple).text,
                    );
                });
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Subtle(Tone::Purple),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new("char-end-day-btn", "button")),
                        ..ButtonConfig::new("char-end-day-btn", "Zakończ dzień")
                    },
                ) {
                    actions_out.push(CharacterUiAction::Command(GameCommand::EndDay));
                }
            });

            ui_divider(clay, ctx, "char-magia-div");

            render_stat_summary_row(
                clay,
                ctx,
                &StatSummaryRowSpec {
                    tip_id: "char-tip-mana",
                    tip_test_id: "char-tip-mana-pop",
                    row_id: "char-stat-mana",
                    label: "Max Mana:",
                    tone: Tone::Primary,
                    tooltip: &strings.max_mana,
                },
            );

            render_stat_summary_row(
                clay,
                ctx,
                &StatSummaryRowSpec {
                    tip_id: "char-tip-mana-turn",
                    tip_test_id: "char-tip-mana-turn-pop",
                    row_id: "char-stat-mana-turn",
                    label: "Mana na turę:",
                    tone: Tone::Purple,
                    tooltip: &strings.mana_per_turn,
                },
            );

            // Aktualna Mana bar (animated spring gauge with trailing spend ghost)
            ui_animated_progress_bar(
                clay,
                ctx,
                &AnimatedProgressBarConfig {
                    id: "char-mana-bar",
                    label: Some("Aktualna Mana"),
                    value_text: Some(strings.mana_ratio.as_str()),
                    state: ui.mana_bar,
                    tone: Tone::Primary,
                    trail_tone: Some(Tone::Sky),
                    height: t.progress_h_md,
                    meta: Some(ElementMeta::new("char-mana-bar", "progressbar")),
                },
            );

            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Solid(Tone::Emerald),
                    size: ButtonSize::Md,
                    disabled: !strings.can_heal_with_mana,
                    fill_width: true,
                    meta: Some(ElementMeta::new("char-heal-mana-btn", "button")),
                    ..ButtonConfig::new("char-heal-mana-btn", "Ulecz za pozostałą manę")
                },
            ) {
                actions_out.push(CharacterUiAction::Command(GameCommand::HealRemainingMana));
            }
        },
    );
}

fn render_col3_status_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    strings: &'render CharacterScreenStrings,
    actions_out: &mut Vec<CharacterUiAction>,
) {
    let t = ctx.theme;

    ui_card(
        clay,
        ctx,
        &CardConfig {
            meta: Some(ElementMeta::new("char-status-card", "region")),
            ..CardConfig::new("char-status-card-el")
        },
        |clay, ctx| {
            ui_row_center(clay, t.space_sm, |clay| {
                ui_grow(clay, |clay| {
                    ui_text_nowrap(
                        clay,
                        "STATUSY",
                        FONT_SANS_BOLD,
                        t.font_md,
                        t.text_primary,
                    );
                });
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Solid(Tone::Amber),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new("se-add-btn", "button")),
                        ..ButtonConfig::new("se-add-btn", "+ Dodaj status")
                    },
                ) {
                    actions_out.push(CharacterUiAction::OpenNewStatusModal);
                }
            });

            ui_divider(clay, ctx, "char-status-div");

            if strings.statuses.is_empty() {
                let mut empty_wrap = Declaration::new();
                empty_wrap
                    .layout()
                    .width(grow!())
                    .padding(Padding::vertical(t.space_lg))
                    .child_alignment(Alignment::new(
                        LayoutAlignmentX::Center,
                        LayoutAlignmentY::Center,
                    ))
                    .end();
                clay.with(&empty_wrap, |clay| {
                    ui_text(clay, "Brak statusów", FONT_SANS, t.font_sm, t.text_muted);
                });
            } else {
                ui_col(clay, t.space_sm, |clay| {
                    for (i, item) in strings.statuses.iter().take(MAX_STATUS_SLOTS).enumerate() {
                        render_status_effect_card(clay, ctx, i, item, actions_out);
                    }
                });
            }
        },
    );
}

fn render_status_effect_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    slot: usize,
    item: &'render FormattedStatusItem,
    actions_out: &mut Vec<CharacterUiAction>,
) {
    let t = ctx.theme;
    let card_id = clay.id(STATUS_CARD_IDS[slot]);
    ctx.register_meta(card_id, Some(ElementMeta::new(STATUS_CARD_IDS[slot], "region")));

    let border_col = if item.active {
        t.palette(Tone::Amber).border
    } else {
        t.border_subtle
    };
    let bg = if item.active {
        t.bg_elevated
    } else {
        t.bg_sunken
    };

    let mut decl = Declaration::new();
    decl.id(card_id)
        .layout()
        .width(grow!())
        .padding(Padding::all(t.space_sm))
        .child_gap(t.space_xs)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .border()
        .color(border_col)
        .all_directions(t.border_thin)
        .end()
        .background_color(bg);

    clay.with(&decl, |clay| {
        // Top row: Title + Active/Edit/Delete buttons
        ui_row_center(clay, t.space_xs, |clay| {
            ui_grow(clay, |clay| {
                ui_text(
                    clay,
                    item.title.as_str(),
                    FONT_SANS_BOLD,
                    t.font_sm,
                    if item.active {
                        t.text_primary
                    } else {
                        t.text_muted
                    },
                );
            });

            let tog_label = if item.active { "ON" } else { "OFF" };
            let tog_style = if item.active {
                ButtonStyle::Subtle(Tone::Emerald)
            } else {
                ButtonStyle::Outline(Tone::Neutral)
            };
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: tog_style,
                    size: ButtonSize::Sm,
                    meta: Some(ElementMeta::new(STATUS_TOGGLE_IDS[slot], "switch")),
                    ..ButtonConfig::new(STATUS_TOGGLE_IDS[slot], tog_label)
                },
            ) {
                actions_out.push(CharacterUiAction::Command(
                    GameCommand::ToggleStatusEffect { id: item.id },
                ));
            }

            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Ghost,
                    size: ButtonSize::Sm,
                    meta: Some(ElementMeta::new(STATUS_EDIT_IDS[slot], "button")),
                    ..ButtonConfig::new(STATUS_EDIT_IDS[slot], "Edytuj")
                },
            ) {
                actions_out.push(CharacterUiAction::OpenEditStatusModal(item.id));
            }

            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Ghost,
                    size: ButtonSize::Sm,
                    meta: Some(ElementMeta::new(STATUS_DEL_IDS[slot], "button")),
                    ..ButtonConfig::new(STATUS_DEL_IDS[slot], "×")
                },
            ) {
                actions_out.push(CharacterUiAction::Command(
                    GameCommand::RemoveStatusEffect { id: item.id },
                ));
            }
        });

        if !item.description.is_empty() {
            ui_text(
                clay,
                item.description.as_str(),
                FONT_SANS,
                t.font_xs,
                t.text_secondary,
            );
        }

        // Modifier summary chips
        for (chip_text, chip_tone) in &item.chips {
            let pal = t.palette(if item.active {
                *chip_tone
            } else {
                Tone::Neutral
            });
            ui_text_nowrap(
                clay,
                chip_text.as_str(),
                FONT_MONO,
                t.font_xs,
                pal.text_bright,
            );
        }
    });
}

fn render_modal_dropdown<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    controls: &mut StatusModalControls,
    which: ModalDropdown,
    id: &'static str,
    options: &[ChoiceOption<'static>],
    selected: usize,
) -> Option<usize> {
    let was_open = controls.select_mut(which).open;
    let picked = ui_select(
        clay,
        ctx,
        &SelectConfig {
            id,
            options,
            selected: selected.min(options.len().saturating_sub(1)),
            width: grow!(),
            disabled: false,
            meta: Some(ElementMeta::new(id, "combobox")),
        },
        controls.select_mut(which),
    );
    if !was_open && controls.select_mut(which).open {
        controls.close_other_dropdowns(which);
    }
    picked
}

fn render_modal_modifier_builder<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render CharacterScreenState,
    controls: &mut StatusModalControls,
    actions_out: &mut Vec<CharacterUiAction>,
) {
    let t = ctx.theme;
    let stat_idx = ui.status_modal.stat_idx;
    let is_core_stat = stat_idx < CORE_STAT_OPTION_COUNT;
    let is_custom_stat = stat_idx == CUSTOM_STAT_OPTION_IDX;

    ui_text_nowrap(
        clay,
        "Modyfikatory statystyk",
        FONT_SANS_BOLD,
        t.font_sm,
        t.text_primary,
    );

    ui_col(clay, t.space_2xs, |clay| {
        ui_text_nowrap(
            clay,
            "Statystyka / atrybut",
            FONT_SANS_BOLD,
            t.font_xs,
            t.text_muted,
        );
        if let Some(next_stat) = render_modal_dropdown(
            clay,
            ctx,
            controls,
            ModalDropdown::Stat,
            "se-mod-stat-select",
            &STAT_SELECT_OPTS,
            stat_idx,
        ) {
            actions_out.push(CharacterUiAction::SetModalStat(next_stat));
        }
    });

    if is_custom_stat {
        let mut cfg = TextInputConfig::new(
            FIELD_SE_CUSTOM_NAME,
            ui.status_modal.custom_stat_name.as_str(),
            "Nazwa własnej statystyki (np. Szczęście, Inicjatywa)…",
        );
        cfg.meta = Some(ElementMeta::new(FIELD_SE_CUSTOM_NAME, "textbox"));
        ui_text_input(clay, ctx, &cfg);
    }

    // Operation + optional Core Scope dropdowns
    ui_row_center(clay, t.space_sm, |clay| {
        ui_grow(clay, |clay| {
            if let Some(next_op) = render_modal_dropdown(
                clay,
                ctx,
                controls,
                ModalDropdown::Op,
                "se-mod-op-select",
                &MOD_OP_OPTS,
                ui.status_modal.op_idx,
            ) {
                actions_out.push(CharacterUiAction::SetModalOp(next_op));
            }
        });

        if is_core_stat {
            ui_grow(clay, |clay| {
                if let Some(next_scope) = render_modal_dropdown(
                    clay,
                    ctx,
                    controls,
                    ModalDropdown::Scope,
                    "se-mod-scope-select",
                    &MOD_SCOPE_OPTS,
                    ui.status_modal.scope_idx,
                ) {
                    actions_out.push(CharacterUiAction::SetModalScope(next_scope));
                }
            });
        }
    });

    // Value input + "+ Dodaj modyfikator"
    ui_row_center(clay, t.space_sm, |clay| {
        let mut val_cfg = TextInputConfig::new(
            FIELD_SE_VALUE,
            ui.status_modal.value_input.as_str(),
            "Wartość",
        );
        val_cfg.width = fixed!(VALUE_INPUT_W);
        val_cfg.font_id = FONT_MONO;
        val_cfg.meta = Some(ElementMeta::new(FIELD_SE_VALUE, "textbox"));
        ui_text_input(clay, ctx, &val_cfg);

        let can_add_mod = !is_custom_stat || !ui.status_modal.custom_stat_name.trim().is_empty();
        if ui_button(
            clay,
            ctx,
            &ButtonConfig {
                style: ButtonStyle::Subtle(Tone::Amber),
                size: ButtonSize::Md,
                disabled: !can_add_mod,
                meta: Some(ElementMeta::new("se-mod-add-btn", "button")),
                ..ButtonConfig::new("se-mod-add-btn", "+ Dodaj modyfikator")
            },
        ) {
            actions_out.push(CharacterUiAction::AddDraftModifier);
        }
    });
}

fn render_modal_draft_list<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    controls: &mut StatusModalControls,
    strings: &'render CharacterScreenStrings,
    actions_out: &mut Vec<CharacterUiAction>,
) {
    let t = ctx.theme;
    let mut list_box = Declaration::new();
    list_box
        .layout()
        .width(grow!())
        .height(fixed!(MODAL_DRAFT_LIST_H))
        .padding(Padding::all(t.space_sm))
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_sm)
        .end()
        .border()
        .color(t.border_subtle)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_sunken);

    clay.with(&list_box, |clay| {
        if strings.draft_mod_labels.is_empty() {
            ui_text(
                clay,
                "Brak modyfikatorów w tym statusie. Wybierz statystykę z listy powyżej i kliknij „+ Dodaj modyfikator”.",
                FONT_SANS,
                t.font_sm,
                t.text_muted,
            );
        } else {
            ui_scroll_area(
                clay,
                ctx,
                &ScrollAreaConfig {
                    gap: t.space_xs,
                    meta: Some(ElementMeta::new("se-draft-list", "region")),
                    scrollbar_meta: Some(ElementMeta::new("se-draft-scrollbar", "scrollbar")),
                    ..ScrollAreaConfig::new("se-draft-list", grow!())
                },
                &mut controls.draft_scroll,
                |clay, ctx| {
                    for (i, (lbl, tone)) in strings
                        .draft_mod_labels
                        .iter()
                        .take(MAX_STATUS_SLOTS)
                        .enumerate()
                    {
                        let pal = t.palette(*tone);
                        let mut row_decl = Declaration::new();
                        row_decl
                            .id(clay.id_index("se-draft-row", i as u32 + 1))
                            .layout()
                            .width(grow!())
                            .padding(Padding::new(
                                t.space_sm,
                                t.space_2xs,
                                t.space_2xs,
                                t.space_2xs,
                            ))
                            .child_gap(t.space_sm)
                            .child_alignment(Alignment::new(
                                LayoutAlignmentX::Left,
                                LayoutAlignmentY::Center,
                            ))
                            .direction(LayoutDirection::LeftToRight)
                            .end()
                            .corner_radius()
                            .all(t.radius_sm)
                            .end()
                            .border()
                            .color(pal.border)
                            .all_directions(t.border_thin)
                            .end()
                            .background_color(pal.bg_subtle);

                        clay.with(&row_decl, |clay| {
                            ui_grow(clay, |clay| {
                                ui_text_nowrap(
                                    clay,
                                    lbl.as_str(),
                                    FONT_MONO,
                                    t.font_sm,
                                    pal.text_bright,
                                );
                            });
                            if ui_button(
                                clay,
                                ctx,
                                &ButtonConfig {
                                    style: ButtonStyle::Ghost,
                                    size: ButtonSize::Sm,
                                    meta: Some(ElementMeta::new(DRAFT_MOD_RM_IDS[i], "button")),
                                    ..ButtonConfig::new(DRAFT_MOD_RM_IDS[i], "×")
                                },
                            ) {
                                actions_out.push(CharacterUiAction::RemoveDraftModifier(i));
                            }
                        });
                    }
                },
            );
        }
    });
}

pub fn render_status_modal<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render CharacterScreenState,
    controls: &mut StatusModalControls,
    strings: &'render CharacterScreenStrings,
    actions_out: &mut Vec<CharacterUiAction>,
) {
    let t = ctx.theme;
    let is_editing = ui.status_modal.editing_id.is_some();
    let title_str = if is_editing {
        "Edytuj status"
    } else {
        "Nowy status"
    };
    let can_save = !ui.status_modal.title.trim().is_empty();
    let mut footer_action: Option<CharacterUiAction> = None;

    let dismissed = ui_modal(
        clay,
        ctx,
        &ModalConfig {
            id: "se-modal",
            title: title_str,
            subtitle: None,
            size: ModalSize::Lg,
            tone: Tone::Amber,
            backdrop_meta: Some(ElementMeta::new("se-modal-backdrop", "presentation")),
            dialog_meta: Some(ElementMeta::new("se-modal-dialog", "dialog")),
            close_meta: Some(ElementMeta::new("se-modal-close", "button")),
        },
        |clay, ctx| {
            // 1. Title + Active toggle row
            ui_row_center(clay, t.space_lg, |clay| {
                ui_grow(clay, |clay| {
                    ui_col(clay, t.space_2xs, |clay| {
                        ui_text_nowrap(clay, "Tytuł", FONT_SANS_BOLD, t.font_xs, t.text_muted);
                        let mut cfg = TextInputConfig::new(
                            FIELD_SE_TITLE,
                            ui.status_modal.title.as_str(),
                            "np. Błogosławieństwo, Trucizna…",
                        );
                        cfg.meta = Some(ElementMeta::new(FIELD_SE_TITLE, "textbox"));
                        ui_text_input(clay, ctx, &cfg);
                    });
                });
                ui_toggle(
                    clay,
                    ctx,
                    &ToggleConfig {
                        id: "se-input-active",
                        label: Some("Status aktywny"),
                        disabled: false,
                        bypass_readonly: false,
                        tone: Tone::Purple,
                        meta: Some(ElementMeta::new("se-input-active", "switch")),
                    },
                    &mut controls.active_toggle,
                );
            });

            // 2. Description (roomy multi-line textarea)
            ui_col(clay, t.space_2xs, |clay| {
                ui_text_nowrap(clay, "Opis", FONT_SANS_BOLD, t.font_xs, t.text_muted);
                let mut cfg = TextAreaConfig::new(
                    FIELD_SE_DESC,
                    ui.status_modal.description.as_str(),
                    "Szczegółowy opis efektu, czasu trwania lub warunków…",
                );
                cfg.rows = MODAL_DESC_ROWS;
                cfg.meta = Some(ElementMeta::new(FIELD_SE_DESC, "textbox"));
                ui_text_area(clay, ctx, &cfg);
            });

            ui_divider(clay, ctx, "se-modal-div-1");

            // 3. Modifier Builder — Expandable dropdown list for ANY stat!
            render_modal_modifier_builder(clay, ctx, ui, controls, actions_out);

            // 4. Spacious scrollable draft modifier box so the panel feels roomy and never pushes footer off-screen
            render_modal_draft_list(clay, ctx, controls, strings, actions_out);
        },
        |clay, ctx| {
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Outline(Tone::Neutral),
                    size: ButtonSize::Md,
                    meta: Some(ElementMeta::new("se-modal-cancel", "button")),
                    ..ButtonConfig::new("se-modal-cancel", "Anuluj")
                },
            ) {
                footer_action = Some(CharacterUiAction::CloseStatusModal);
            }
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Solid(Tone::Amber),
                    size: ButtonSize::Md,
                    disabled: !can_save,
                    meta: Some(ElementMeta::new("se-modal-save", "button")),
                    ..ButtonConfig::new("se-modal-save", "Zapisz")
                },
            ) {
                footer_action = Some(CharacterUiAction::SaveStatusModal);
            }
        },
    );

    if let Some(act) = footer_action {
        actions_out.push(act);
    }
    if dismissed {
        actions_out.push(CharacterUiAction::CloseStatusModal);
    }
}
