use super::Message;
use crate::i18n::Language;
use eframe::egui::{self, Color32, Theme};
use rs_music_storage::ThemePreference;

fn rgb([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

// Background, surface, secondary text, accent and selected surface.
fn colors(preference: ThemePreference, theme: Theme) -> [[u8; 3]; 5] {
    use ThemePreference::*;
    match (preference, theme) {
        (Midnight, Theme::Dark) => [
            [16, 22, 36],
            [25, 35, 55],
            [165, 184, 211],
            [140, 192, 255],
            [43, 65, 98],
        ],
        (Plum, Theme::Dark) => [
            [29, 20, 33],
            [45, 31, 48],
            [200, 174, 198],
            [248, 173, 209],
            [85, 48, 75],
        ],
        (Parchment, Theme::Light) => [
            [245, 238, 222],
            [255, 250, 236],
            [110, 91, 64],
            [132, 68, 34],
            [241, 218, 184],
        ],
        (Coast, Theme::Light) => [
            [230, 243, 242],
            [248, 253, 251],
            [67, 99, 102],
            [13, 100, 111],
            [188, 226, 226],
        ],
        (_, Theme::Dark) => [
            [18, 21, 25],
            [26, 30, 35],
            [160, 172, 183],
            [137, 221, 184],
            [42, 81, 68],
        ],
        (_, Theme::Light) => [
            [242, 245, 247],
            [255, 255, 255],
            [80, 94, 104],
            [19, 100, 72],
            [192, 231, 211],
        ],
    }
}

pub(super) fn configure(ctx: &egui::Context, preference: ThemePreference) {
    for theme in [Theme::Dark, Theme::Light] {
        let mut visuals = theme.default_visuals();
        let [background, surface, muted, accent, selection] = colors(preference, theme);
        visuals.panel_fill = rgb(background);
        visuals.window_fill = rgb(surface);
        visuals.weak_text_color = Some(rgb(muted));
        visuals.selection.stroke.color = rgb(accent);
        visuals.selection.bg_fill = rgb(selection);
        visuals.hyperlink_color = rgb(accent);
        let outline = rgb(surface).lerp_to_gamma(rgb(muted), 0.30);
        visuals.window_stroke = egui::Stroke::new(1.0_f32, outline);
        visuals.widgets.noninteractive.bg_stroke = visuals.window_stroke;
        visuals.widgets.inactive.weak_bg_fill = rgb(surface).lerp_to_gamma(rgb(selection), 0.45);
        visuals.widgets.hovered.weak_bg_fill = rgb(selection);
        for state in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
        ] {
            state.corner_radius = 7.into();
        }
        ctx.style_mut_of(theme, |style| {
            style.visuals = visuals;
            style.spacing.item_spacing = egui::vec2(8.0, 5.0);
            style.spacing.button_padding = egui::vec2(9.0, 4.0);
            style.spacing.interact_size.y = 26.0;
            style
                .text_styles
                .insert(egui::TextStyle::Heading, egui::FontId::proportional(23.0));
        });
    }
    apply(ctx, preference);
}

fn apply(ctx: &egui::Context, preference: ThemePreference) {
    let (ui_theme, native_theme) = match preference {
        ThemePreference::System => (
            egui::ThemePreference::System,
            egui::SystemTheme::SystemDefault,
        ),
        ThemePreference::Light | ThemePreference::Parchment | ThemePreference::Coast => {
            (egui::ThemePreference::Light, egui::SystemTheme::Light)
        }
        ThemePreference::Dark | ThemePreference::Midnight | ThemePreference::Plum => {
            (egui::ThemePreference::Dark, egui::SystemTheme::Dark)
        }
    };
    ctx.set_theme(ui_theme);
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(native_theme));
    ctx.request_repaint();
}

