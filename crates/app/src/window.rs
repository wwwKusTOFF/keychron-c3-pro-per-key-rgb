//! Окно подсветки. Создаётся по требованию и полностью закрывается.

use crate::painter::{Live, Painter};
use crate::state::{Link, Shared};
use crate::worker::Command;
use eframe::egui::{self, Color32, RichText, Sense, Stroke, Vec2, ecolor::Hsva};
use kb_proto::{Change, EFFECTS, Lighting, PerKey};
use std::path::Path;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use winit::platform::windows::EventLoopBuilderExtWindows;

/// Столько после правки не берём значения с клавиатуры, чтобы ползунок не дёргался.
const HOLD: Duration = Duration::from_millis(600);

const PRESETS: [(&str, u8, u8); 9] = [
    ("Красный", 0, 255),
    ("Оранжевый", 18, 255),
    ("Жёлтый", 40, 255),
    ("Зелёный", 85, 255),
    ("Голубой", 128, 255),
    ("Синий", 170, 255),
    ("Фиолетовый", 195, 255),
    ("Розовый", 230, 255),
    ("Белый", 0, 0),
];

const LIGHT_SIZE: Vec2 = Vec2::new(460.0, 690.0);
const PAINT_SIZE: Vec2 = Vec2::new(880.0, 690.0);

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Light,
    Paint,
}

/// Блокирует поток, пока окно открыто.
pub fn show(shared: &Shared, commands: &Sender<Command>, paintings: &Path) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Keychorn: подсветка")
            .with_inner_size(LIGHT_SIZE)
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(egui::IconData {
                rgba: crate::icon_rgba(true),
                width: 32,
                height: 32,
            }),
        centered: true,
        event_loop_builder: Some(Box::new(|b| {
            b.with_any_thread(true);
        })),
        ..Default::default()
    };
    let (state, sender) = (shared.clone(), commands.clone());
    let painter = Painter::new(paintings.to_path_buf());
    let result = eframe::run_native(
        "keychorn",
        options,
        Box::new(move |cc| {
            state.lock().window = Some(cc.egui_ctx.clone());
            Ok(Box::new(Window {
                shared: state,
                commands: sender,
                light: None,
                edited: None,
                tab: Tab::Light,
                painter,
            }))
        }),
    );
    shared.lock().window = None;
    result
}

struct Window {
    shared: Shared,
    commands: Sender<Command>,
    light: Option<Lighting>,
    edited: Option<Instant>,
    tab: Tab,
    painter: Painter,
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.draw(ui);
    }
}

impl Window {
    fn draw(&mut self, ui: &mut egui::Ui) {
        let (link, last_effect) = {
            let state = self.shared.lock();
            (state.link.clone(), state.last_effect)
        };
        egui::Frame::central_panel(ui.style())
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.spacing_mut().item_spacing.y = 8.0;
                self.header(ui, &link, last_effect);
                ui.separator();
                if self.tab == Tab::Paint {
                    return self.paint(ui, &link);
                }
                match link {
                    Link::Connected {
                        lighting, per_key, ..
                    } => {
                        let light = self.shown_light(lighting);
                        self.controls(ui, light, per_key);
                    }
                    Link::Searching => message(ui, "Поиск клавиатуры…"),
                    Link::Lost(e) => {
                        self.edited = None;
                        message(ui, &format!("Нет связи: {e}"));
                    }
                }
            });
    }
}

fn message(ui: &mut egui::Ui, text: &str) {
    ui.centered_and_justified(|ui| ui.label(RichText::new(text).size(16.0)));
}

