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

/// Centralized design system tokens for `ui-kit`.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub bg_canvas: Color,
    pub bg_panel: Color,
    pub bg_elevated: Color,
    pub bg_sunken: Color,
    pub bg_backdrop: Color,

    pub border_subtle: Color,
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
    pub modal_z: i16,
    pub toast_w: f32,
    pub toast_z: i16,
    pub toast_gap: u16,

    pub divider_h: f32,
    pub tab_indicator_h: f32,
    pub badge_pad_x: u16,
    pub badge_pad_y: u16,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            bg_canvas: Color::rgba(9.0, 13.0, 22.0, 255.0),
            bg_panel: Color::rgba(15.0, 23.0, 42.0, 255.0),
            bg_elevated: Color::rgba(30.0, 41.0, 59.0, 255.0),
            bg_sunken: Color::rgba(2.0, 6.0, 23.0, 255.0),
            bg_backdrop: Color::rgba(2.0, 6.0, 23.0, 210.0),

            border_subtle: Color::rgba(30.0, 41.0, 59.0, 255.0),
            border_strong: Color::rgba(51.0, 65.0, 85.0, 255.0),
            border_focus: Color::rgba(245.0, 158.0, 11.0, 255.0),

            text_primary: Color::rgba(241.0, 245.0, 249.0, 255.0),
            text_secondary: Color::rgba(203.0, 213.0, 225.0, 255.0),
            text_muted: Color::rgba(148.0, 163.0, 184.0, 255.0),
            text_disabled: Color::rgba(130.0, 144.0, 165.0, 255.0),
            white: Color::rgba(255.0, 255.0, 255.0, 255.0),

            scrollbar_track: Color::rgba(15.0, 23.0, 42.0, 255.0),
            scrollbar_thumb: Color::rgba(71.0, 85.0, 105.0, 255.0),
            row_hover: Color::rgba(30.0, 41.0, 59.0, 210.0),
            row_stripe: Color::rgba(15.0, 23.0, 42.0, 120.0),
            hit_target: Color::rgba(0.0, 0.0, 0.0, 0.01),

            space_3xs: 2,
            space_2xs: 4,
            space_xs: 6,
            space_sm: 8,
            space_md: 12,
            space_lg: 16,
            space_xl: 24,
            space_2xl: 32,

            radius_xs: 4.0,
            radius_sm: 8.0,
            radius_md: 12.0,
            radius_lg: 16.0,
            radius_pill: 999.0,

            border_thin: 1,
            border_thick: 2,

            font_2xs: 11,
            font_xs: 12,
            font_sm: 14,
            font_md: 16,
            font_lg: 20,
            font_xl: 26,
            font_2xl: 32,
            line_height_mult: 1.3,

            btn_pad_sm_x: 10,
            btn_pad_sm_y: 6,
            btn_pad_md_x: 16,
            btn_pad_md_y: 8,
            btn_pad_lg_x: 20,
            btn_pad_lg_y: 12,

            input_height: 36.0,
            input_pad_x: 12,
            input_pad_y: 8,
            textarea_pad: 10,
            icon_btn_sm: 22.0,
            slider_h: 20.0,

            checkbox_size: 20.0,
            checkbox_inner_pad: 4,
            radio_size: 20.0,
            radio_dot_size: 10.0,
            toggle_w: 42.0,
            toggle_h: 24.0,
            toggle_knob: 18.0,
            toggle_pad: 3,

            stepper_btn_sm: 28.0,
            stepper_btn_md: 34.0,
            stepper_val_min_w: 48.0,
            select_menu_z: 60,
            select_max_h: 240.0,

            progress_h_sm: 6.0,
            progress_h_md: 10.0,
            progress_h_lg: 14.0,
            status_dot_size: 9.0,
            scrollbar_width: 6.0,
            scrollbar_min_thumb: 28.0,

            tooltip_width: 240.0,
            tooltip_z: 90,
            modal_min_w: 280.0,
            modal_sm_w: 440.0,
            modal_md_w: 580.0,
            modal_lg_w: 780.0,
            modal_z: 120,
            toast_w: 310.0,
            toast_z: 160,
            toast_gap: 10,

            divider_h: 1.0,
            tab_indicator_h: 2.0,
            badge_pad_x: 8,
            badge_pad_y: 3,
        }
    }
}

