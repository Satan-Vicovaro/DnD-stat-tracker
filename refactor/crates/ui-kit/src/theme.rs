use clay_layout::Color;

/// UI sans-serif regular font ID (shared with JS text measurement & CSS).
pub const FONT_SANS: u16 = 0;
/// UI sans-serif bold font ID (shared with JS text measurement & CSS).
pub const FONT_SANS_BOLD: u16 = 1;
/// Monospace bold font ID for numbers, badges, and tables.
pub const FONT_MONO: u16 = 2;

/// Semantic color tone used consistently across widgets and application panels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Primary,
    Amber,
    Emerald,
    Sky,
    Purple,
    Rose,
    Teal,
    Orange,
    Pink,
}

/// Resolved RGBA colors for a given [`Tone`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TonePalette {
    pub bg_subtle: Color,
    pub fill: Color,
    pub fill_hover: Color,
    pub border: Color,
    pub text: Color,
    pub text_bright: Color,
}

/// Centralized design system tokens for `ui-kit` (Mono Blade & Cobalt, 0px corners).
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub bg_canvas: Color,
    pub bg_panel: Color,
    pub bg_elevated: Color,
    pub bg_sunken: Color,
    pub bg_input: Color,
    pub bg_backdrop: Color,

    pub border_subtle: Color,
    pub border_input: Color,
    pub border_strong: Color,
    pub border_focus: Color,

    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub text_disabled: Color,
    pub white: Color,

    pub scrollbar_track: Color,
    pub scrollbar_thumb: Color,
    pub row_hover: Color,
    pub row_stripe: Color,
    pub hit_target: Color,

    pub space_3xs: u16,
    pub space_2xs: u16,
    pub space_xs: u16,
    pub space_sm: u16,
    pub space_md: u16,
    pub space_lg: u16,
    pub space_xl: u16,
    pub space_2xl: u16,

    pub radius_xs: f32,
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
    pub radius_pill: f32,

    pub border_thin: u16,
    pub border_thick: u16,

    pub font_2xs: u16,
    pub font_xs: u16,
    pub font_sm: u16,
    pub font_md: u16,
    pub font_lg: u16,
    pub font_xl: u16,
    pub font_2xl: u16,
    pub line_height_mult: f32,

    pub btn_pad_sm_x: u16,
    pub btn_pad_sm_y: u16,
    pub btn_pad_md_x: u16,
    pub btn_pad_md_y: u16,
    pub btn_pad_lg_x: u16,
    pub btn_pad_lg_y: u16,

    pub input_height: f32,
    pub input_pad_x: u16,
    pub input_pad_y: u16,
    pub textarea_pad: u16,
    pub icon_btn_sm: f32,
    pub slider_h: f32,
    pub slider_knob_w: f32,

    pub checkbox_size: f32,
    pub checkbox_inner_pad: u16,
    pub radio_size: f32,
    pub radio_dot_size: f32,
    pub toggle_w: f32,
    pub toggle_h: f32,
    pub toggle_knob: f32,
    pub toggle_pad: u16,

    pub stepper_btn_sm: f32,
    pub stepper_btn_md: f32,
    pub stepper_val_min_w: f32,
    pub select_menu_z: i16,
    pub modal_select_z: i16,
    pub select_max_h: f32,

    pub progress_h_sm: f32,
    pub progress_h_md: f32,
    pub progress_h_lg: f32,
    pub status_dot_size: f32,
    pub scrollbar_width: f32,
    pub scrollbar_min_thumb: f32,

    pub tooltip_width: f32,
    pub tooltip_z: i16,
    pub modal_min_w: f32,
    pub modal_sm_w: f32,
    pub modal_md_w: f32,
    pub modal_lg_w: f32,
    pub modal_xl_w: f32,
    pub modal_z: i16,
    pub toast_w: f32,
    pub toast_z: i16,
    pub toast_gap: u16,
    pub dock_panel_z: i16,
    pub roll_dock_w: f32,
    pub roll_dock_max_h: f32,
    pub roll_panel_chrome_h: f32,
    pub die_token_size: f32,
    pub roll_total_min_w: f32,

    pub divider_h: f32,
    pub vdivider_h: f32,
    pub tab_indicator_h: f32,
    pub badge_pad_x: u16,
    pub badge_pad_y: u16,
    pub pip_w: f32,
    pub pip_h: f32,
    pub pip_gap: u16,
    pub emblem_sm: f32,
    pub emblem_md: f32,
    pub icon_sm: f32,
    pub icon_md: f32,
    pub strip_row_h: f32,
    pub wide_layout_threshold: f32,
    pub centered_content_frac: f32,
    pub compact_page_max_w: f32,
    pub toolbar_control_h: f32,
    pub inline_action_h: f32,
    pub inline_action_pad_x: u16,

    pub coin_panel_bg: Color,
    pub coin_card_bg: Color,
    pub coin_card_border: Color,
    pub coin_input_bg: Color,
    pub coin_input_border: Color,
    pub coin_input_max_w: f32,
    pub coin_input_h: f32,
    pub coin_btn_bg: Color,
    pub coin_btn_hover: Color,
    pub coin_btn_border: Color,
    pub coin_medallion_size: f32,
    pub coin_btn_size: f32,
    pub coin_accent_w: u16,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            bg_canvas: Color::rgba(0.0, 0.0, 0.0, 255.0),
            bg_panel: Color::rgba(11.0, 11.0, 12.0, 255.0),
            bg_elevated: Color::rgba(22.0, 22.0, 24.0, 255.0),
            bg_sunken: Color::rgba(5.0, 5.0, 6.0, 255.0),
            bg_input: Color::rgba(20.0, 21.0, 26.0, 255.0),
            bg_backdrop: Color::rgba(0.0, 0.0, 0.0, 224.0),

            border_subtle: Color::rgba(38.0, 38.0, 42.0, 255.0),
            border_input: Color::rgba(64.0, 66.0, 76.0, 255.0),
            border_strong: Color::rgba(82.0, 82.0, 90.0, 255.0),
            border_focus: Color::rgba(59.0, 130.0, 246.0, 255.0),

            text_primary: Color::rgba(255.0, 255.0, 255.0, 255.0),
            text_secondary: Color::rgba(180.0, 180.0, 188.0, 255.0),
            text_muted: Color::rgba(122.0, 122.0, 133.0, 255.0),
            text_disabled: Color::rgba(86.0, 86.0, 94.0, 255.0),
            white: Color::rgba(255.0, 255.0, 255.0, 255.0),

            scrollbar_track: Color::rgba(11.0, 11.0, 12.0, 255.0),
            scrollbar_thumb: Color::rgba(63.0, 63.0, 70.0, 255.0),
            row_hover: Color::rgba(28.0, 28.0, 32.0, 235.0),
            row_stripe: Color::rgba(18.0, 18.0, 20.0, 180.0),
            hit_target: Color::rgba(0.0, 0.0, 0.0, 0.01),

            space_3xs: 2,
            space_2xs: 4,
            space_xs: 6,
            space_sm: 8,
            space_md: 12,
            space_lg: 16,
            space_xl: 24,
            space_2xl: 32,

            radius_xs: 3.0,
            radius_sm: 6.0,
            radius_md: 8.0,
            radius_lg: 10.0,
            radius_pill: 999.0,

            border_thin: 1,
            border_thick: 2,

            font_2xs: 13,
            font_xs: 14,
            font_sm: 16,
            font_md: 18,
            font_lg: 22,
            font_xl: 28,
            font_2xl: 36,
            line_height_mult: 1.3,

            btn_pad_sm_x: 10,
            btn_pad_sm_y: 6,
            btn_pad_md_x: 16,
            btn_pad_md_y: 8,
            btn_pad_lg_x: 20,
            btn_pad_lg_y: 12,

            input_height: 40.0,
            input_pad_x: 12,
            input_pad_y: 8,
            textarea_pad: 10,
            icon_btn_sm: 24.0,
            slider_h: 20.0,
            slider_knob_w: 8.0,

            checkbox_size: 20.0,
            checkbox_inner_pad: 4,
            radio_size: 20.0,
            radio_dot_size: 10.0,
            toggle_w: 42.0,
            toggle_h: 24.0,
            toggle_knob: 18.0,
            toggle_pad: 3,

            stepper_btn_sm: 30.0,
            stepper_btn_md: 38.0,
            stepper_val_min_w: 52.0,
            select_menu_z: 60,
            modal_select_z: 140,
            select_max_h: 240.0,

            progress_h_sm: 6.0,
            progress_h_md: 10.0,
            progress_h_lg: 14.0,
            status_dot_size: 9.0,
            scrollbar_width: 10.0,
            scrollbar_min_thumb: 28.0,

            tooltip_width: 240.0,
            tooltip_z: 90,
            modal_min_w: 280.0,
            modal_sm_w: 440.0,
            modal_md_w: 580.0,
            modal_lg_w: 780.0,
            modal_xl_w: 960.0,
            modal_z: 120,
            toast_w: 480.0,
            toast_z: 160,
            toast_gap: 10,
            dock_panel_z: 80,
            roll_dock_w: 316.0,
            roll_dock_max_h: 420.0,
            roll_panel_chrome_h: 56.0,
            die_token_size: 28.0,
            roll_total_min_w: 34.0,

            divider_h: 1.0,
            vdivider_h: 20.0,
            tab_indicator_h: 2.0,
            badge_pad_x: 8,
            badge_pad_y: 3,
            pip_w: 8.0,
            pip_h: 6.0,
            pip_gap: 3,
            emblem_sm: 28.0,
            emblem_md: 34.0,
            icon_sm: 16.0,
            icon_md: 18.0,
            strip_row_h: 46.0,
            wide_layout_threshold: 1220.0,
            centered_content_frac: 0.88,
            compact_page_max_w: 1020.0,
            toolbar_control_h: 36.0,
            inline_action_h: 28.0,
            inline_action_pad_x: 8,

            coin_panel_bg: Color::rgba(12.0, 13.0, 16.0, 255.0),
            coin_card_bg: Color::rgba(19.0, 21.0, 27.0, 255.0),
            coin_card_border: Color::rgba(42.0, 45.0, 56.0, 255.0),
            coin_input_bg: Color::rgba(12.0, 14.0, 19.0, 255.0),
            coin_input_border: Color::rgba(48.0, 53.0, 68.0, 255.0),
            coin_input_max_w: 112.0,
            coin_input_h: 32.0,
            coin_btn_bg: Color::rgba(31.0, 35.0, 46.0, 255.0),
            coin_btn_hover: Color::rgba(45.0, 50.0, 64.0, 255.0),
            coin_btn_border: Color::rgba(56.0, 61.0, 76.0, 255.0),
            coin_medallion_size: 42.0,
            coin_btn_size: 34.0,
            coin_accent_w: 3,
        }
    }
}

