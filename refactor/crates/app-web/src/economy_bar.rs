use clay_layout::{
    ClayLayoutScope, Declaration, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding},
};
use game_core::{CoinType, GameCommand, GameEngine};
use ui_kit::{
    context::{ElementMeta, UiContext},
    inputs::{StepperAction, StepperConfig, StepperSize, ui_stepper},
    layout::{CardConfig, SectionHeaderConfig, ui_card, ui_row_center, ui_section_header, ui_text, ui_text_nowrap},
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, Tone},
};

pub const FIELD_ECO_GOLD: &str = "eco-gold";
pub const FIELD_ECO_SILVER: &str = "eco-silver";
pub const FIELD_ECO_COPPER: &str = "eco-copper";

/// Compact non-interactive pill tag safe to call repeatedly inside loops (no static ID collision).
pub fn render_tag_pill<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    label: &'render str,
    tone: Tone,
) {
    let t = ctx.theme;
    let pal = t.palette(tone);
    let mut decl = Declaration::new();
    decl.layout()
        .padding(Padding::new(
            t.badge_pad_x,
            t.badge_pad_x,
            t.badge_pad_y,
            t.badge_pad_y,
        ))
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
    clay.with(&decl, |clay| {
        ui_text_nowrap(clay, label, FONT_SANS_BOLD, t.font_2xs, pal.text_bright);
    });
}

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
    tone: Tone,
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
        tone: Tone::Amber,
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
        tone: Tone::Sky,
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
        tone: Tone::Orange,
        card_id: "eco-card-copper",
        stepper_id: FIELD_ECO_COPPER,
        dec_id: "eco-copper-dec",
        val_id: "eco-copper-val",
        inc_id: "eco-copper-inc",
    },
];

/// Shared `Finanse` bar displayed at the top of both `Przedmioty` and `Sklep`.
pub fn render_economy_bar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    engine: &'render GameEngine,
    strings: &'render EconomyBarStrings,
    commands_out: &mut Vec<GameCommand>,
) {
    let t = ctx.theme;
    let values = [
        strings.gold.as_str(),
        strings.silver.as_str(),
        strings.copper.as_str(),
    ];

    ui_card(
        clay,
        ctx,
        &CardConfig {
            meta: Some(ElementMeta::new("economy-bar", "region")),
            ..CardConfig::new("economy-bar-el")
        },
        |clay, ctx| {
            ui_section_header(
                clay,
                ctx,
                &SectionHeaderConfig {
                    id: "eco-hdr",
                    title: "FINANSE",
                    subtitle: Some("Płatności w dokładnych nominałach (bez automatycznej wymiany)"),
                    badge: Some(("1 Au = 10 Ag = 100 Cu", Tone::Neutral)),
                    tone: Some(Tone::Amber),
                },
            );

            ui_row_center(clay, t.space_md, |clay| {
                for (idx, meta) in COIN_SLOTS.iter().enumerate() {
                    let pal = t.palette(meta.tone);
                    let mut tile = Declaration::new();
                    tile.id(clay.id(meta.card_id))
                        .layout()
                        .width(grow!())
                        .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
                        .child_gap(t.space_xs)
                        .child_alignment(Alignment::new(
                            LayoutAlignmentX::Center,
                            LayoutAlignmentY::Center,
                        ))
                        .direction(LayoutDirection::TopToBottom)
                        .end()
                        .border()
                        .color(pal.border)
                        .all_directions(t.border_thin)
                        .end()
                        .background_color(pal.bg_subtle);

                    let current = engine.wallet.get(meta.coin);
                    let val_text = values[idx];

                    clay.with(&tile, |clay| {
                        ui_row_center(clay, t.space_xs, |clay| {
                            ui_text_nowrap(clay, meta.label, FONT_SANS_BOLD, t.font_xs, pal.text);
                            ui_text_nowrap(clay, meta.symbol, FONT_MONO, t.font_2xs, t.text_muted);
                        });

                        let act = ui_stepper(
                            clay,
                            ctx,
                            &StepperConfig {
                                id: meta.stepper_id,
                                value_text: val_text,
                                editable: true,
                                can_decrement: current > 0,
                                can_increment: current < u32::MAX,
                                disabled: false,
                                size: StepperSize::Md,
                                tone: meta.tone,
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
                    });
                }
            });

            ui_text(
                clay,
                "Waga monet w Plecaku: 0.005/Au · 0.004/Ag · 0.01/Cu",
                FONT_SANS,
                t.font_2xs,
                t.text_muted,
            );
        },
    );
}