impl Window {
    fn header(&mut self, ui: &mut egui::Ui, link: &Link, last_effect: u8) {
        ui.horizontal(|ui| {
            for (tab, name, size) in [
                (Tab::Light, "Подсветка", LIGHT_SIZE),
                (Tab::Paint, "Цвет клавиш", PAINT_SIZE),
            ] {
                let text = RichText::new(name).size(18.0);
                if ui.selectable_label(self.tab == tab, text).clicked() && self.tab != tab {
                    self.tab = tab;
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                }
            }
            let Link::Connected { lighting, .. } = link else {
                return;
            };
            let mut light = self.shown_light(*lighting);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut on = light.effect != 0;
                if ui.checkbox(&mut on, "Включена").changed() {
                    light.effect = if on { last_effect } else { 0 };
                    self.send(ui, light, vec![Change::Effect(light.effect)]);
                }
            });
        });
    }

    fn paint(&mut self, ui: &mut egui::Ui, link: &Link) {
        let mut own_effect = None;
        let live = match link {
            Link::Connected {
                lighting, per_key, ..
            } => {
                own_effect = per_key.map(|p| p.effect);
                let light = self.shown_light(*lighting);
                match own_effect {
                    None => Live::Stock,
                    Some(own) if light.effect == own => Live::Shown,
                    Some(_) => Live::Ready,
                }
            }
            _ => Live::Offline,
        };
        let outcome = self.painter.ui(ui, live);
        if outcome.changed && live == Live::Shown {
            self.send_colors();
        }
        if outcome.show
            && let (Some(effect), Link::Connected { lighting, .. }) = (own_effect, link)
        {
            let mut light = self.shown_light(*lighting);
            light.effect = effect;
            self.send_colors();
            self.send(ui, light, vec![Change::Effect(effect)]);
        }
    }

    fn send_colors(&self) {
        let colors = self.painter.colors().to_vec();
        let _ = self.commands.send(Command::Colors(colors));
    }

    /// Сразу после правки верим себе, а не последнему опросу клавиатуры.
    fn shown_light(&mut self, polled: Lighting) -> Lighting {
        if self.edited.is_none_or(|t| t.elapsed() > HOLD) {
            self.light = Some(polled);
        }
        self.light.unwrap_or(polled)
    }

    fn send(&mut self, ui: &egui::Ui, light: Lighting, changes: Vec<Change>) {
        self.light = Some(light);
        self.edited = Some(Instant::now());
        ui.ctx()
            .request_repaint_after(HOLD + Duration::from_millis(50));
        for change in changes {
            let _ = self.commands.send(Command::Set(change));
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui, mut light: Lighting, per_key: Option<PerKey>) {
        let mut changes = Vec::new();

        ui.strong("Эффект");
        egui::Grid::new("effects").num_columns(2).show(ui, |ui| {
            let own = per_key.map(|p| (p.effect as usize, "Свои цвета"));
            let stock = EFFECTS.iter().copied().enumerate().skip(1);
            for (i, name) in stock.chain(own) {
                let button = egui::Button::selectable(light.effect == i as u8, name);
                if ui.add_sized([206.0, 22.0], button).clicked() {
                    light.effect = i as u8;
                    changes.push(Change::Effect(light.effect));
                    if per_key.is_some_and(|p| p.effect == light.effect) {
                        self.send_colors();
                    }
                }
                if i % 2 == 0 {
                    ui.end_row();
                }
            }
        });
        ui.separator();

        ui.strong("Цвет");
        ui.horizontal(|ui| {
            for (name, hue, saturation) in PRESETS {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                let chosen = (light.hue, light.saturation) == (hue, saturation);
                let border = if chosen || response.hovered() {
                    Stroke::new(2.0, ui.visuals().strong_text_color())
                } else {
                    Stroke::new(1.0, ui.visuals().weak_text_color())
                };
                ui.painter().rect(
                    rect,
                    5.0,
                    color(hue, saturation),
                    border,
                    egui::StrokeKind::Inside,
                );
                if response.on_hover_text(name).clicked() {
                    (light.hue, light.saturation) = (hue, saturation);
                    changes.push(Change::Color { hue, saturation });
                }
            }
        });
        let saturation = light.saturation;
        let hue_moved = gradient(ui, "Оттенок", &mut light.hue, |t| {
            color(t, saturation.max(90))
        });
        let hue = light.hue;
        let saturation_moved =
            gradient(ui, "Насыщенность", &mut light.saturation, |t| {
                color(hue, t)
            });
        if hue_moved || saturation_moved {
            changes.push(Change::Color {
                hue: light.hue,
                saturation: light.saturation,
            });
        }
        ui.weak("Радужные эффекты сами выбирают оттенок.");
        ui.separator();

        if percent(ui, "Яркость", &mut light.brightness) {
            changes.push(Change::Brightness(light.brightness));
        }
        if percent(ui, "Скорость", &mut light.speed) {
            changes.push(Change::Speed(light.speed));
        }

        if !changes.is_empty() {
            self.send(ui, light, changes);
        }
    }
}

fn color(hue: u8, saturation: u8) -> Color32 {
    Hsva::new(hue as f32 / 256.0, saturation as f32 / 255.0, 1.0, 1.0).into()
}

fn row<R>(ui: &mut egui::Ui, name: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.add_sized(
            [100.0, 20.0],
            egui::Label::new(name).halign(egui::Align::Min),
        );
        add(ui)
    })
    .inner
}

fn percent(ui: &mut egui::Ui, name: &str, value: &mut u8) -> bool {
    let mut p = (*value as f32 / 2.55).round() as u8;
    let changed = row(ui, name, |ui| {
        ui.spacing_mut().slider_width = 240.0;
        ui.add(egui::Slider::new(&mut p, 0..=100).suffix("%"))
            .changed()
    });
    if changed {
        *value = (p as f32 * 2.55).round() as u8;
    }
    changed
}