impl Theme {
    /// Returns the semantic color palette for a given [`Tone`].
    pub fn palette(&self, tone: Tone) -> TonePalette {
        match tone {
            Tone::Neutral => TonePalette {
                bg_subtle: Color::rgba(22.0, 22.0, 24.0, 255.0),
                fill: Color::rgba(46.0, 46.0, 51.0, 255.0),
                fill_hover: Color::rgba(64.0, 64.0, 72.0, 255.0),
                border: Color::rgba(82.0, 82.0, 90.0, 255.0),
                text: Color::rgba(200.0, 200.0, 208.0, 255.0),
                text_bright: Color::rgba(255.0, 255.0, 255.0, 255.0),
            },
            Tone::Primary => TonePalette {
                bg_subtle: Color::rgba(12.0, 26.0, 54.0, 245.0),
                fill: Color::rgba(37.0, 99.0, 235.0, 255.0),
                fill_hover: Color::rgba(59.0, 130.0, 246.0, 255.0),
                border: Color::rgba(59.0, 130.0, 246.0, 220.0),
                text: Color::rgba(126.0, 178.0, 255.0, 255.0),
                text_bright: Color::rgba(219.0, 234.0, 254.0, 255.0),
            },
            Tone::Amber => TonePalette {
                bg_subtle: Color::rgba(36.0, 26.0, 7.0, 245.0),
                fill: Color::rgba(180.0, 83.0, 9.0, 255.0),
                fill_hover: Color::rgba(217.0, 119.0, 6.0, 255.0),
                border: Color::rgba(245.0, 158.0, 11.0, 210.0),
                text: Color::rgba(252.0, 211.0, 77.0, 255.0),
                text_bright: Color::rgba(254.0, 243.0, 199.0, 255.0),
            },
            Tone::Emerald => TonePalette {
                bg_subtle: Color::rgba(8.0, 36.0, 25.0, 245.0),
                fill: Color::rgba(5.0, 122.0, 85.0, 255.0),
                fill_hover: Color::rgba(16.0, 185.0, 129.0, 255.0),
                border: Color::rgba(16.0, 185.0, 129.0, 210.0),
                text: Color::rgba(110.0, 231.0, 183.0, 255.0),
                text_bright: Color::rgba(209.0, 250.0, 229.0, 255.0),
            },
            Tone::Sky => TonePalette {
                bg_subtle: Color::rgba(10.0, 33.0, 51.0, 245.0),
                fill: Color::rgba(3.0, 105.0, 161.0, 255.0),
                fill_hover: Color::rgba(2.0, 132.0, 199.0, 255.0),
                border: Color::rgba(56.0, 189.0, 248.0, 210.0),
                text: Color::rgba(125.0, 211.0, 252.0, 255.0),
                text_bright: Color::rgba(224.0, 242.0, 254.0, 255.0),
            },
            Tone::Purple => TonePalette {
                bg_subtle: Color::rgba(29.0, 17.0, 51.0, 245.0),
                fill: Color::rgba(109.0, 40.0, 217.0, 255.0),
                fill_hover: Color::rgba(124.0, 58.0, 237.0, 255.0),
                border: Color::rgba(139.0, 92.0, 246.0, 210.0),
                text: Color::rgba(196.0, 181.0, 253.0, 255.0),
                text_bright: Color::rgba(237.0, 233.0, 254.0, 255.0),
            },
            Tone::Rose => TonePalette {
                bg_subtle: Color::rgba(43.0, 12.0, 16.0, 245.0),
                fill: Color::rgba(220.0, 38.0, 38.0, 255.0),
                fill_hover: Color::rgba(239.0, 68.0, 68.0, 255.0),
                border: Color::rgba(239.0, 68.0, 68.0, 210.0),
                text: Color::rgba(252.0, 165.0, 165.0, 255.0),
                text_bright: Color::rgba(254.0, 226.0, 226.0, 255.0),
            },
            Tone::Teal => TonePalette {
                bg_subtle: Color::rgba(8.0, 36.0, 34.0, 245.0),
                fill: Color::rgba(15.0, 118.0, 110.0, 255.0),
                fill_hover: Color::rgba(20.0, 184.0, 166.0, 255.0),
                border: Color::rgba(45.0, 212.0, 191.0, 210.0),
                text: Color::rgba(94.0, 234.0, 212.0, 255.0),
                text_bright: Color::rgba(204.0, 251.0, 241.0, 255.0),
            },
            Tone::Orange => TonePalette {
                bg_subtle: Color::rgba(41.0, 21.0, 10.0, 245.0),
                fill: Color::rgba(194.0, 65.0, 12.0, 255.0),
                fill_hover: Color::rgba(234.0, 88.0, 12.0, 255.0),
                border: Color::rgba(249.0, 115.0, 22.0, 210.0),
                text: Color::rgba(253.0, 186.0, 116.0, 255.0),
                text_bright: Color::rgba(255.0, 237.0, 213.0, 255.0),
            },
            Tone::Pink => TonePalette {
                bg_subtle: Color::rgba(43.0, 13.0, 29.0, 245.0),
                fill: Color::rgba(190.0, 24.0, 93.0, 255.0),
                fill_hover: Color::rgba(219.0, 39.0, 119.0, 255.0),
                border: Color::rgba(236.0, 72.0, 153.0, 210.0),
                text: Color::rgba(249.0, 168.0, 212.0, 255.0),
                text_bright: Color::rgba(252.0, 231.0, 243.0, 255.0),
            },
        }
    }

