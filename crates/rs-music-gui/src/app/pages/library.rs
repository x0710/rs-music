use super::super::widgets::track_row::{Action, TrackRow};
use super::super::{Message, MusicApp, Page, title};
use eframe::egui::{self, RichText};
use rs_music_storage::QueueTrack;

pub(in crate::app) fn show(app: &mut MusicApp, ui: &mut egui::Ui) {
    let language = app.language();
    ui.heading(RichText::new(language.text(app.page.message())).size(30.0));
    ui.add_space(12.0);
    if app.page == Page::Library {
        egui::Frame::new()
            .fill(ui.visuals().window_fill)
            .stroke(ui.visuals().window_stroke)
            .corner_radius(10)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.button(language.text(Message::ImportFiles)).clicked()
                        && let Some(paths) = rfd::FileDialog::new()
                            .add_filter(
                                language.text(Message::AudioFiles),
                                rs_music_core::library::EXTENSIONS,
                            )
                            .pick_files()
                    {
                        app.import(ui.ctx(), paths);
                    }
                    if ui.button(language.text(Message::ImportFolder)).clicked()
                        && let Some(path) = rfd::FileDialog::new().pick_folder()
                    {
                        app.import(ui.ctx(), vec![path]);
                    }
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut app.query)
                                .return_key(None)
                                .desired_width(ui.available_width().clamp(120.0, 360.0))
                                .hint_text(language.text(Message::Search)),
                        )
                        .changed()
                    {
                        app.filtered_tracks = None;
                    }
                })
            });
    }
    if !app.imports.is_empty() {
        ui.label(language.text(Message::Scanning));
    }
    if let Some((message, detail)) = &app.storage_error {
        ui.colored_label(ui.visuals().error_fg_color, language.text(*message))
            .on_hover_text(detail);
    }
    ui.add_space(12.0);

    let in_queue = app.page == Page::Queue;
    let filter = app.query.trim();
    let filtered = if in_queue || filter.is_empty() {
        None
    } else {
        Some(
            app.filtered_tracks
                .get_or_insert_with(|| {
                    let query = filter.to_lowercase();
                    app.tracks
                        .iter()
                        .enumerate()
                        .filter_map(|(id, path)| {
                            title(path).to_lowercase().contains(&query).then_some(id)
                        })
                        .collect()
                })
                .as_slice(),
        )
    };
    let count = if in_queue {
        app.queue.len()
    } else {
        filtered.map_or(app.tracks.len(), |ids| ids.len())
    };
    if count == 0 {
        let message = match app.page {
            Page::Hall | Page::Search | Page::Settings | Page::About | Page::Lyrics => return,
            Page::Queue => language.text(Message::EmptyQueue),
            Page::Library if app.tracks.is_empty() => language.text(Message::EmptyLibrary),
            Page::Library => language.text(Message::NoResults),
        };
        ui.colored_label(ui.visuals().weak_text_color(), message);
    }

    let action = egui::ScrollArea::vertical()
        .id_salt(if in_queue {
            "queue_rows"
        } else {
            "library_rows"
        })
        .show_rows(ui, TrackRow::height(ui), count, |ui, visible| {
            let mut selected = None;
            for index in visible {
                let local;
                let entry = if in_queue {
                    &app.queue[index]
                } else {
                    local = QueueTrack::Local(filtered.map_or(index, |ids| ids[index]));
                    &local
                };
                let queued = in_queue
                    || matches!(entry, QueueTrack::Local(id) if app.queued_local.contains(id));
                let actions = [
                    (Action::Play, true),
                    (
                        if queued {
                            Action::RemoveFromQueue
                        } else {
                            Action::AddToQueue
                        },
                        true,
                    ),
                    (Action::RemoveFromLibrary, true),
                ];
                let row = TrackRow::new(entry, &app.tracks, app.current.as_ref() == Some(entry));
                if let Some(action) =
                    row.show(ui, language, &actions[..if in_queue { 2 } else { 3 }])
                {
                    selected = Some((entry.clone(), action));
                }
            }
            selected
        })
        .inner;
    if let Some((entry, action)) = action {
        app.apply_track_action(action, entry, ui.ctx());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_lists_reach_the_last_row_and_filter_after_deletion() {
        let ctx = egui::Context::default();
        let state = rs_music_storage::State {
            tracks: (0..10_000)
                .map(|id| format!("track-{id:04}.wav").into())
                .collect(),
            queue: (0..10_000).map(QueueTrack::Local).collect(),
            ..Default::default()
        };
        let mut app = MusicApp::from_state(&ctx, state, None, None);
        super::super::super::theme::configure(&ctx, app.theme);
        let frame = |app: &mut MusicApp, bottom: bool| {
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(920.0, 480.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        if bottom {
                            let salt = if app.page == Page::Queue {
                                "queue_rows"
                            } else {
                                "library_rows"
                            };
                            let id = ui.make_persistent_id(egui::Id::new(salt));
                            let mut scroll = egui::scroll_area::State::load(ctx, id).unwrap();
                            scroll.offset.y = 1_000_000.0;
                            scroll.store(ctx, id);
                        }
                        show(app, ui);
                    });
                },
            );
            output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text.starts_with("track-") => {
                        Some(text.galley.job.text.clone())
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        for page in [Page::Library, Page::Queue] {
            app.page = page;
            let top = frame(&mut app, false);
            assert!(top.len() < 16 && top.iter().any(|title| title == "track-0000.wav"));
            frame(&mut app, true);
            let bottom = frame(&mut app, false);
            assert!(
                bottom.len() < 16 && bottom.iter().any(|title| title == "track-9999.wav"),
                "{bottom:?}"
            );
        }
        app.page = Page::Library;
        app.query = "TRACK-999".into();
        frame(&mut app, false);
        assert_eq!(app.filtered_tracks.as_ref().unwrap().len(), 10);
        app.remove_from_library(9990);
        frame(&mut app, false);
        assert_eq!(app.filtered_tracks.as_ref().unwrap().len(), 9);
        assert_eq!(app.queued_local.len(), 9999);
        assert!(!app.queued_local.contains(&9999));
    }
}
