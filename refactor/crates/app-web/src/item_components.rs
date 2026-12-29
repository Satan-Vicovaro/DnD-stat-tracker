use clay_layout::{
    ClayLayoutScope, Color, Declaration, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
};
use game_core::{ActionCard, ArmorTier, ArmorTierStats, ItemCategory};
use ui_kit::{
    context::{ElementMeta, UiContext},
    display::{ChipStyle, ui_chip},
    icons::{IconId, ui_icon},
    layout::{
        ui_col, ui_fixed_box, ui_grow, ui_row, ui_row_center, ui_text, ui_text_nowrap, ui_vspacer,
    },
    table::{
        ColumnAlign, DataCell, DataColumn, DataRow, DataTableConfig, TableDensity, TableStyle,
        ui_data_table,
    },
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, ItemTone, Theme, Tone},
};

const HEAVY_MELEE_SPACE_THRESHOLD: f64 = 15.0;
const CARD_BADGE_W: f32 = 34.0;

/// Formats a floating-point number without trailing `.00` zeros (e.g. `1.0` -> `"1"`, `1.50` -> `"1.5"`).
pub fn format_compact_f64(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Maps an [`ItemCategory`] (and unit space for heavy vs light melee) to its vector SVG [`IconId`]
/// and restrained subcategory [`ItemTone`] shade.
pub fn item_category_visual(category: ItemCategory, unit_space: f64) -> (IconId, ItemTone) {
    match category {
        ItemCategory::Melee => {
            let tone = if unit_space >= HEAVY_MELEE_SPACE_THRESHOLD {
                ItemTone::MeleeHeavy
            } else {
                ItemTone::MeleeLight
            };
            (IconId::Sword, tone)
        }
        ItemCategory::Ranged => (IconId::Bow, ItemTone::Ranged),
        ItemCategory::Ammo => (IconId::Arrow, ItemTone::Ammo),
        ItemCategory::Armor => (IconId::Armor, ItemTone::Armor),
        ItemCategory::Shield => (IconId::Shield, ItemTone::Shield),
        ItemCategory::Clothing => (IconId::Shirt, ItemTone::Clothing),
        ItemCategory::Container => (IconId::Backpack, ItemTone::Container),
        ItemCategory::RepairKit => (IconId::Wrench, ItemTone::RepairKit),
        ItemCategory::Consumable => (IconId::Flask, ItemTone::Consumable),
        ItemCategory::Supply => (IconId::Package, ItemTone::Supply),
        ItemCategory::MagicStone => (IconId::Gem, ItemTone::MagicStone),
        ItemCategory::Misc => (IconId::Package, ItemTone::Misc),
    }
}

/// Formats a Polish plural card count label (e.g. `"1 karta"`, `"3 karty"`, `"5 kart"`).
pub fn format_cards_count(count: usize) -> String {
    match count {
        0 => String::new(),
        1 => "1 karta".to_string(),
        2..=4 => format!("{count} karty"),
        _ => format!("{count} kart"),
    }
}

/// Pre-formatted weapon/shield action card rebuilt in Phase 1 (`ADR-005`).
pub struct FormattedActionCard {
    pub card_value: i32,
    pub card_num: String,
    pub name: String,
    pub cost: String,
    pub hit: String,
    pub dmg: String,
    pub range: String,
    pub targets: String,
    pub turn: String,
    pub bullets: Vec<String>,
}

impl FormattedActionCard {
    pub fn from_action(act: &ActionCard) -> Self {
        let cost = format!("{} PA", format_compact_f64(act.action_cost));
        let hit = normalize_dash(&act.hit_roll);
        let dmg = normalize_dash(&act.damage_roll);
        let range = normalize_dash(&act.range);
        let targets = normalize_dash(&act.targets);
        let turn = normalize_turn_name(&act.turn_execution);
        let bullets: Vec<String> = act
            .description
            .split("||")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();

        Self {
            card_value: act.card_value,
            card_num: act.card_value.to_string(),
            name: act.action_name.clone(),
            cost,
            hit,
            dmg,
            range,
            targets,
            turn,
            bullets,
        }
    }

    pub fn as_view(&self) -> ActionCardView<'_> {
        ActionCardView {
            card_value: self.card_value,
            card_num: self.card_num.as_str(),
            name: self.name.as_str(),
            cost: self.cost.as_str(),
            hit: self.hit.as_str(),
            dmg: self.dmg.as_str(),
            range: self.range.as_str(),
            targets: self.targets.as_str(),
            turn: self.turn.as_str(),
            bullets: &self.bullets,
        }
    }
}

