use clay_layout::{
    ClayLayoutScope, Declaration, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding},
};
use game_core::{CoinType, GameCommand, GameEngine};
use ui_kit::{
    context::{ElementMeta, UiContext},
    icons::{IconId, ui_icon},
    inputs::{CounterTileConfig, StepperAction, ui_counter_tile},
    layout::{ui_grow, ui_hairline, ui_row_center, ui_row_fit, ui_text_nowrap},
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, MetalTone, Theme},
};

pub const FIELD_ECO_GOLD: &str = "eco-gold";
pub const FIELD_ECO_SILVER: &str = "eco-silver";
pub const FIELD_ECO_COPPER: &str = "eco-copper";

/// Pre-formatted wallet strings rebuilt in Phase 1.
#[derive(Default)]
pub struct EconomyBarStrings {
    pub gold: String,
    pub silver: String,
    pub copper: String,
}

impl EconomyBarStrings {
    pub fn rebuild(&mut self, engine: &GameEngine) {
        self.gold = engine.wallet.gold.to_string();
        self.silver = engine.wallet.silver.to_string();
        self.copper = engine.wallet.copper.to_string();
    }
}

/// Handle native text-overlay edits on the Gold/Silver/Copper inputs.
pub fn handle_economy_text_input(engine: &mut GameEngine, field_id: &str, text: &str) -> bool {
    let coin = match field_id {
        FIELD_ECO_GOLD => CoinType::Gold,
        FIELD_ECO_SILVER => CoinType::Silver,
        FIELD_ECO_COPPER => CoinType::Copper,
        _ => return false,
    };
    if let Ok(amount) = text.trim().parse::<u32>() {
        let _ = engine.apply(GameCommand::SetCoin { coin, amount });
    }
    true
}

struct CoinSlotMeta {
    coin: CoinType,
    label: &'static str,
    symbol: &'static str,
    metal: MetalTone,
    card_id: &'static str,
    stepper_id: &'static str,
    dec_id: &'static str,
    val_id: &'static str,
    inc_id: &'static str,
}

const COIN_SLOTS: [CoinSlotMeta; 3] = [
    CoinSlotMeta {
        coin: CoinType::Gold,
        label: "ZŁOTO",
        symbol: "Au",
        metal: MetalTone::Gold,
        card_id: "eco-card-gold",
        stepper_id: FIELD_ECO_GOLD,
        dec_id: "eco-gold-dec",
        val_id: "eco-gold-val",
        inc_id: "eco-gold-inc",
    },
    CoinSlotMeta {
        coin: CoinType::Silver,
        label: "SREBRO",
        symbol: "Ag",
        metal: MetalTone::Silver,
        card_id: "eco-card-silver",
        stepper_id: FIELD_ECO_SILVER,
        dec_id: "eco-silver-dec",
        val_id: "eco-silver-val",
        inc_id: "eco-silver-inc",
    },
    CoinSlotMeta {
        coin: CoinType::Copper,
        label: "BRĄZ",
        symbol: "Cu",
        metal: MetalTone::Copper,
        card_id: "eco-card-copper",
        stepper_id: FIELD_ECO_COPPER,
        dec_id: "eco-copper-dec",
        val_id: "eco-copper-val",
        inc_id: "eco-copper-inc",
    },
];

fn align_left_center() -> Alignment {
    Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center)
}

fn align_center() -> Alignment {
    Alignment::new(LayoutAlignmentX::Center, LayoutAlignmentY::Center)
}

fn render_conversion_badge<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
) {
    let gold = t.metal_shade(MetalTone::Gold);
    let silver = t.metal_shade(MetalTone::Silver);
    let copper = t.metal_shade(MetalTone::Copper);

    let mut badge = Declaration::new();
    badge
        .layout()
        .padding(Padding::new(
            t.space_sm,
            t.space_sm,
            t.space_2xs,
            t.space_2xs,
        ))
        .child_alignment(align_center())
        .direction(LayoutDirection::LeftToRight)
        .end()
        .corner_radius()
        .all(t.radius_sm)
        .end()
        .border()
        .color(t.coin_card_border)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_sunken);

    clay.with(&badge, |clay| {
        ui_text_nowrap(clay, "1 ", FONT_MONO, t.font_2xs, t.text_primary);
        ui_text_nowrap(clay, "Au", FONT_MONO, t.font_2xs, gold.accent);
        ui_text_nowrap(clay, " = ", FONT_MONO, t.font_2xs, t.text_muted);
        ui_text_nowrap(clay, "10 ", FONT_MONO, t.font_2xs, t.text_primary);
        ui_text_nowrap(clay, "Ag", FONT_MONO, t.font_2xs, silver.accent);
        ui_text_nowrap(clay, " = ", FONT_MONO, t.font_2xs, t.text_muted);
        ui_text_nowrap(clay, "100 ", FONT_MONO, t.font_2xs, t.text_primary);
        ui_text_nowrap(clay, "Cu", FONT_MONO, t.font_2xs, copper.accent);
    });
}

