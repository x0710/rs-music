use super::super::{Message, title};
use crate::i18n::Language;
use eframe::egui::{self, RichText};
use rs_music_storage::QueueTrack;
use std::{borrow::Cow, path::PathBuf};

#[derive(Clone, Copy)]
pub(in crate::app) enum Action {
    Play,
    QueueAndPlay,
    PlayNext,
    CopyTitle,
    Search,
    AddToQueue,
    RemoveFromQueue,
    RemoveFromLibrary,
}

impl Action {
    fn message(self) -> Message {
        match self {
            Self::Play | Self::QueueAndPlay => Message::Play,
            Self::PlayNext => Message::PlayNext,
            Self::CopyTitle => Message::CopyTitle,
            Self::Search => Message::SearchOnline,
            Self::AddToQueue => Message::AddToQueue,
            Self::RemoveFromQueue => Message::RemoveFromQueue,
            Self::RemoveFromLibrary => Message::RemoveFromLibrary,
        }
    }
}

/// 子按钮优先处理点击，双击行内文字或空白才把曲目加入队列并播放。
pub(in crate::app) fn interactive_row(
    ui: &mut egui::Ui,
    playable: bool,
    menu: impl FnOnce(&mut egui::Ui) -> Option<Action>,
    contents: impl FnOnce(&mut egui::Ui) -> Option<Action>,
) -> Option<Action> {
    let row = ui.scope_builder(egui::UiBuilder::new().sense(egui::Sense::click()), |ui| {
        ui.style_mut().interaction.selectable_labels = false;
        contents(ui)
    });
    let mut selected = row.inner;
    row.response.context_menu(|ui| {
        if let Some(action) = menu(ui) {
            selected = Some(action);
            ui.close();
        }
    });
    selected.or_else(|| (playable && row.response.double_clicked()).then_some(Action::QueueAndPlay))
}

pub(in crate::app) fn track_menu(
    ui: &mut egui::Ui,
    language: Language,
    playable: bool,
    selected: bool,
    queued: bool,
    library: bool,
) -> Option<Action> {
    let mut picked = None;
    for (action, enabled) in [
        (Action::Play, playable),
        (Action::PlayNext, playable && !selected),
        (
            if queued {
                Action::RemoveFromQueue
            } else {
                Action::AddToQueue
            },
            true,
        ),
        (Action::Search, true),
        (Action::CopyTitle, true),
    ] {
        if ui
            .add_enabled(enabled, egui::Button::new(language.text(action.message())))
            .clicked()
        {
            picked = Some(action);
        }
    }
    if library {
        ui.separator();
        if ui
            .button(language.text(Message::RemoveFromLibrary))
            .clicked()
        {
            picked = Some(Action::RemoveFromLibrary);
        }
    }
    picked
}

pub(in crate::app) fn show_track_title(
    ui: &mut egui::Ui,
    title: RichText,
    subtitle: &str,
    detail: &str,
) {
    let width = ui.available_width().max(0.0);
    let mut height = ui.fonts_mut(|fonts| title.font_height(fonts, ui.style()));
    if !subtitle.is_empty() {
        height += ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y;
    }
    ui.allocate_ui_with_layout(
        egui::vec2(width, height),
        egui::Layout::top_down(egui::Align::Min),
        |labels| {
            labels
                .add(egui::Label::new(title).truncate())
                .on_hover_text(detail);
            if !subtitle.is_empty() {
                labels
                    .add(
                        egui::Label::new(
                            RichText::new(subtitle).color(labels.visuals().weak_text_color()),
                        )
                        .truncate(),
                    )
                    .on_hover_text(subtitle);
            }
        },
    );
}

pub(in crate::app) struct TrackRow<'a> {
    id: egui::Id,
    title: Cow<'a, str>,
    artist: &'a str,
    detail: Cow<'a, str>,
    pub rank: Option<usize>,
    pub play_unavailable: Option<Message>,
    selected: bool,
}

impl<'a> TrackRow<'a> {
    pub fn new(entry: &'a QueueTrack, local: &'a [PathBuf], selected: bool) -> Self {
        let (title, artist, detail) = match entry {
            QueueTrack::Local(id) => {
                let path = &local[*id];
                (title(path).into(), "", path.to_string_lossy())
            }
            QueueTrack::Online(online) => {
                let track = &online.track;
                (
                    track.title.as_str().into(),
                    track.artist.as_str(),
                    track.title.as_str().into(),
                )
            }
        };
        let id = match entry {
            QueueTrack::Local(id) => egui::Id::new(&local[*id]),
            QueueTrack::Online(_) => egui::Id::new(entry),
        };
        Self {
            id,
            title,
            artist,
            detail,
            rank: None,
            play_unavailable: None,
            selected,
        }
    }

    const PADDING: i8 = 7;
    const BORDER: f32 = 1.0;

    fn content_height(ui: &egui::Ui) -> f32 {
        (2.0 * ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y).max(36.0)
    }

    pub fn height(ui: &egui::Ui) -> f32 {
        Self::content_height(ui) + 2.0 * (f32::from(Self::PADDING) + Self::BORDER)
    }