/// Borrowed view over an action card for shared rendering across Shop and Inventory.
#[derive(Clone, Copy)]
pub struct ActionCardView<'render> {
    pub card_value: i32,
    pub card_num: &'render str,
    pub name: &'render str,
    pub cost: &'render str,
    pub hit: &'render str,
    pub dmg: &'render str,
    pub range: &'render str,
    pub targets: &'render str,
    pub turn: &'render str,
    pub bullets: &'render [String],
}

fn normalize_dash(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("x") {
        "—".to_string()
    } else {
        trimmed.to_string()
    }
}

fn normalize_turn_name(raw: &str) -> String {
    match raw.trim() {
        "Gracz" => "Gracza".to_string(),
        "Gracza/Soj" => "Gracza/Sojusznika".to_string(),
        "Sojusznika/Wro" | "Sojusznka/Wro" => "Sojusznika/Wroga".to_string(),
        other => other.to_string(),
    }
}

fn turn_owner_color(t: &Theme, token: &str) -> Color {
    match token {
        "Gracza" => t.palette(Tone::Emerald).text,
        "Wroga" => t.palette(Tone::Rose).text,
        "Sojusznika" => t.palette(Tone::Sky).text,
        _ => t.text_muted,
    }
}

/// Borderless colored turn-execution statement (`Gracza` Emerald, `Wroga` Rose, `Sojusznika` Sky).
pub fn render_turn_statement<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    turn: &'render str,
) {
    let t = ctx.theme;
    if turn.is_empty() {
        return;
    }
    let (first, second) = match turn.split_once('/') {
        Some((a, b)) => (a, Some(b)),
        None => (turn, None),
    };

    let mut text_row = Declaration::new();
    text_row
        .layout()
        .child_gap(t.space_3xs)
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Left,
            LayoutAlignmentY::Center,
        ))
        .direction(LayoutDirection::LeftToRight)
        .end();
    clay.with(&text_row, |clay| {
        ui_text_nowrap(
            clay,
            first,
            FONT_SANS_BOLD,
            t.font_xs,
            turn_owner_color(t, first),
        );
        if let Some(b) = second {
            ui_text_nowrap(clay, "/", FONT_SANS, t.font_xs, t.text_muted);
            ui_text_nowrap(clay, b, FONT_SANS_BOLD, t.font_xs, turn_owner_color(t, b));
        }
    });
}

fn render_tiered_card_num_pill<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    card_value: i32,
    card_num: &'render str,
) {
    let t = ctx.theme;
    let shade = t.card_value_shade(card_value);
    let mut badge = Declaration::new();
    badge
        .layout()
        .width(fixed!(CARD_BADGE_W))
        .padding(Padding::new(t.space_2xs, t.space_2xs, t.space_3xs, t.space_3xs))
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Center,
            LayoutAlignmentY::Center,
        ))
        .end()
        .corner_radius()
        .all(t.radius_xs)
        .end()
        .border()
        .color(shade.tile_border)
        .all_directions(t.border_thin)
        .end()
        .background_color(shade.tile_bg);
    clay.with(&badge, |clay| {
        ui_text_nowrap(clay, card_num, FONT_MONO, t.font_sm, shade.icon_fg);
    });
}

