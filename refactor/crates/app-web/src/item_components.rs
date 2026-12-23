use clay_layout::{
    ClayLayoutScope, Color, Declaration, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
};
use game_core::{ActionCard, ItemCategory};
use ui_kit::{
    context::{ElementMeta, UiContext},
    display::{ChipStyle, ui_chip},
    icons::IconId,
    layout::{ui_col, ui_grow, ui_row, ui_row_center, ui_text, ui_text_nowrap},
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, ItemTone, Theme, Tone},
};

const HEAVY_MELEE_SPACE_THRESHOLD: f64 = 15.0;
const CARD_BADGE_W: f32 = 34.0;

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
        let cost = format!("{} PA", format_compact_cost(act.action_cost));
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
}

fn format_compact_cost(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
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

/// Renders a single **Karty 2** tactical RPG action card with equal 50% width and stretched height.
pub fn render_action_card_tile<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id_prefix: &'static str,
    idx: u32,
    card: &'render FormattedActionCard,
) {
    let t = ctx.theme;
    let tile_id = clay.id_index(id_prefix, idx);
    ctx.register_meta(tile_id, Some(ElementMeta::new("action-card", "article")));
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
            render_tiered_card_num_pill(clay, ctx, card.card_value, card.card_num.as_str());
            ui_grow(clay, |clay| {
                ui_text_nowrap(
                    clay,
                    card.name.as_str(),
                    FONT_SANS_BOLD,
                    t.font_md,
                    t.text_primary,
                );
            });
            ui_chip(clay, ctx, card.cost.as_str(), Tone::Amber, ChipStyle::Subtle);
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
                    card.hit.as_str(),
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
                    card.dmg.as_str(),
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
                    ui_text_nowrap(
                        clay,
                        card.range.as_str(),
                        FONT_SANS,
                        t.font_sm,
                        t.text_secondary,
                    );
                    ui_text_nowrap(clay, "·", FONT_SANS, t.font_sm, t.text_muted);
                    ui_text_nowrap(
                        clay,
                        card.targets.as_str(),
                        FONT_MONO,
                        t.font_sm,
                        t.text_secondary,
                    );
                });
            });
        });

        // Rule bullets (crisp white)
        if !card.bullets.is_empty() {
            ui_col(clay, t.space_2xs, |clay| {
                for bullet in &card.bullets {
                    ui_text(clay, bullet.as_str(), FONT_SANS, t.font_sm, t.text_primary);
                }
            });
        }

        // Push footer turn statement cleanly to the bottom of equal-height cards
        let mut vspacer = Declaration::new();
        vspacer.layout().height(grow!()).end();
        clay.with(&vspacer, |_| {});

        // Borderless colored turn statement
        if !card.turn.is_empty() {
            ui_row_center(clay, t.space_xs, |clay| {
                ui_grow(clay, |_| {});
                render_turn_statement(clay, ctx, card.turn.as_str());
            });
        }
    });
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