/// Полоса с градиентом: щелчок или перетаскивание выбирает значение.
pub fn gradient(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut u8,
    paint: impl Fn(u8) -> Color32,
) -> bool {
    row(ui, name, |ui| {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(310.0, 20.0), Sense::click_and_drag());
        let mut mesh = egui::Mesh::default();
        for i in 0..=32u32 {
            let t = i as f32 / 32.0;
            let x = egui::lerp(rect.x_range(), t);
            let c = paint((t * 255.0) as u8);
            mesh.colored_vertex(egui::pos2(x, rect.top()), c);
            mesh.colored_vertex(egui::pos2(x, rect.bottom()), c);
            if i > 0 {
                let n = i * 2;
                mesh.add_triangle(n - 2, n - 1, n);
                mesh.add_triangle(n - 1, n, n + 1);
            }
        }
        ui.painter().add(mesh);
        let old = *value;
        if let Some(pos) = response.interact_pointer_pos() {
            let t = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            *value = (t * 255.0).round() as u8;
        }
        let x = egui::lerp(rect.x_range(), *value as f32 / 255.0);
        let handle =
            egui::Rect::from_center_size(egui::pos2(x, rect.center().y), Vec2::new(6.0, 24.0));
        ui.painter().rect(
            handle,
            3.0,
            Color32::WHITE,
            Stroke::new(1.0, Color32::BLACK),
            egui::StrokeKind::Inside,
        );
        *value != old
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, pos2};
    use std::sync::mpsc;

    /// Нажимает в `from`, при необходимости тянет до `to`, и возвращает отправленные изменения.
    fn press(effect: u8, from: Pos2, to: Pos2) -> Vec<Change> {
        press_on(None, effect, from, to)
    }

    fn press_on(per_key: Option<PerKey>, effect: u8, from: Pos2, to: Pos2) -> Vec<Change> {
        let shared = Shared::new(7);
        shared.lock().link = Link::Connected {
            protocol: 12,
            lighting: Lighting {
                brightness: 239,
                effect,
                speed: 207,
                hue: 248,
                saturation: 255,
            },
            per_key,
        };
        let (commands, sent) = mpsc::channel();
        let mut window = Window {
            shared,
            commands,
            light: None,
            edited: None,
            tab: Tab::Light,
            painter: Painter::new("нет такого файла".into()),
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let ctx = egui::Context::default();
        for events in [
            vec![],
            vec![Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![Event::PointerMoved(to)],
            vec![button(to, false)],
        ] {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(460.0, 690.0),
                )),
                events,
                ..Default::default()
            };
            ctx.run_ui(input, |ui| window.draw(ui))
                .textures_delta
                .clear();
        }
        sent.try_iter()
            .filter_map(|c| match c {
                Command::Set(change) => Some(change),
                Command::Colors(_) if per_key.is_some() => None,
                _ => panic!("неожиданная команда"),
            })
            .collect()
    }

    fn click(effect: u8, at: Pos2) -> Vec<Change> {
        press(effect, at, at)
    }

    #[test]
    fn clicks_send_changes() {
        let checkbox = pos2(400.0, 27.0);
        assert_eq!(click(14, checkbox), [Change::Effect(0)]);
        assert_eq!(click(0, checkbox), [Change::Effect(7)]);
        assert_eq!(click(14, pos2(120.0, 93.0)), [Change::Effect(1)]);
        assert_eq!(click(14, pos2(333.0, 393.0)), [Change::Effect(22)]);
        assert_eq!(
            click(14, pos2(210.0, 463.0)),
            [Change::Color {
                hue: 170,
                saturation: 255
            }]
        );
        assert_eq!(click(14, pos2(230.0, 65.0)), []);
    }

    #[test]
    fn own_colors_only_on_our_firmware() {
        let ours = Some(PerKey {
            leds: 99,
            effect: 23,
        });
        let at = pos2(120.0, 423.0);
        assert_eq!(press_on(ours, 14, at, at), [Change::Effect(23)]);
        assert_eq!(click(14, at), []);
        let brightness = pos2(180.0, 618.0);
        assert!(matches!(
            press_on(ours, 14, brightness, brightness).last(),
            Some(Change::Brightness(_))
        ));
    }

    #[test]
    fn dragging_moves_sliders() {
        let brightness = press(14, pos2(344.0, 588.0), pos2(180.0, 588.0));
        assert!(
            matches!(brightness.last(), Some(Change::Brightness(20..=90))),
            "{brightness:?}"
        );
        let hue = press(14, pos2(424.0, 495.0), pos2(279.0, 495.0));
        let Some(Change::Color {
            hue: 120..=135,
            saturation: 255,
        }) = hue.last()
        else {
            panic!("{hue:?}");
        };
    }
}
