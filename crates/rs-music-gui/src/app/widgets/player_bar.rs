use super::super::{Message, MusicApp, Page, pages::search::PlaybackOrigin};
use super::{artwork, track_row::show_track_title};
use crate::{
    audio::{ArchiveState, DownloadProgress},
    i18n::Language,
};
use eframe::egui::{self, RichText};
use rs_music_storage::QueueTrack;
use std::time::Duration;

pub(in crate::app) fn show(app: &mut MusicApp, ui: &mut egui::Ui) {
    let language = app.language();
    let track = app.playback_title();
    ui.horizontal(|ui| {
        if app.current.is_some() {
            let cover = artwork::show(ui, app.now_playing.artwork(), 48.0)
                .interact(egui::Sense::click())
                .on_hover_text(language.text(Message::SubtitleMode));
            if cover.clicked() && app.page != Page::Lyrics {
                app.toggle_subtitles();
            }
        }
        let lyric = app
            .audio
            .sink()
            .and_then(|_| app.now_playing.current_line(app.audio.position()));
        show_track_title(
            ui,
            RichText::new(&track).size(18.0).strong(),
            lyric.unwrap_or_default(),
            &track,
        );
    });
    if matches!(app.current, Some(QueueTrack::Online(_)))
        && let Some(origin) = &app.hall.playback_origin
    {
        let notice = playback_origin_text(origin, language);
        ui.add(
            egui::Label::new(RichText::new(&notice).color(ui.visuals().selection.stroke.color))
                .truncate(),
        )
        .on_hover_text(notice);
    }
    if app.audio.sink().is_some() {
        show_progress(app, ui);
    }
    if let Some(progress) = app.buffering_progress() {
        let decision = ui
            .horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let decision = match app.audio.archive_state().filter(|_| progress.complete) {
                        Some(ArchiveState::Pending(_)) => {
                            let skip = ui.button(language.text(Message::SkipSave)).clicked();
                            let save = ui.button(language.text(Message::SaveToMusic)).clicked();
                            if save {
                                Some(true)
                            } else if skip {
                                Some(false)
                            } else {
                                None
                            }
                        }
                        Some(ArchiveState::Requested) => {
                            ui.colored_label(
                                ui.visuals().weak_text_color(),
                                language.text(Message::SaveRequested),
                            );
                            None
                        }
                        Some(ArchiveState::Skipped) => {
                            ui.colored_label(
                                ui.visuals().weak_text_color(),
                                language.text(Message::SaveSkipped),
                            );
                            None
                        }
                        None => None,
                    };
                    show_buffer_progress(progress, language, ui);
                    decision
                })
                .inner
            })
            .inner;
        if let Some(save) = decision {
            app.choose_audio_save(save, ui.ctx());
        }
    }
    ui.add_space(4.0);
    if ui.available_width() >= 660.0 {
        ui.columns(3, |columns| {
            columns[0].horizontal_wrapped(|ui| playback_options(app, language, ui));
            centered_transport(app, language, &mut columns[1]);
            columns[2].horizontal(|ui| volume_control(app, language, ui));
        });
    } else {
        centered_transport(app, language, ui);
        ui.horizontal_wrapped(|ui| {
            playback_options(app, language, ui);
            volume_control(app, language, ui);
        });
    }
    if app.hall.download.is_some() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.weak(language.text(Message::LoadingAudio));
        });
    } else if app.audio.buffering() {
        ui.weak(language.text(Message::Buffering));
    }
    if let Some((message, detail)) = &app.playback_error {
        ui.colored_label(ui.visuals().error_fg_color, language.text(*message))
            .on_hover_text(detail);
    }
}

fn playback_origin_text(origin: &PlaybackOrigin, language: Language) -> String {
    match origin {
        PlaybackOrigin::Cache => format!(
            "{} · {}",
            language.text(Message::PlaybackSource),
            language.text(Message::LocalCache)
        ),
        PlaybackOrigin::DirectUrl => format!(
            "{} · {}",
            language.text(Message::PlaybackSource),
            language.text(Message::DirectUrl)
        ),
        PlaybackOrigin::Source {
            name,
            fallback: true,
        } => format!("{} · {name}", language.text(Message::AutoSwitchedSource)),
        PlaybackOrigin::Source {
            name,
            fallback: false,
        } => format!("{} · {name}", language.text(Message::PlaybackSource)),
    }
}

