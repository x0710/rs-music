use super::super::{MusicApp, Page};
use eframe::egui::{self, RichText};

pub(in crate::app) fn show(ctx: &egui::Context, app: &mut MusicApp) {
    let language = app.language();
    egui::SidePanel::left("navigation")
        .resizable(false)
        .exact_width(164.0)
        .frame(
            egui::Frame::new()
                .fill(ctx.style().visuals.window_fill)
                .inner_margin(16),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::new(egui::include_image!("../../../assets/rs-music.svg"))
                        .fit_to_exact_size(egui::vec2(28.0, 28.0)),
                );
                ui.label(RichText::new("rs-music").size(22.0).strong());
            });
            ui.add_space(20.0);
            for page in [
                Page::Library,
                Page::Hall,
                Page::Search,
                Page::Queue,
                Page::Settings,
                Page::About,
            ] {
                if page == Page::Settings {
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);
                }
                let label = if page == Page::Queue {
                    language.queue_count(app.queue.len())
                } else {
                    language.text(page.message()).into()
                };
                let selected = app.page == page;
                let response = ui.add_sized(
                    [ui.available_width(), 36.0],
                    egui::Button::selectable(selected, RichText::new(label).size(15.0)),
                );
                if selected {
                    let x = response.rect.left() + 3.0;
                    let y = response.rect.center().y;
                    ui.painter().vline(
                        x,
                        y - 8.0..=y + 8.0,
                        egui::Stroke::new(3.0_f32, ui.visuals().selection.stroke.color),
                    );
                }
                if response.clicked() {
                    app.page = page;
                }
                ui.add_space(4.0);
            }
        });
}
