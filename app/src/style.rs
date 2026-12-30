//! Text sizes, spacing and input behaviour.

use eframe::egui::{self, scroll_area, FontFamily, FontId, TextStyle};

pub fn apply(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        for (text, size) in [
            (TextStyle::Heading, 16.0),
            (TextStyle::Body, 14.0),
            (TextStyle::Button, 14.0),
            (TextStyle::Small, 12.0),
        ] {
            style
                .text_styles
                .insert(text, FontId::new(size, FontFamily::Proportional));
        }
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(12.0, 4.0);
        style.spacing.interact_size.y = 28.0;
        style.spacing.scroll = egui::style::ScrollStyle::solid();
        style.spacing.scroll.fade.strength = 0.0;
        style.interaction.resize_grab_radius_side = 5.0;
        style.animation_time = 1.0 / 12.0;
    });
    ctx.options_mut(|options| {
        // The title bar follows the system, whatever the theme of the window.
        options.sync_window_theme = false;
        // Cmd+Q is the way to quit on macOS; elsewhere Ctrl+Q would end a scan by accident.
        if !cfg!(target_os = "macos") {
            options.quit_shortcuts.clear();
        }
    });
}

/// A vertical scroll area whose contents can also be dragged with the mouse.
pub fn scroll_area() -> egui::ScrollArea {
    egui::ScrollArea::vertical().scroll_source(scroll_area::ScrollSource::ALL)
}