/// Renders a single **Karty 2** tactical RPG action card from a borrowed [`ActionCardView`].
pub fn render_action_card_view<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id_prefix: &'static str,
    idx: u32,
    card: &ActionCardView<'render>,
    meta: Option<ElementMeta>,
) {
    let t = ctx.theme;
    let tile_id = clay.id_index(id_prefix, idx);
    ctx.register_meta(tile_id, meta);
    let mut tile = Declaration::new();
    tile.id(tile_id)
        .layout()
        .width(Sizing::Percent(0.5))
        .height(grow!())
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
        .background_color(t.bg_panel);

    clay.with(&tile, |clay| {
        // Header: tiered card # + bold title + subtle amber PA chip
        ui_row_center(clay, t.space_xs, |clay| {
            render_tiered_card_num_pill(clay, ctx, card.card_value, card.card_num);
            ui_grow(clay, |clay| {
                ui_text_nowrap(clay, card.name, FONT_SANS_BOLD, t.font_md, t.text_primary);
            });
            ui_chip(clay, ctx, card.cost, Tone::Amber, ChipStyle::Subtle);
        });

        // Telemetry rail: Hit (Sky), Damage (Rose), Range · Targets (Neutral)
        let mut stats = Declaration::new();
        stats
            .layout()
            .width(grow!())
            .padding(Padding::new(t.space_sm, t.space_sm, t.space_xs, t.space_xs))
            .child_gap(t.space_md)
            .direction(LayoutDirection::LeftToRight)
            .end()
            .corner_radius()
            .all(t.radius_xs)
            .end()
            .background_color(t.bg_elevated);
        clay.with(&stats, |clay| {
            ui_col(clay, t.space_3xs, |clay| {
                ui_text_nowrap(clay, "Trafienie", FONT_SANS, t.font_xs, t.text_muted);
                ui_text_nowrap(
                    clay,
                    card.hit,
                    FONT_MONO,
                    t.font_sm,
                    if card.hit == "—" {
                        t.text_muted
                    } else {
                        t.palette(Tone::Sky).text
                    },
                );
            });
            ui_col(clay, t.space_3xs, |clay| {
                ui_text_nowrap(clay, "Obrażenia", FONT_SANS, t.font_xs, t.text_muted);
                ui_text_nowrap(
                    clay,
                    card.dmg,
                    FONT_MONO,
                    t.font_sm,
                    if card.dmg == "—" {
                        t.text_muted
                    } else {
                        t.palette(Tone::Rose).text
                    },
                );
            });
            ui_col(clay, t.space_3xs, |clay| {
                ui_text_nowrap(clay, "Zasięg / Cele", FONT_SANS, t.font_xs, t.text_muted);
                ui_row_center(clay, t.space_2xs, |clay| {
                    ui_text_nowrap(clay, card.range, FONT_SANS, t.font_sm, t.text_secondary);
                    ui_text_nowrap(clay, "·", FONT_SANS, t.font_sm, t.text_muted);
                    ui_text_nowrap(clay, card.targets, FONT_MONO, t.font_sm, t.text_secondary);
                });
            });
        });

        // Rule bullets (crisp white)
        if !card.bullets.is_empty() {
            ui_col(clay, t.space_2xs, |clay| {
                for bullet in card.bullets {
                    ui_text(clay, bullet.as_str(), FONT_SANS, t.font_sm, t.text_primary);
                }
            });
        }

        // Push footer turn statement cleanly to the bottom of equal-height cards
        ui_vspacer(clay);

        // Borderless colored turn statement
        if !card.turn.is_empty() {
            ui_row_center(clay, t.space_xs, |clay| {
                ui_grow(clay, |_| {});
                render_turn_statement(clay, ctx, card.turn);
            });
        }
    });
}

/// Renders a single **Karty 2** tactical RPG action card with equal 50% width and stretched height.
pub fn render_action_card_tile<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id_prefix: &'static str,
    idx: u32,
    card: &'render FormattedActionCard,
) {
    render_action_card_view(
        clay,
        ctx,
        id_prefix,
        idx,
        &card.as_view(),
        Some(ElementMeta::new("action-card", "article")),
    );
}