const SKIP_WIDTH: f32 = 36.0;
const PLAY_WIDTH: f32 = 44.0;

fn centered_transport(app: &mut MusicApp, language: Language, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let width = 2.0 * SKIP_WIDTH + PLAY_WIDTH + 2.0 * ui.spacing().item_spacing.x;
        ui.add_space(((ui.available_width() - width) * 0.5).max(0.0));
        let previous = app.previous_track();
        if transport_button(ui, language, Transport::Previous, previous.is_some()).clicked()
            && let Some(entry) = previous.cloned()
        {
            app.play(entry, ui.ctx());
        }
        let primary = primary_transport(app.hall.download.is_some(), app.audio.playing());
        let enabled = matches!(primary, Transport::Stop) || app.has_playback_selection();
        if transport_button(ui, language, primary, enabled).clicked() {
            if matches!(primary, Transport::Stop) {
                app.stop_playback();
            } else {
                app.toggle_playback(ui.ctx());
            }
        }
        if transport_button(ui, language, Transport::Next, app.can_go_next()).clicked()
            && let Some(id) = app.next_track(false).cloned()
        {
            app.play(id, ui.ctx());
        }
    });
}

fn playback_options(app: &mut MusicApp, language: Language, ui: &mut egui::Ui) {
    app.dirty |= super::playback_mode::show(ui, language, &mut app.playback_mode);

    if app.now_playing.has_track() || app.subtitle_window_open {
        ui.toggle_value(
            &mut app.subtitle_window_open,
            language.text(Message::Subtitles),
        );
    }
}

fn volume_control(app: &mut MusicApp, language: Language, ui: &mut egui::Ui) {
    ui.label(language.text(Message::Volume));
    let mut volume = app.volume;
    if ui
        .add(egui::Slider::new(&mut volume, 0..=100).suffix("%"))
        .changed()
    {
        app.set_volume(volume);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Transport {
    Previous,
    Play,
    Pause,
    Stop,
    Next,
}

fn primary_transport(loading: bool, playing: bool) -> Transport {
    if loading {
        Transport::Stop
    } else if playing {
        Transport::Pause
    } else {
        Transport::Play
    }
}

fn transport_button(
    ui: &mut egui::Ui,
    language: Language,
    icon: Transport,
    enabled: bool,
) -> egui::Response {
    let label = language.text(match icon {
        Transport::Previous => Message::Previous,
        Transport::Play => Message::Play,
        Transport::Pause => Message::Pause,
        Transport::Stop => Message::Stop,
        Transport::Next => Message::Next,
    });
    ui.add_enabled(enabled, |ui: &mut egui::Ui| {
        let primary = matches!(icon, Transport::Play | Transport::Pause | Transport::Stop);
        let response = ui.add(egui::Button::new("").frame(false).min_size(egui::vec2(
            if primary { PLAY_WIDTH } else { SKIP_WIDTH },
            32.0,
        )));
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
        });
        let color = if primary || response.hovered() || response.has_focus() {
            ui.visuals().selection.stroke.color
        } else {
            ui.style().interact(&response).fg_stroke.color
        };
        let center = response.rect.center();
        let painter = ui.painter();
        if response.has_focus() {
            painter.rect_stroke(
                response.rect.shrink(1.0),
                6,
                egui::Stroke::new(1.0_f32, color),
                egui::StrokeKind::Inside,
            );
        }
        let bar = |offset| {
            painter.rect_filled(
                egui::Rect::from_center_size(
                    center + egui::vec2(offset, 0.0),
                    egui::vec2(3.0, 14.0),
                ),
                1,
                color,
            )
        };
        if matches!(icon, Transport::Stop) {
            painter.rect_filled(
                egui::Rect::from_center_size(center, egui::vec2(13.0, 13.0)),
                2,
                color,
            );
        } else if matches!(icon, Transport::Pause) {
            bar(-3.5);
            bar(3.5);
        } else {
            let direction = if matches!(icon, Transport::Previous) {
                -1.0
            } else {
                1.0
            };
            let skip = !primary;
            let x = if skip { -7.0 } else { -5.0 };
            let point = |dx: f32, dy: f32| center + egui::vec2(direction * (x + dx), dy);
            painter.add(egui::Shape::convex_polygon(
                vec![point(0.0, -7.0), point(12.0, 0.0), point(0.0, 7.0)],
                color,
                egui::Stroke::NONE,
            ));
            if skip {
                bar(direction * 7.0);
            }
        }
        response
    })
    .on_hover_text(label)
    .on_disabled_hover_text(label)
}