    /// Returns a restrained, distinct color shade for an item subcategory (`ItemTone`).
    /// Keeps equipment strips calm by applying color surgically to the item's SVG icon & frame.
    pub fn item_shade(&self, tone: ItemTone) -> ItemShade {
        match tone {
            // Weapons: 3 distinct reds (darker -> lighter) + orange for ammo
            ItemTone::MeleeHeavy => ItemShade {
                icon_fg: Color::rgba(220.0, 38.0, 38.0, 255.0),
                tile_bg: Color::rgba(36.0, 12.0, 14.0, 255.0),
                tile_border: Color::rgba(153.0, 27.0, 27.0, 180.0),
            },
            ItemTone::MeleeLight => ItemShade {
                icon_fg: Color::rgba(248.0, 113.0, 113.0, 255.0),
                tile_bg: Color::rgba(38.0, 16.0, 18.0, 255.0),
                tile_border: Color::rgba(220.0, 68.0, 68.0, 170.0),
            },
            ItemTone::Ranged => ItemShade {
                icon_fg: Color::rgba(253.0, 164.0, 175.0, 255.0),
                tile_bg: Color::rgba(38.0, 18.0, 22.0, 255.0),
                tile_border: Color::rgba(244.0, 114.0, 132.0, 165.0),
            },
            ItemTone::Ammo => ItemShade {
                icon_fg: Color::rgba(251.0, 146.0, 60.0, 255.0),
                tile_bg: Color::rgba(38.0, 20.0, 10.0, 255.0),
                tile_border: Color::rgba(234.0, 88.0, 12.0, 175.0),
            },
            // Protection: distinct blues
            ItemTone::Armor => ItemShade {
                icon_fg: Color::rgba(56.0, 189.0, 248.0, 255.0),
                tile_bg: Color::rgba(10.0, 26.0, 40.0, 255.0),
                tile_border: Color::rgba(14.0, 116.0, 164.0, 180.0),
            },
            ItemTone::Shield => ItemShade {
                icon_fg: Color::rgba(165.0, 224.0, 252.0, 255.0),
                tile_bg: Color::rgba(14.0, 30.0, 42.0, 255.0),
                tile_border: Color::rgba(96.0, 180.0, 224.0, 165.0),
            },
            // Gear: distinct teals + warm gold for repair
            ItemTone::Clothing => ItemShade {
                icon_fg: Color::rgba(94.0, 234.0, 212.0, 255.0),
                tile_bg: Color::rgba(10.0, 32.0, 30.0, 255.0),
                tile_border: Color::rgba(45.0, 180.0, 164.0, 165.0),
            },
            ItemTone::Container => ItemShade {
                icon_fg: Color::rgba(20.0, 184.0, 166.0, 255.0),
                tile_bg: Color::rgba(8.0, 28.0, 27.0, 255.0),
                tile_border: Color::rgba(15.0, 118.0, 110.0, 180.0),
            },
            ItemTone::RepairKit => ItemShade {
                icon_fg: Color::rgba(245.0, 158.0, 11.0, 255.0),
                tile_bg: Color::rgba(36.0, 24.0, 8.0, 255.0),
                tile_border: Color::rgba(180.0, 110.0, 10.0, 180.0),
            },
            // Consumables & Magic: distinct greens + violet
            ItemTone::Consumable => ItemShade {
                icon_fg: Color::rgba(52.0, 211.0, 153.0, 255.0),
                tile_bg: Color::rgba(8.0, 32.0, 22.0, 255.0),
                tile_border: Color::rgba(16.0, 150.0, 100.0, 175.0),
            },
            ItemTone::Supply => ItemShade {
                icon_fg: Color::rgba(163.0, 230.0, 53.0, 255.0),
                tile_bg: Color::rgba(22.0, 32.0, 10.0, 255.0),
                tile_border: Color::rgba(101.0, 163.0, 13.0, 170.0),
            },
            ItemTone::MagicStone => ItemShade {
                icon_fg: Color::rgba(192.0, 132.0, 252.0, 255.0),
                tile_bg: Color::rgba(26.0, 16.0, 42.0, 255.0),
                tile_border: Color::rgba(126.0, 72.0, 210.0, 175.0),
            },
            ItemTone::Misc => ItemShade {
                icon_fg: self.text_secondary,
                tile_bg: self.bg_elevated,
                tile_border: self.border_subtle,
            },
        }
    }