/// Specification for the shared item strip header row (Shop, Inventory, Strip Showcase).
pub struct ItemStripHeaderSpec<'render> {
    pub grip_id_prefix: Option<&'static str>,
    pub icon_id_prefix: &'static str,
    pub chev_id_prefix: &'static str,
    pub index: u32,
    pub icon: IconId,
    pub item_tone: ItemTone,
    pub name: &'render str,
    pub qty_badge: Option<&'render str>,
    pub cards_count_label: Option<&'render str>,
    pub metric_text: &'render str,
    pub metric_color: Color,
    pub metric_fixed_w: Option<f32>,
    pub expanded: bool,
}

/// Renders the shared item strip header content (optional grip, category icon, title/badges,
/// optional custom trailing slot, right metric, and expand chevron).
pub fn render_item_strip_header_with_trailing<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    spec: &ItemStripHeaderSpec<'render>,
    trailing: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let t = ctx.theme;
    let shade = t.item_shade(spec.item_tone);

    if let Some(grip_prefix) = spec.grip_id_prefix {
        ui_icon(
            clay,
            ctx,
            grip_prefix,
            spec.index,
            IconId::Grip,
            t.icon_sm,
            t.text_disabled,
        );
    }

    ui_icon(
        clay,
        ctx,
        spec.icon_id_prefix,
        spec.index,
        spec.icon,
        t.icon_md,
        shade.icon_fg,
    );

    ui_grow(clay, |clay| {
        ui_row_center(clay, t.space_sm, |clay| {
            ui_text_nowrap(clay, spec.name, FONT_SANS_BOLD, t.font_sm, t.text_primary);
            if let Some(qty) = spec.qty_badge
                && !qty.is_empty()
            {
                ui_text_nowrap(clay, qty, FONT_MONO, t.font_xs, t.text_secondary);
            }
            if let Some(cards_lbl) = spec.cards_count_label
                && !cards_lbl.is_empty()
            {
                ui_text_nowrap(clay, cards_lbl, FONT_SANS, t.font_2xs, t.text_muted);
            }
        });
    });

    trailing(clay, ctx);

    if let Some(w) = spec.metric_fixed_w {
        ui_fixed_box(clay, w, LayoutAlignmentX::Right, |clay| {
            ui_text_nowrap(clay, spec.metric_text, FONT_MONO, t.font_xs, spec.metric_color);
        });
    } else {
        ui_text_nowrap(clay, spec.metric_text, FONT_MONO, t.font_xs, spec.metric_color);
    }

    ui_icon(
        clay,
        ctx,
        spec.chev_id_prefix,
        spec.index,
        if spec.expanded {
            IconId::ChevronDown
        } else {
            IconId::ChevronRight
        },
        t.icon_sm,
        t.text_muted,
    );
}

/// Renders the shared item strip header without a custom trailing slot.
pub fn render_item_strip_header<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    spec: &ItemStripHeaderSpec<'render>,
) {
    render_item_strip_header_with_trailing(clay, ctx, spec, |_, _| {});
}

/// Pre-formatted armor fragment stats for the compact Variant B Grid armor table.
pub struct FormattedArmorStats {
    pub tier_label: &'static str,
    pub tier_tone: Tone,
    pub hp: String,
    pub reduction: String,
    pub def_pen: String,
    pub has_def_pen: bool,
    pub ap_pen: String,
    pub has_ap_pen: bool,
    pub stam_pen: String,
    pub has_stam_pen: bool,
    pub move_pen: String,
    pub has_move_pen: bool,
}