fn show_buffer_progress(progress: DownloadProgress, language: Language, ui: &mut egui::Ui) {
    let label = language.text(Message::Buffered);
    let received = byte_size(progress.received);
    if !progress.complete {
        ui.ctx().request_repaint_after(Duration::from_millis(100));
    }
    if let Some(fraction) = progress.fraction() {
        let percent = (fraction * 100.0).floor() as u8;
        let amount = progress.total.map_or(received.clone(), |total| {
            format!("{received} / {}", byte_size(total))
        });
        ui.add(
            egui::ProgressBar::new(fraction)
                .desired_width(ui.available_width())
                .text(format!("{label} {percent}% · {amount}")),
        );
    } else {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.colored_label(
                ui.visuals().weak_text_color(),
                format!("{label} {received}"),
            );
        });
    }
}

fn byte_size(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * KIB;
    if bytes >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.1} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}

fn show_progress(app: &mut MusicApp, ui: &mut egui::Ui) {
    let current = app.audio.position();
    let duration = app.audio.duration().filter(|duration| !duration.is_zero());
    ui.horizontal(|ui| {
        ui.colored_label(
            ui.visuals().weak_text_color(),
            time(app.seek_preview.unwrap_or(current)),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.colored_label(
                ui.visuals().weak_text_color(),
                duration.map_or_else(|| "--:--".into(), time),
            );
            let width = ui.available_width();
            if let Some(duration) = duration
                && app.audio.can_seek()
            {
                ui.spacing_mut().slider_width = width;
                if let Some(position) = seek_slider(ui, current, duration, &mut app.seek_preview) {
                    app.seek(position);
                }
            } else {
                app.seek_preview = None;
                let progress = duration.map_or(0.0, |duration| {
                    (current.as_secs_f64() / duration.as_secs_f64()).clamp(0.0, 1.0) as f32
                });
                ui.add(
                    egui::ProgressBar::new(progress)
                        .desired_width(width)
                        .animate(duration.is_none() && app.audio.playing()),
                );
            }
        });
    });
}

fn seek_slider(
    ui: &mut egui::Ui,
    current: Duration,
    duration: Duration,
    preview: &mut Option<Duration>,
) -> Option<Duration> {
    let previous = preview.take();
    let mut position = previous.unwrap_or(current).min(duration).as_secs_f64();
    let response =
        ui.add(egui::Slider::new(&mut position, 0.0..=duration.as_secs_f64()).show_value(false));
    let position = Duration::from_secs_f64(position);
    if response.drag_started() || response.dragged() {
        *preview = Some(position);
        None
    } else if response.changed() || (response.drag_stopped() && previous.is_some()) {
        Some(position)
    } else {
        None
    }
}

