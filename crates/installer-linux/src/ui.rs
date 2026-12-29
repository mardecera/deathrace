use crate::install::{Error, Install, Payload};
use crate::strings::{EN, ES, Text};
use eframe::egui::{self, Color32, RichText, vec2};
use std::{env, path::PathBuf};

const GOLD: Color32 = Color32::from_rgb(255, 195, 63);
const INK: Color32 = Color32::from_rgb(19, 19, 34);

fn user_install() -> Result<Install, Error> {
    let data = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .ok_or(Error::Path)?;
    Install::new(&data)
}

pub fn run(payload: Option<Payload>) -> eframe::Result {
    let spanish = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|key| env::var(key).ok().filter(|v| !v.is_empty()))
        .is_some_and(|locale| locale.to_ascii_lowercase().starts_with("es"));
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(if spanish { ES.title } else { EN.title })
        .with_inner_size([540.0, 375.0])
        .with_min_inner_size([430.0, 330.0]);
    if let Some(icon) = payload.and_then(|p| eframe::icon_data::from_png_bytes(p.icon).ok()) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let setup = user_install();
    let state = match &setup {
        Ok(install) => match install.installed() {
            Ok(true) => State::Installed,
            Ok(false) => State::New,
            Err(error) => State::Failed(error),
        },
        Err(_) => State::Failed(Error::Path),
    };
    let app = Setup {
        setup: setup.ok(),
        payload,
        spanish,
        state,
    };
    eframe::run_native(
        "deathrace-installer",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(app))
        }),
    )
}

enum State {
    New,
    Installed,
    ConfirmRemove,
    Done,
    Removed,
    Failed(Error),
}

struct Setup {
    setup: Option<Install>,
    payload: Option<Payload>,
    spanish: bool,
    state: State,
}

impl Setup {
    fn text(&self) -> &'static Text {
        if self.spanish { &ES } else { &EN }
    }

    fn content(&mut self, ui: &mut egui::Ui) {
        let was_spanish = self.spanish;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("DEATHRACE")
                    .strong()
                    .italics()
                    .size(32.0)
                    .color(GOLD),
            );
            ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.selectable_value(&mut self.spanish, false, "English");
                ui.selectable_value(&mut self.spanish, true, "Español");
            });
        });
        let text = self.text();
        if was_spanish != self.spanish {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Title(text.title.into()));
        }
        let (strip, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), 12.0), egui::Sense::hover());
        for i in 0..(strip.width() / 6.0) as usize {
            let tile = strip.min + vec2(i as f32 * 6.0, (i % 2) as f32 * 6.0);
            ui.painter()
                .rect_filled(egui::Rect::from_min_size(tile, vec2(6.0, 6.0)), 0.0, GOLD);
        }
        ui.add_space(6.0);
        ui.heading(text.scope);
        if let Some(setup) = &self.setup {
            ui.label(text.destination);
            ui.monospace(setup.directory.display().to_string());
        }
        ui.add_space(8.0);
        match &self.state {
            State::New | State::Installed => {
                let installed = matches!(self.state, State::Installed);
                ui.label(if installed {
                    text.installed
                } else {
                    text.intro
                });
                ui.label(text.keep);
                if self.payload.is_none() {
                    ui.colored_label(GOLD, text.missing);
                }
                ui.horizontal(|ui| {
                    let action = if installed { text.update } else { text.install };
                    if let (Some(setup), Some(payload)) = (&self.setup, self.payload)
                        && ui
                            .add(
                                egui::Button::new(RichText::new(action).color(INK).strong())
                                    .fill(GOLD)
                                    .min_size(vec2(120.0, 34.0)),
                            )
                            .clicked()
                    {
                        self.state = setup
                            .install(payload)
                            .map_or_else(State::Failed, |_| State::Done);
                    }
                    if installed && ui.button(text.remove).clicked() {
                        self.state = State::ConfirmRemove;
                    }
                });
            }
            State::ConfirmRemove => {
                ui.label(text.confirm);
                ui.label(text.keep);
                ui.horizontal(|ui| {
                    if ui.button(text.cancel).clicked() {
                        self.state = State::Installed;
                    }
                    if let Some(setup) = &self.setup
                        && ui.button(text.remove).clicked()
                    {
                        self.state = setup
                            .uninstall()
                            .map_or_else(State::Failed, |_| State::Removed);
                    }
                });
            }
            State::Done => {
                ui.label(text.done);
            }
            State::Removed => {
                ui.label(text.removed);
            }
            State::Failed(error) => {
                ui.colored_label(Color32::LIGHT_RED, text.error(error));
            }
        }
        ui.add_space(8.0);
        if ui.button(text.close).clicked() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for Setup {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(20).fill(INK))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(10.0, 8.0);
                egui::ScrollArea::vertical().show(ui, |ui| self.content(ui));
            });
    }
}
