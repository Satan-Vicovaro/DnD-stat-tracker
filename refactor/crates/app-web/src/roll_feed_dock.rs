use clay_layout::ClayLayoutScope;
use game_core::RollEntry;
use ui_kit::{
    context::{ElementMeta, UiContext},
    dice::{
        DieShape, DieTokenView, DieTone, RollEntryView, RollFeedDockConfig, RollFeedDockOutcome,
        ui_roll_feed_panel,
    },
    layout::ScrollState,
};

const ROLL_ITEM_META_IDS: [&str; 20] = [
    "roll-feed-item-0",
    "roll-feed-item-1",
    "roll-feed-item-2",
    "roll-feed-item-3",
    "roll-feed-item-4",
    "roll-feed-item-5",
    "roll-feed-item-6",
    "roll-feed-item-7",
    "roll-feed-item-8",
    "roll-feed-item-9",
    "roll-feed-item-10",
    "roll-feed-item-11",
    "roll-feed-item-12",
    "roll-feed-item-13",
    "roll-feed-item-14",
    "roll-feed-item-15",
    "roll-feed-item-16",
    "roll-feed-item-17",
    "roll-feed-item-18",
    "roll-feed-item-19",
];

#[derive(Debug, Default)]
pub struct RollFeedUiState {
    pub rolls: Vec<RollEntry>,
    pub collapsed: bool,
    user_toggled: bool,
    pub scroll: ScrollState,
    pub scroll_to_bottom: bool,
    pub pending_outcome: RollFeedDockOutcome,
}

impl RollFeedUiState {
    pub fn set_rolls(&mut self, rolls: Vec<RollEntry>) {
        let was_empty = self.rolls.is_empty();
        let changed = self.rolls != rolls;
        self.rolls = rolls;
        if was_empty && !self.rolls.is_empty() && !self.user_toggled {
            self.collapsed = false;
        }
        if changed && !self.collapsed {
            self.scroll_to_bottom = true;
        }
    }

    pub fn toggle_collapsed(&mut self) {
        self.collapsed = !self.collapsed;
        self.user_toggled = true;
        if !self.collapsed {
            self.scroll_to_bottom = true;
        }
    }

    /// Extract individual die values to populate weapon cards (falls back to rounded total).
    pub fn card_values_for(&self, index: usize) -> Option<Vec<i32>> {
        let roll = self.rolls.get(index)?;
        if !roll.dice.is_empty() {
            Some(roll.dice.iter().map(|d| d.value as i32).collect())
        } else {
            Some(vec![roll.total.round() as i32])
        }
    }
}

#[derive(Debug)]
struct FormattedRollDie {
    shape: DieShape,
    value: String,
    tone: DieTone,
}

#[derive(Debug)]
struct FormattedRollEntry {
    sender: String,
    show_sender: bool,
    formula: String,
    dice: Vec<FormattedRollDie>,
    total: String,
}

#[derive(Debug, Default)]
pub struct RollFeedStrings {
    count_badge: String,
    entries: Vec<FormattedRollEntry>,
}

fn format_roll_total(val: f64) -> String {
    if (val - val.round()).abs() < 1e-6 {
        format!("{}", val.round() as i64)
    } else {
        format!("{val:.1}")
    }
}

impl RollFeedStrings {
    pub fn rebuild(&mut self, rolls: &[RollEntry]) {
        self.count_badge = rolls.len().to_string();
        self.entries.clear();
        let mut prev_sender: Option<&str> = None;
        for roll in rolls {
            let trimmed_who = roll.who.trim();
            let show_sender = !trimmed_who.is_empty() && prev_sender != Some(trimmed_who);
            if !trimmed_who.is_empty() {
                prev_sender = Some(trimmed_who);
            }
            let sender = if trimmed_who.is_empty() {
                String::new()
            } else {
                format!("{trimmed_who}:")
            };
            let formula = if roll.formula.trim().is_empty() {
                "rolling".to_string()
            } else {
                format!("rolling {}", roll.formula.trim())
            };
            let dice = roll
                .dice
                .iter()
                .map(|d| FormattedRollDie {
                    shape: DieShape::from_sides(d.sides),
                    value: d.value.to_string(),
                    tone: if d.crit_success {
                        DieTone::CritSuccess
                    } else if d.crit_fail {
                        DieTone::CritFail
                    } else {
                        DieTone::Normal
                    },
                })
                .collect();
            self.entries.push(FormattedRollEntry {
                sender,
                show_sender,
                formula,
                dice,
                total: format_roll_total(roll.total),
            });
        }
    }
}

pub fn render_roll_feed_dock<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    collapsed: bool,
    max_height: Option<f32>,
    scroll: &mut ScrollState,
    strings: &'render RollFeedStrings,
) -> RollFeedDockOutcome {
    let dice_views: Vec<Vec<DieTokenView<'render>>> = strings
        .entries
        .iter()
        .map(|e| {
            e.dice
                .iter()
                .map(|d| DieTokenView {
                    shape: d.shape,
                    value: d.value.as_str(),
                    tone: d.tone,
                })
                .collect()
        })
        .collect();

    let total_entries = strings.entries.len();
    let entry_views: Vec<RollEntryView<'_, 'render>> = strings
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| RollEntryView {
            sender: e.sender.as_str(),
            show_sender: e.show_sender,
            formula: e.formula.as_str(),
            dice: dice_views[i].as_slice(),
            total: e.total.as_str(),
            action_hint: Some("Kliknij → karty"),
            is_latest: i + 1 == total_entries,
            meta: ROLL_ITEM_META_IDS
                .get(i)
                .map(|&id| ElementMeta::new(id, "button")),
        })
        .collect();

    let cfg = RollFeedDockConfig {
        id: "app-roll-feed-dock",
        scroll_id: "app-roll-feed-scroll",
        card_id_prefix: "app-roll-feed-card",
        title: "Rzuty (Roll20)",
        count_badge: strings.count_badge.as_str(),
        empty_text: "Czekam na rzuty z Roll20…",
        entries: entry_views.as_slice(),
        collapsed,
        max_height,
        header_meta: Some(ElementMeta::new("roll-feed-header", "button")),
        list_meta: Some(ElementMeta::new("roll-feed-list", "region")),
    };

    ui_roll_feed_panel(clay, ctx, scroll, &cfg)
}
