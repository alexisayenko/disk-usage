//! The two colour themes, from the published values of Atom's One Dark and of Nord (Snow Storm
//! backgrounds with Polar Night text). Some text shades are adjusted to stay readable.

use eframe::egui::{self, epaint::FontColorTransferFunction, Color32, Stroke, Theme};

pub struct Palette {
    /// Background of the tree.
    pub background: Color32,
    /// Toolbar, side panel, status bar and windows.
    pub chrome: Color32,
    pub field: Color32,
    pub stripe: Color32,
    pub hover: Color32,
    /// The row under the pointer in a menu.
    pub menu_hover: Color32,
    pub selected: Color32,
    pub button: Color32,
    /// "Scan all", which has an outline in the accent colour, and under the pointer.
    pub secondary: Color32,
    pub secondary_hover: Color32,
    pub track: Color32,
    pub border: Color32,
    pub text: Color32,
    pub strong: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub primary: Color32,
    pub on_primary: Color32,
    pub green: Color32,
    pub red: Color32,
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

pub const DARK: Palette = Palette {
    background: hex(0x282c34),
    chrome: hex(0x21252b),
    field: hex(0x1d2025),
    stripe: hex(0x2b3038),
    hover: hex(0x323842),
    menu_hover: hex(0x353b45),
    selected: hex(0x3e4451),
    button: hex(0x353b45),
    secondary: hex(0x2d3e4e),
    secondary_hover: hex(0x36526b),
    track: hex(0x1d2025),
    border: hex(0x3b4048),
    text: hex(0xabb2bf),
    strong: hex(0xd7dae0),
    muted: hex(0x8f97a6),
    accent: hex(0x61afef),
    primary: hex(0x61afef),
    on_primary: hex(0x21252b),
    green: hex(0x98c379),
    red: hex(0xe06c75),
};

pub const LIGHT: Palette = Palette {
    background: hex(0xeceff4),
    chrome: hex(0xe5e9f0),
    field: hex(0xf8f9fb),
    stripe: hex(0xe7ebf1),
    hover: hex(0xdfe4ed),
    menu_hover: hex(0xd3dce9),
    selected: hex(0xc6d4e6),
    button: hex(0xd8dee9),
    secondary: hex(0xf0f4fa),
    secondary_hover: hex(0xd3dfee),
    track: hex(0xd3dae6),
    border: hex(0xc9d1de),
    text: hex(0x3b4252),
    strong: hex(0x2e3440),
    muted: hex(0x4c566a),
    accent: hex(0x5e81ac),
    primary: hex(0x4c6c96),
    on_primary: hex(0xffffff),
    green: hex(0x456f2e),
    red: hex(0xa5414c),
};

pub fn of(visuals: &egui::Visuals) -> &'static Palette {
    if visuals.dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

fn visuals(mut visuals: egui::Visuals, p: &Palette) -> egui::Visuals {
    // Letters keep their shape at every size, and the same strength in both themes.
    visuals.text_options.font_hinting = false;
    visuals.text_options.color_transfer_function = FontColorTransferFunction::Gamma(0.55);
    visuals.menu_corner_radius = egui::CornerRadius::same(8);
    visuals.popup_shadow = egui::Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(if visuals.dark_mode { 80 } else { 28 }),
    };
    visuals.panel_fill = p.background;
    visuals.window_fill = p.chrome;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border);
    visuals.extreme_bg_color = p.field;
    visuals.faint_bg_color = p.stripe;
    visuals.hyperlink_color = p.accent;
    visuals.error_fg_color = p.red;
    visuals.selection.bg_fill = p.selected;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.strong);
    let widgets = &mut visuals.widgets;
    for (widget, fill, text) in [
        (&mut widgets.noninteractive, p.background, p.text),
        (&mut widgets.inactive, p.button, p.strong),
        (&mut widgets.hovered, p.selected, p.strong),
        (&mut widgets.active, p.selected, p.strong),
        (&mut widgets.open, p.button, p.strong),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.fg_stroke.color = text;
        widget.bg_stroke.color = p.border;
        widget.corner_radius = egui::CornerRadius::same(5);
    }
    visuals
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_visuals_of(Theme::Dark, visuals(egui::Visuals::dark(), &DARK));
    ctx.set_visuals_of(Theme::Light, visuals(egui::Visuals::light(), &LIGHT));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The WCAG contrast ratio of two opaque colours.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let luminance = |c: Color32| {
            let c = egui::Rgba::from(c);
            0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn text_is_readable_and_stripes_are_subtle() {
        for p in [&DARK, &LIGHT] {
            for background in [p.background, p.chrome, p.stripe] {
                for text in [p.text, p.strong, p.muted, p.green] {
                    assert!(contrast(text, background) >= 4.5);
                }
            }
            assert!(contrast(p.strong, p.menu_hover) >= 4.5);
            for fill in [p.secondary, p.secondary_hover] {
                assert!(contrast(p.strong, fill) >= 4.5);
            }
            assert!(contrast(p.accent, p.chrome) >= 3.0);
            assert!(contrast(p.stripe, p.background) < 1.1);
            assert!(contrast(p.on_primary, p.primary) >= 4.5);
        }
    }
}