fn time(duration: Duration) -> String {
    let seconds = duration.as_secs();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loading_replaces_the_primary_transport_with_stop() {
        assert_eq!(primary_transport(true, false), Transport::Stop);
        assert_eq!(primary_transport(true, true), Transport::Stop);
        assert_eq!(primary_transport(false, true), Transport::Pause);
        assert_eq!(primary_transport(false, false), Transport::Play);
    }

    #[test]
    fn playback_origin_distinguishes_primary_fallback_cache_and_direct_links() {
        let language = Language::English;
        assert_eq!(
            playback_origin_text(&PlaybackOrigin::Cache, language),
            "Playback source · Local cache"
        );
        assert_eq!(
            playback_origin_text(&PlaybackOrigin::DirectUrl, language),
            "Playback source · Direct link"
        );
        assert_eq!(
            playback_origin_text(
                &PlaybackOrigin::Source {
                    name: "Primary".into(),
                    fallback: false,
                },
                language
            ),
            "Playback source · Primary"
        );
        assert_eq!(
            playback_origin_text(
                &PlaybackOrigin::Source {
                    name: "Backup".into(),
                    fallback: true,
                },
                language
            ),
            "Switched source automatically · Backup"
        );
    }

    #[test]
    fn transport_icons_have_clear_backgrounds_and_stay_centered_on_the_solid_panel() {
        for width in [540.0, 760.0, 1240.0] {
            let ctx = egui::Context::default();
            let mut app = MusicApp::from_state(&ctx, Default::default(), None, None);
            app.configure_context(&ctx);
            let frame = || egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 680.0),
                )),
                ..Default::default()
            };
            let _ = ctx.run(frame(), |ctx| app.show(ctx));
            let output = ctx.run(frame(), |ctx| app.show(ctx));
            let rectangles: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Rect(rect) => Some(rect),
                    _ => None,
                })
                .collect();
            let panel = rectangles
                .iter()
                .find(|shape| {
                    (shape.rect.width() - width).abs() < 1.0
                        && (shape.rect.bottom() - 680.0).abs() < 1.0
                        && shape.fill == ctx.style().visuals.window_fill
                        && shape.fill.a() == 255
                })
                .expect("solid player panel");
            let icons: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Path(path)
                        if path.points.len() == 3
                            && panel.rect.contains(path.points[0])
                            && (path.points[0].y - path.points[2].y).abs() == 14.0 =>
                    {
                        Some(egui::Rect::from_points(&path.points))
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(icons.len(), 3);
            assert!((icons[1].center().x - width / 2.0).abs() <= 2.0);
            for icon in icons {
                assert!(!rectangles.iter().any(|shape| shape.rect.height() == 32.0
                    && shape.rect.contains_rect(icon)
                    && shape.fill.a() > 0));
            }
            assert!(panel.rect.height() < 160.0);
        }
    }

    #[test]
    fn subtitles_button_opens_closes_and_reopens_the_window() {
        let ctx = egui::Context::default();
        let mut app = MusicApp::from_state(&ctx, Default::default(), None, None);
        let label = app.language().text(Message::Subtitles);
        app.now_playing.local("song.wav".into());
        let frame = |app: &mut MusicApp, events| {
            ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| show(app, ui));
                },
            )
        };
        for open in [true, false, true, false] {
            let output = frame(&mut app, vec![]);
            let pos = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == label => {
                        Some(text.galley.rect.translate(text.pos.to_vec2()).center())
                    }
                    _ => None,
                })
                .expect("subtitle toggle visible");
            let click = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(&mut app, vec![egui::Event::PointerMoved(pos), click(true)]);
            frame(&mut app, vec![click(false)]);
            assert_eq!(app.subtitle_window_open, open);
        }
    }

    #[test]
    fn dragging_playback_progress_seeks_only_on_release() {
        let ctx = egui::Context::default();
        let mut preview = None;
        let mut frame = |events| {
            let mut result = None;
            let mut slider = egui::Rect::NOTHING;
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        ui.spacing_mut().slider_width = 200.0;
                        slider = egui::Rect::from_min_size(
                            ui.next_widget_position(),
                            egui::vec2(200.0, ui.spacing().interact_size.y),
                        );
                        result =
                            seek_slider(ui, Duration::ZERO, Duration::from_secs(100), &mut preview);
                    });
                },
            );
            (result, slider)
        };
        let (_, slider) = frame(Vec::new());
        let press = slider.left_center() + egui::vec2(50.0, 0.0);
        let pointer_button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        assert_eq!(
            frame(vec![
                egui::Event::PointerMoved(press),
                pointer_button(press, true)
            ])
            .0,
            None
        );
        let target = slider.left_center() + egui::vec2(150.0, 0.0);
        assert_eq!(frame(vec![egui::Event::PointerMoved(target)]).0, None);
        assert!(
            frame(vec![pointer_button(target, false)])
                .0
                .is_some_and(|position| (70..=85).contains(&position.as_secs()))
        );
        assert_eq!(frame(Vec::new()).0, None);
    }
}