impl Theme {
    /// Returns the semantic color palette for a given [`Tone`].
    pub fn palette(&self, tone: Tone) -> TonePalette {
        match tone {
            Tone::Neutral => TonePalette {
                bg_subtle: Color::rgba(30.0, 41.0, 59.0, 255.0),
                fill: Color::rgba(51.0, 65.0, 85.0, 255.0),
                fill_hover: Color::rgba(71.0, 85.0, 105.0, 255.0),
                border: Color::rgba(71.0, 85.0, 105.0, 255.0),
                text: Color::rgba(203.0, 213.0, 225.0, 255.0),
                text_bright: Color::rgba(248.0, 250.0, 252.0, 255.0),
            },
            Tone::Primary => TonePalette {
                bg_subtle: Color::rgba(30.0, 27.0, 75.0, 210.0),
                fill: Color::rgba(79.0, 70.0, 229.0, 255.0),
                fill_hover: Color::rgba(99.0, 102.0, 241.0, 255.0),
                border: Color::rgba(99.0, 102.0, 241.0, 180.0),
                text: Color::rgba(165.0, 180.0, 252.0, 255.0),
                text_bright: Color::rgba(224.0, 231.0, 255.0, 255.0),
            },
            Tone::Amber => TonePalette {
                bg_subtle: Color::rgba(69.0, 26.0, 3.0, 180.0),
                fill: Color::rgba(217.0, 119.0, 6.0, 255.0),
                fill_hover: Color::rgba(245.0, 158.0, 11.0, 255.0),
                border: Color::rgba(245.0, 158.0, 11.0, 180.0),
                text: Color::rgba(252.0, 211.0, 77.0, 255.0),
                text_bright: Color::rgba(254.0, 243.0, 199.0, 255.0),
            },
            Tone::Emerald => TonePalette {
                bg_subtle: Color::rgba(6.0, 78.0, 59.0, 140.0),
                fill: Color::rgba(5.0, 150.0, 105.0, 255.0),
                fill_hover: Color::rgba(16.0, 185.0, 129.0, 255.0),
                border: Color::rgba(16.0, 185.0, 129.0, 175.0),
                text: Color::rgba(110.0, 231.0, 183.0, 255.0),
                text_bright: Color::rgba(209.0, 250.0, 229.0, 255.0),
            },
            Tone::Sky => TonePalette {
                bg_subtle: Color::rgba(12.0, 74.0, 110.0, 145.0),
                fill: Color::rgba(2.0, 132.0, 199.0, 255.0),
                fill_hover: Color::rgba(14.0, 165.0, 233.0, 255.0),
                border: Color::rgba(56.0, 189.0, 248.0, 170.0),
                text: Color::rgba(125.0, 211.0, 252.0, 255.0),
                text_bright: Color::rgba(224.0, 242.0, 254.0, 255.0),
            },
            Tone::Purple => TonePalette {
                bg_subtle: Color::rgba(59.0, 7.0, 100.0, 155.0),
                fill: Color::rgba(124.0, 58.0, 237.0, 255.0),
                fill_hover: Color::rgba(139.0, 92.0, 246.0, 255.0),
                border: Color::rgba(168.0, 85.0, 247.0, 175.0),
                text: Color::rgba(216.0, 180.0, 254.0, 255.0),
                text_bright: Color::rgba(243.0, 232.0, 255.0, 255.0),
            },
            Tone::Rose => TonePalette {
                bg_subtle: Color::rgba(76.0, 5.0, 25.0, 175.0),
                fill: Color::rgba(225.0, 29.0, 72.0, 255.0),
                fill_hover: Color::rgba(244.0, 63.0, 94.0, 255.0),
                border: Color::rgba(244.0, 63.0, 94.0, 185.0),
                text: Color::rgba(253.0, 164.0, 175.0, 255.0),
                text_bright: Color::rgba(255.0, 228.0, 230.0, 255.0),
            },
            Tone::Teal => TonePalette {
                bg_subtle: Color::rgba(19.0, 78.0, 74.0, 145.0),
                fill: Color::rgba(13.0, 148.0, 136.0, 255.0),
                fill_hover: Color::rgba(20.0, 184.0, 166.0, 255.0),
                border: Color::rgba(45.0, 212.0, 191.0, 170.0),
                text: Color::rgba(94.0, 234.0, 212.0, 255.0),
                text_bright: Color::rgba(204.0, 251.0, 241.0, 255.0),
            },
            Tone::Orange => TonePalette {
                bg_subtle: Color::rgba(67.0, 20.0, 7.0, 165.0),
                fill: Color::rgba(234.0, 88.0, 12.0, 255.0),
                fill_hover: Color::rgba(249.0, 115.0, 22.0, 255.0),
                border: Color::rgba(249.0, 115.0, 22.0, 170.0),
                text: Color::rgba(253.0, 186.0, 116.0, 255.0),
                text_bright: Color::rgba(255.0, 237.0, 213.0, 255.0),
            },
            Tone::Pink => TonePalette {
                bg_subtle: Color::rgba(80.0, 7.0, 36.0, 165.0),
                fill: Color::rgba(219.0, 39.0, 119.0, 255.0),
                fill_hover: Color::rgba(236.0, 72.0, 153.0, 255.0),
                border: Color::rgba(244.0, 114.0, 182.0, 170.0),
                text: Color::rgba(249.0, 168.0, 212.0, 255.0),
                text_bright: Color::rgba(252.0, 231.0, 243.0, 255.0),
            },
        }
    }
}