    /// Smooth color gradation for weapon action card values (`0..=10` and `> 10` mythic tier).
    /// Interpolates cleanly across Slate (0) → Sky (3) → Gold (6) → Orange (8) → Crimson (10) → Violet (11+).
    pub fn card_value_shade(&self, value: i32) -> ItemShade {
        fn lerp(a: f32, b: f32, t: f32) -> f32 {
            a + (b - a) * t.clamp(0.0, 1.0)
        }
        fn lerp_rgb(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
            (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t))
        }

        let v = value.max(0) as f32;
        let (r, g, b) = if v <= 3.0 {
            // 0 (Slate) -> 3 (Sky)
            lerp_rgb((156.0, 163.0, 175.0), (56.0, 189.0, 248.0), v / 3.0)
        } else if v <= 6.0 {
            // 3 (Sky) -> 6 (Amber Gold)
            lerp_rgb((56.0, 189.0, 248.0), (251.0, 191.0, 36.0), (v - 3.0) / 3.0)
        } else if v <= 8.0 {
            // 6 (Amber Gold) -> 8 (Warm Orange)
            lerp_rgb((251.0, 191.0, 36.0), (249.0, 115.0, 22.0), (v - 6.0) / 2.0)
        } else if v <= 10.0 {
            // 8 (Warm Orange) -> 10 (Crimson Rose)
            lerp_rgb((249.0, 115.0, 22.0), (244.0, 63.0, 94.0), (v - 8.0) / 2.0)
        } else {
            // > 10 (11..=20+): Mythic Royal Violet -> Luminous Fuchsia
            let t = ((v - 10.0) / 10.0).clamp(0.0, 1.0);
            lerp_rgb((192.0, 132.0, 252.0), (232.0, 121.0, 249.0), t)
        };