fn render_weight_footer<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
) {
    ui_row_fit(clay, 0, |clay| {
        ui_text_nowrap(
            clay,
            "Waga monet w Plecaku: ",
            FONT_SANS,
            t.font_2xs,
            t.text_muted,
        );
        ui_text_nowrap(clay, "0.005", FONT_SANS_BOLD, t.font_2xs, t.text_secondary);
        ui_text_nowrap(clay, "/Au · ", FONT_SANS, t.font_2xs, t.text_muted);
        ui_text_nowrap(clay, "0.004", FONT_SANS_BOLD, t.font_2xs, t.text_secondary);
        ui_text_nowrap(clay, "/Ag · ", FONT_SANS, t.font_2xs, t.text_muted);
        ui_text_nowrap(clay, "0.01", FONT_SANS_BOLD, t.font_2xs, t.text_secondary);
        ui_text_nowrap(clay, "/Cu", FONT_SANS, t.font_2xs, t.text_muted);
    });
}

/// Shared `Finanse` bar displayed at the top of both `Przedmioty` and `Sklep`.
pub fn render_economy_bar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    engine: &'render GameEngine,
    strings: &'render EconomyBarStrings,
    commands_out: &mut Vec<GameCommand>,
) {
    let t = ctx.theme;
    let gold = t.metal_shade(MetalTone::Gold);
    let values = [
        strings.gold.as_str(),
        strings.silver.as_str(),
        strings.copper.as_str(),
    ];

    let outer_id = clay.id("economy-bar-el");
    ctx.register_meta(outer_id, Some(ElementMeta::new("economy-bar", "region")));

    let mut outer = Declaration::new();
    outer
        .id(outer_id)
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_lg)
        .end()
        .border()
        .color(t.coin_card_border)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.coin_panel_bg);

    clay.with(&outer, |clay| {
        let mut header = Declaration::new();
        header
            .id(clay.id("eco-hdr"))
            .layout()
            .width(grow!())
            .padding(Padding::new(
                t.space_lg,
                t.space_lg,
                t.space_md,
                t.space_md,
            ))
            .child_gap(t.space_sm)
            .child_alignment(align_left_center())
            .direction(LayoutDirection::LeftToRight)
            .end();

        clay.with(&header, |clay| {
            ui_grow(clay, |clay| {
                ui_row_fit(clay, t.space_sm, |clay| {
                    ui_icon(
                        clay,
                        ctx,
                        "eco-hdr-ico",
                        1,
                        IconId::Coins,
                        f32::from(t.font_lg),
                        gold.accent,
                    );
                    ui_text_nowrap(clay, "FINANSE", FONT_SANS_BOLD, t.font_md, gold.label);
                });
            });
            render_conversion_badge(clay, t);
        });

        ui_hairline(clay, ctx);

        let mut body = Declaration::new();
        body.layout()
            .width(grow!())
            .padding(Padding::new(
                t.space_lg,
                t.space_lg,
                t.space_md,
                t.space_md,
            ))
            .child_gap(t.space_md)
            .direction(LayoutDirection::TopToBottom)
            .end();

        clay.with(&body, |clay| {
            ui_row_center(clay, t.space_md, |clay| {
                for (idx, meta) in COIN_SLOTS.iter().enumerate() {
                    let current = engine.wallet.get(meta.coin);
                    let act = ui_counter_tile(
                        clay,
                        ctx,
                        &CounterTileConfig {
                            card_id: meta.card_id,
                            field_id: meta.stepper_id,
                            symbol: meta.symbol,
                            label: meta.label,
                            value_text: values[idx],
                            metal: meta.metal,
                            can_decrement: current > 0,
                            can_increment: current < u32::MAX,
                            editable: true,
                            disabled: false,
                            dec_id: meta.dec_id,
                            val_id: meta.val_id,
                            inc_id: meta.inc_id,
                            dec_meta: Some(ElementMeta::new(meta.dec_id, "button")),
                            val_meta: Some(ElementMeta::new(meta.val_id, "spinbutton")),
                            inc_meta: Some(ElementMeta::new(meta.inc_id, "button")),
                        },
                    );
                    match act {
                        StepperAction::Decrement => {
                            commands_out.push(GameCommand::ModifyCoin {
                                coin: meta.coin,
                                delta: -1,
                            });
                        }
                        StepperAction::Increment => {
                            commands_out.push(GameCommand::ModifyCoin {
                                coin: meta.coin,
                                delta: 1,
                            });
                        }
                        StepperAction::None | StepperAction::FocusInput => {}
                    }
                }
            });

            render_weight_footer(clay, t);
        });
    });
}