impl FormattedArmorStats {
    pub fn from_tier_and_stats(tier: ArmorTier, s: ArmorTierStats) -> Self {
        let tier_tone = match tier {
            ArmorTier::Leather => Tone::Amber,
            ArmorTier::HalfPlate => Tone::Emerald,
            ArmorTier::Plate => Tone::Primary,
            ArmorTier::Steel => Tone::Purple,
        };
        let fmt_pen = |v: f64| -> (String, bool) {
            if v.abs() < 1e-6 {
                ("0".to_string(), false)
            } else {
                (format!("-{}", format_compact_f64(v)), true)
            }
        };
        let (def_pen, has_def_pen) = fmt_pen(s.defense_penalty);
        let (ap_pen, has_ap_pen) = fmt_pen(s.ap_penalty);
        let (stam_pen, has_stam_pen) = fmt_pen(s.stamina_penalty);
        let (move_pen, has_move_pen) = fmt_pen(s.movement_penalty);
        Self {
            tier_label: tier.display_name(),
            tier_tone,
            hp: format!("+{}", s.hp_per_fragment),
            reduction: s.reduction_per_fragment.to_string(),
            def_pen,
            has_def_pen,
            ap_pen,
            has_ap_pen,
            stam_pen,
            has_stam_pen,
            move_pen,
            has_move_pen,
        }
    }
}

/// Renders a compact Variant B (`Grid`) stats table for an armor fragment (shared by Inventory & Shop).
pub fn render_armor_stats_table<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    table_id: &'static str,
    stats: &'render FormattedArmorStats,
) {
    let cols = [
        DataColumn::new("TYP", fixed!(110.0)).align(ColumnAlign::Center),
        DataColumn::new("HP", grow!()).align(ColumnAlign::Center),
        DataColumn::new("REDUKCJA", grow!()).align(ColumnAlign::Center),
        DataColumn::new("OBRONA", grow!()).align(ColumnAlign::Center),
        DataColumn::new("PA", grow!()).align(ColumnAlign::Center),
        DataColumn::new("WYTRW.", grow!()).align(ColumnAlign::Center),
        DataColumn::new("RUCH", grow!()).align(ColumnAlign::Center),
    ];
    let cells = [
        DataCell::badge(stats.tier_label, stats.tier_tone),
        DataCell::mono(stats.hp.as_str(), Some(Tone::Sky)),
        DataCell::mono(stats.reduction.as_str(), Some(Tone::Emerald)),
        DataCell::mono(
            stats.def_pen.as_str(),
            if stats.has_def_pen {
                Some(Tone::Rose)
            } else {
                None
            },
        ),
        DataCell::mono(
            stats.ap_pen.as_str(),
            if stats.has_ap_pen {
                Some(Tone::Rose)
            } else {
                None
            },
        ),
        DataCell::mono(
            stats.stam_pen.as_str(),
            if stats.has_stam_pen {
                Some(Tone::Rose)
            } else {
                None
            },
        ),
        DataCell::mono(
            stats.move_pen.as_str(),
            if stats.has_move_pen {
                Some(Tone::Rose)
            } else {
                None
            },
        ),
    ];
    let rows = [DataRow::new(&cells)];
    let cfg = DataTableConfig {
        style: TableStyle::Grid,
        density: TableDensity::Compact,
        meta: Some(ElementMeta::new("armor-stats-table", "table")),
        ..DataTableConfig::new(table_id, &cols, &rows)
    };
    let _ = ui_data_table(clay, ctx, &cfg, None);
}

/// Renders a 2-column grid of **Karty 2** tactical RPG action cards with uniform 50/50 widths
/// and matched row heights.
pub fn render_action_card_grid<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id_prefix: &'static str,
    id_base: u32,
    cards: &'render [FormattedActionCard],
) {
    let t = ctx.theme;
    for pair_idx in (0..cards.len()).step_by(2) {
        ui_row(clay, t.space_sm, |clay| {
            render_action_card_tile(
                clay,
                ctx,
                id_prefix,
                id_base + pair_idx as u32 + 1,
                &cards[pair_idx],
            );
            if pair_idx + 1 < cards.len() {
                render_action_card_tile(
                    clay,
                    ctx,
                    id_prefix,
                    id_base + pair_idx as u32 + 2,
                    &cards[pair_idx + 1],
                );
            } else {
                let mut empty_slot = Declaration::new();
                empty_slot.layout().width(Sizing::Percent(0.5)).end();
                clay.with(&empty_slot, |_| {});
            }
        });
    }
}