        ItemShade {
            icon_fg: Color::rgba(
                lerp(r, 255.0, 0.25),
                lerp(g, 255.0, 0.25),
                lerp(b, 255.0, 0.25),
                255.0,
            ),
            tile_bg: Color::rgba(r * 0.17, g * 0.17, b * 0.17, 245.0),
            tile_border: Color::rgba(r, g, b, 200.0),
        }
    }

    /// Returns refined metallic accent, label, and circular badge colors for a [`MetalTone`].
    pub fn metal_shade(&self, tone: MetalTone) -> MetalShade {
        match tone {
            MetalTone::Gold => MetalShade {
                accent: Color::rgba(224.0, 184.0, 96.0, 255.0),
                label: Color::rgba(232.0, 206.0, 146.0, 255.0),
                badge_bg: Color::rgba(40.0, 32.0, 16.0, 255.0),
                badge_border: Color::rgba(224.0, 184.0, 96.0, 160.0),
            },
            MetalTone::Silver => MetalShade {
                accent: Color::rgba(164.0, 189.0, 212.0, 255.0),
                label: Color::rgba(176.0, 192.0, 208.0, 255.0),
                badge_bg: Color::rgba(27.0, 33.0, 42.0, 255.0),
                badge_border: Color::rgba(164.0, 189.0, 212.0, 160.0),
            },
            MetalTone::Copper => MetalShade {
                accent: Color::rgba(206.0, 128.0, 82.0, 255.0),
                label: Color::rgba(204.0, 146.0, 114.0, 255.0),
                badge_bg: Color::rgba(40.0, 24.0, 17.0, 255.0),
                badge_border: Color::rgba(206.0, 128.0, 82.0, 160.0),
            },
        }
    }
}

/// Metallic visual tiers for currency badges and accent trims.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetalTone {
    Gold,
    Silver,
    Copper,
}

/// Refined metallic accent, label, and badge colors resolved by [`Theme::metal_shade`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetalShade {
    pub accent: Color,
    pub label: Color,
    pub badge_bg: Color,
    pub badge_border: Color,
}

/// Distinct item-subcategory color shades (family hue + lighter/darker subcategory variants).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemTone {
    MeleeHeavy,
    MeleeLight,
    Ranged,
    Ammo,
    Armor,
    Shield,
    Clothing,
    Container,
    RepairKit,
    Consumable,
    Supply,
    MagicStone,
    Misc,
}

/// Restrained icon & frame shade resolved by [`Theme::item_shade`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemShade {
    pub icon_fg: Color,
    pub tile_bg: Color,
    pub tile_border: Color,
}
