//! Text sizes, spacing and the window icon.

use eframe::egui::{self, FontFamily, FontId, TextStyle};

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
    });
}

const ICON: usize = 64;

/// A blue rounded square holding three bars of falling length, drawn here so that no file is read.
pub fn icon() -> egui::IconData {
    let blue = [34, 98, 186, 255];
    let white = [255, 255, 255, 255];
    let rgba = (0..ICON * ICON)
        .flat_map(|i| {
            let (x, y) = (i % ICON, i / ICON);
            // Distance into the rounded corners, whose radius is 12.
            let dx = 12usize.saturating_sub(x.min(ICON - 1 - x));
            let dy = 12usize.saturating_sub(y.min(ICON - 1 - y));
            let bar = [(14..23, 52), (28..37, 40), (42..51, 27)]
                .iter()
                .any(|(rows, end)| rows.contains(&y) && (12..*end).contains(&x));
            if dx * dx + dy * dy > 144 {
                [0; 4]
            } else if bar {
                white
            } else {
                blue
            }
        })
        .collect();
    egui::IconData {
        rgba,
        width: ICON as u32,
        height: ICON as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_is_square_with_clear_corners() {
        let icon = icon();
        assert_eq!(icon.rgba.len(), ICON * ICON * 4);
        assert_eq!(icon.rgba[3], 0);
        assert_eq!(icon.rgba[(ICON * 32 + 2) * 4 + 3], 255);
    }
}