    pub fn show(
        self,
        ui: &mut egui::Ui,
        language: Language,
        actions: &[(Action, bool)],
    ) -> Option<Action> {
        let playable = actions
            .iter()
            .any(|(action, enabled)| matches!(action, Action::Play) && *enabled);
        let queued = actions
            .iter()
            .any(|(action, _)| matches!(action, Action::RemoveFromQueue));
        let library = actions
            .iter()
            .any(|(action, _)| matches!(action, Action::RemoveFromLibrary));
        ui.push_id(self.id, |ui| {
            interactive_row(
                ui,
                playable,
                |ui| track_menu(ui, language, playable, self.selected, queued, library),
                |ui| {
                    egui::Frame::new()
                        .fill(if self.selected {
                            ui.visuals().selection.bg_fill
                        } else {
                            ui.visuals().window_fill
                        })
                        .stroke(egui::Stroke::new(
                            Self::BORDER,
                            ui.visuals().window_stroke.color,
                        ))
                        .corner_radius(9)
                        .inner_margin(Self::PADDING)
                        .show(ui, |ui| {
                            let width = ui.available_width();
                            ui.allocate_ui_with_layout(
                                egui::vec2(width, Self::content_height(ui)),
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let mut picked = None;
                                    for &(action, enabled) in actions {
                                        let label = language.text(action.message());
                                        let button = match action {
                                            Action::AddToQueue if enabled => egui::Button::new(
                                                RichText::new(label)
                                                    .color(ui.visuals().selection.stroke.color),
                                            )
                                            .fill(ui.visuals().selection.bg_fill),
                                            Action::RemoveFromQueue => egui::Button::new(
                                                RichText::new(label)
                                                    .color(ui.visuals().weak_text_color()),
                                            ),
                                            _ => egui::Button::new(label),
                                        };
                                        let mut response =
                                            ui.add_enabled(enabled, button.truncate());
                                        if let Action::Play = action
                                            && let Some(reason) = self.play_unavailable
                                        {
                                            response = response
                                                .on_disabled_hover_text(language.text(reason));
                                        }
                                        if response.clicked() {
                                            picked = Some(action);
                                        }
                                    }
                                    ui.with_layout(
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            if let Some(rank) = self.rank {
                                                ui.add_sized(
                                                    [24.0, 20.0],
                                                    egui::Label::new(
                                                        RichText::new(rank.to_string())
                                                            .color(ui.visuals().weak_text_color()),
                                                    ),
                                                );
                                            }
                                            let mut title =
                                                RichText::new(self.title.as_ref()).strong();
                                            if self.selected {
                                                title = title
                                                    .color(ui.visuals().selection.stroke.color);
                                            }
                                            show_track_title(
                                                ui,
                                                title,
                                                self.artist,
                                                self.detail.as_ref(),
                                            );
                                        },
                                    );
                                    picked
                                },
                            )
                            .inner
                        })
                        .inner
                },
            )
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_clicking_a_song_offers_queue_actions_and_copies_the_selected_title() {
        let ctx = egui::Context::default();
        let tracks = ["Song.wav".into()];
        let frame = |events| {
            let mut action = None;
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(720.0, 400.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        action = TrackRow::new(&QueueTrack::Local(0), &tracks, false).show(
                            ui,
                            Language::English,
                            &[(Action::Play, true), (Action::RemoveFromQueue, true)],
                        );
                    });
                },
            );
            (output, action)
        };
        let position = |output: &egui::FullOutput, label: &str| {
            output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == label => {
                        Some(text.galley.rect.translate(text.pos.to_vec2()).center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {label}"))
        };
        let click = |pos, button| {
            let event = |pressed| egui::Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(vec![egui::Event::PointerMoved(pos), event(true)]);
            frame(vec![event(false)])
        };
        let title = position(&frame(vec![]).0, "Song.wav");
        click(title, egui::PointerButton::Secondary);
        let menu = frame(vec![]).0;
        position(&menu, Language::English.text(Message::PlayNext));
        let copy = position(&menu, Language::English.text(Message::CopyTitle));
        assert!(matches!(
            click(copy, egui::PointerButton::Primary).1,
            Some(Action::CopyTitle)
        ));
    }

    #[test]
    fn double_clicking_title_queues_but_clicking_play_only_plays() {
        for (target, enabled) in [("Song.wav", true), ("Play", true), ("Song.wav", false)] {
            let ctx = egui::Context::default();
            let frame = |events| {
                let mut action = None;
                let output = ctx.run(
                    egui::RawInput {
                        events,
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(480.0, 100.0),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            action =
                                TrackRow::new(&QueueTrack::Local(0), &["Song.wav".into()], false)
                                    .show(ui, Language::English, &[(Action::Play, enabled)]);
                        });
                    },
                );
                (output, action)
            };
            let label_rect = frame(vec![])
                .0
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == target => {
                        Some(text.galley.rect.translate(text.pos.to_vec2()))
                    }
                    _ => None,
                })
                .unwrap();
            let pos = label_rect.center();
            if target == "Song.wav" {
                assert!((label_rect.left() - 16.0).abs() < 1.0, "{label_rect:?}");
                assert!((pos.y - 34.0).abs() < 1.0, "{pos:?}");
            }
            let event = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            for second in [false, true] {
                frame(vec![egui::Event::PointerMoved(pos), event(true)]);
                let action = frame(vec![event(false)]).1;
                if target == "Play" {
                    assert!(matches!(action, Some(Action::Play)));
                } else if enabled && second {
                    assert!(matches!(action, Some(Action::QueueAndPlay)));
                } else {
                    assert!(action.is_none());
                }
            }
        }
    }
}
