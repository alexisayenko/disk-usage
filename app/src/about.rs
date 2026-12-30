//! The About window. The address is text to copy: nothing here opens a browser.

use eframe::egui;

const URL: &str = "https://github.com/alexisayenko/disk-usage";

const FACTS: [(&str, &str); 5] = [
    ("Author", "Alex Isayenko"),
    ("License", "MIT. Copyright (c) 2026 Alex Isayenko."),
    ("Made with", "Rust and egui"),
    ("Credit", "Built with Claude (Anthropic)"),
    ("Themes", "One Dark (dark), Nord Snow Storm (light)"),
];

const DISCLAIMER: &str = "Provided \"as is\", without warranty of any kind. The author accepts no \
    liability for any damage or data loss. This software was written by AI and may contain errors.";

/// Shows the window and returns whether to close it: "Close", Esc or a click outside.
pub fn show(ctx: &egui::Context, icon: &egui::TextureHandle) -> bool {
    let modal = egui::Modal::new(egui::Id::new("about")).show(ctx, |ui| {
        ui.set_width(420.0);
        let mut close = false;
        ui.vertical_centered(|ui| {
            ui.add(egui::Image::new((icon.id(), egui::vec2(48.0, 48.0))));
            ui.heading("Disk Usage");
            ui.label(concat!("Version ", env!("CARGO_PKG_VERSION")));
            ui.label("Shows which folders and files take up disk space.");
        });
        ui.separator();
        ui.label(
            "Read-only: it never creates, changes, moves or deletes what it shows. The one file \
             it writes is its own list of usual suspects, when you add or remove an entry.",
        );
        ui.separator();
        egui::Grid::new("facts").num_columns(2).show(ui, |ui| {
            for (name, value) in FACTS {
                ui.label(name);
                ui.add(egui::Label::new(value).wrap());
                ui.end_row();
            }
        });
        ui.separator();
        ui.label(DISCLAIMER);
        ui.separator();
        ui.add(egui::Label::new(URL).selectable(true));
        ui.horizontal(|ui| {
            if ui
                .button("Copy")
                .on_hover_text("Copy the address")
                .clicked()
            {
                ui.ctx().copy_text(URL.to_owned());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                close = ui.button("Close").clicked();
            });
        });
        close
    });
    modal.inner || modal.should_close()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_version_address_and_terms() {
        assert!(!env!("CARGO_PKG_VERSION").is_empty());
        assert_eq!(URL, "https://github.com/alexisayenko/disk-usage");
        let fact = |name| FACTS.iter().find(|fact| fact.0 == name).unwrap().1;
        assert_eq!(fact("Author"), "Alex Isayenko");
        assert!(include_str!("../../LICENSE").contains(fact("Author")));
        assert!(fact("License").starts_with("MIT."));
        assert!(include_str!("../../LICENSE").starts_with("MIT License"));
        assert!(fact("Credit").contains("Claude"));
        assert!(fact("Themes").contains("One Dark"));
        assert!(fact("Themes").contains("Nord Snow Storm"));
        assert!(DISCLAIMER.contains("\"as is\", without warranty of any kind."));
        assert!(DISCLAIMER.contains("no liability for any damage or data loss."));
        assert!(DISCLAIMER.ends_with("written by AI and may contain errors."));
    }
}