pub(super) fn selector(
    ui: &mut egui::Ui,
    language: Language,
    preference: &mut ThemePreference,
) -> bool {
    let before = *preference;
    ui.label(egui::RichText::new(language.text(Message::Theme)).strong());
    ui.horizontal_wrapped(|ui| {
        for (value, label) in [
            (ThemePreference::System, Message::System),
            (ThemePreference::Light, Message::Light),
            (ThemePreference::Dark, Message::Dark),
            (ThemePreference::Midnight, Message::Midnight),
            (ThemePreference::Plum, Message::Plum),
            (ThemePreference::Parchment, Message::Parchment),
            (ThemePreference::Coast, Message::Coast),
        ] {
            let preview = match value {
                ThemePreference::System => ui.ctx().system_theme().unwrap_or(ui.ctx().theme()),
                ThemePreference::Dark | ThemePreference::Midnight | ThemePreference::Plum => {
                    Theme::Dark
                }
                _ => Theme::Light,
            };
            let [_, surface, _, accent, _] = colors(value, preview);
            let mut text = egui::text::LayoutJob::default();
            let font = egui::TextStyle::Button.resolve(ui.style());
            text.append(
                "●  ",
                0.0,
                egui::TextFormat::simple(font.clone(), rgb(accent)),
            );
            text.append(
                language.text(label),
                0.0,
                egui::TextFormat::simple(font, rgb(accent)),
            );
            let selected = *preference == value;
            let stroke = if selected {
                egui::Stroke::new(2.0_f32, ui.visuals().selection.stroke.color)
            } else {
                ui.visuals().window_stroke
            };
            if ui
                .add(
                    egui::Button::new(text)
                        .selected(selected)
                        .fill(rgb(surface))
                        .stroke(stroke),
                )
                .clicked()
            {
                *preference = value;
            }
        }
    });
    if before == *preference {
        return false;
    }
    configure(ui.ctx(), *preference);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_themes_apply_their_palette_and_system_restores_the_default() {
        let ctx = egui::Context::default();
        use ThemePreference::*;
        for (value, expected) in [
            (Midnight, Theme::Dark),
            (Plum, Theme::Dark),
            (Parchment, Theme::Light),
            (Coast, Theme::Light),
            (System, Theme::Dark),
        ] {
            configure(&ctx, value);
            let _ = ctx.run(
                egui::RawInput {
                    system_theme: Some(Theme::Dark),
                    ..Default::default()
                },
                |ctx| {
                    assert_eq!(ctx.theme(), expected);
                    let visuals = &ctx.style().visuals;
                    let [background, surface, _, accent, _] = colors(value, expected);
                    assert_eq!(visuals.panel_fill, rgb(background));
                    assert_eq!(visuals.window_fill, rgb(surface));
                    assert_eq!(visuals.selection.stroke.color, rgb(accent));
                },
            );
        }
    }

    #[test]
    fn system_changes_switch_both_panels_and_controls_and_respect_manual_choice() {
        let ctx = egui::Context::default();
        configure(&ctx, ThemePreference::System);
        let frame = |system, expected: Theme| {
            let _ = ctx.run(
                egui::RawInput {
                    system_theme: Some(system),
                    ..Default::default()
                },
                |ctx| {
                    let visuals = &ctx.style().visuals;
                    assert_eq!(ctx.theme(), expected);
                    assert_eq!(visuals.dark_mode, expected == Theme::Dark);
                    assert_eq!(
                        visuals.window_fill,
                        ctx.style_of(expected).visuals.window_fill
                    );
                    assert_eq!(
                        visuals.widgets.inactive.bg_fill,
                        expected.default_visuals().widgets.inactive.bg_fill
                    );
                },
            );
        };
        frame(Theme::Light, Theme::Light);
        frame(Theme::Dark, Theme::Dark);
        apply(&ctx, ThemePreference::Dark);
        frame(Theme::Light, Theme::Dark);
        apply(&ctx, ThemePreference::Light);
        frame(Theme::Dark, Theme::Light);
    }
}
