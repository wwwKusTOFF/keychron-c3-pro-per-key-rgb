//! Окно подсветки. Создаётся по требованию и полностью закрывается.

use crate::autostart;
use crate::board;
use crate::fit::Fit;
use crate::lang::{self, fill, t};
use crate::painter::{Live, Painter};
use crate::state::{Link, Shared};
use crate::worker::Command;
use eframe::egui::{self, Color32, RichText, Sense, Stroke, Vec2, ecolor::Hsva};
use kb_proto::{Change, Lighting, PerKey};
use std::path::Path;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use winit::platform::windows::EventLoopBuilderExtWindows;

/// Столько после правки не берём значения с клавиатуры, чтобы ползунок не дёргался.
const HOLD: Duration = Duration::from_millis(600);

/// Номер названия в `Texts::colors`, оттенок и насыщенность.
const PRESETS: [(usize, u8, u8); 9] = [
    (0, 0, 255),
    (1, 18, 255),
    (2, 40, 255),
    (4, 85, 255),
    (6, 128, 255),
    (7, 170, 255),
    (8, 195, 255),
    (9, 230, 255),
    (10, 0, 0),
];

// Под эти размеры расставлено содержимое, окно может быть любым.
const LIGHT_SIZE: Vec2 = Vec2::new(460.0, 725.0);
const PAINT_SIZE: Vec2 = Vec2::new(880.0, 690.0);

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Light,
    Paint,
}

impl Tab {
    fn size(self) -> Vec2 {
        match self {
            Tab::Light => LIGHT_SIZE,
            Tab::Paint => PAINT_SIZE,
        }
    }
}

/// Блокирует поток, пока окно открыто.
pub fn show(shared: &Shared, commands: &Sender<Command>, paintings: &Path) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(t().title)
            .with_inner_size(LIGHT_SIZE)
            .with_min_inner_size([300.0, 300.0])
            .with_icon(egui::IconData {
                rgba: crate::icon_rgba(true),
                width: 32,
                height: 32,
            }),
        persist_window: false,
        event_loop_builder: Some(Box::new(|b| {
            b.with_any_thread(true);
        })),
        ..Default::default()
    };
    let (state, sender) = (shared.clone(), commands.clone());
    let painter = Painter::new(paintings.to_path_buf());
    let mut fit = Fit::load(paintings.with_file_name("scale.txt"));
    let result = eframe::run_native(
        "keychorn",
        options,
        Box::new(move |cc| {
            // Масштаб задаёт размер окна, а не Ctrl с плюсом и минусом.
            cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
            fit.place(&cc.egui_ctx, cc, LIGHT_SIZE, true);
            state.lock().window = Some(cc.egui_ctx.clone());
            Ok(Box::new(Window {
                shared: state,
                commands: sender,
                title: lang::current(),
                light: None,
                edited: None,
                tab: Tab::Light,
                painter,
                fit: Some(fit),
            }))
        }),
    );
    shared.lock().window = None;
    result
}

struct Window {
    shared: Shared,
    commands: Sender<Command>,
    /// Язык, на котором сейчас написан заголовок окна.
    title: lang::Lang,
    light: Option<Lighting>,
    edited: Option<Instant>,
    tab: Tab,
    painter: Painter,
    /// В тестах окна нет.
    fit: Option<Fit>,
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let tab = self.tab;
        self.draw(ui);
        let Some(fit) = &mut self.fit else { return };
        if self.tab != tab {
            fit.place(ui.ctx(), frame, self.tab.size(), false);
        }
        fit.follow(ui.ctx(), frame, self.tab.size());
    }
}

impl Window {
    fn draw(&mut self, ui: &mut egui::Ui) {
        if self.title != lang::current() {
            self.title = lang::current();
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Title(t().title.into()));
        }
        let (link, last_effect) = {
            let state = self.shared.lock();
            (state.link.clone(), state.last_effect)
        };
        egui::Frame::central_panel(ui.style())
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                // Лишнее место остаётся по бокам и снизу.
                let mut place = ui.max_rect();
                let spare = place.width() - (self.tab.size().x - 32.0);
                place = place.shrink2(Vec2::new(spare.max(0.0) / 2.0, 0.0));
                place.max.y = place.max.y.min(place.min.y + self.tab.size().y - 32.0);
                let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(place));
                ui.spacing_mut().item_spacing.y = 8.0;
                self.header(ui, &link, last_effect);
                ui.separator();
                if self.tab == Tab::Paint {
                    return self.paint(ui, &link);
                }
                // Внизу и без клавиатуры: от неё автозапуск не зависит.
                let bottom = egui::Layout::bottom_up(egui::Align::Min);
                startup(&mut ui.new_child(egui::UiBuilder::new().max_rect(place).layout(bottom)));
                match link {
                    Link::Connected {
                        lighting, per_key, ..
                    } => {
                        let light = self.shown_light(lighting);
                        self.controls(ui, light, per_key);
                    }
                    Link::Searching => message(ui, t().searching),
                    Link::Lost(e) => {
                        self.edited = None;
                        message(ui, &fill(t().no_link, lang::error(&e)));
                    }
                }
            });
    }
}

/// Список языков. Файл с выбором пишет главный поток.
fn language(ui: &mut egui::Ui) {
    let old = lang::current();
    let list = egui::ComboBox::from_id_salt("language")
        .selected_text(old.code().to_uppercase())
        .width(52.0)
        .show_ui(ui, |ui| {
            for lang in lang::ALL {
                if ui.selectable_label(lang == old, lang.name()).clicked() {
                    lang::set(lang);
                }
            }
        });
    list.response.on_hover_text(t().language);
    if lang::current() != old {
        ui.ctx().request_repaint();
    }
}

/// Состояние каждый раз берётся из реестра: его меняют и в меню трея.
fn startup(ui: &mut egui::Ui) {
    let mut on = autostart::enabled();
    if ui.checkbox(&mut on, t().startup).changed()
        && let Err(e) = autostart::set(on)
    {
        crate::error(&fill(t().startup_failed, e));
    }
}

fn message(ui: &mut egui::Ui, text: &str) {
    ui.centered_and_justified(|ui| ui.label(RichText::new(text).size(16.0)));
}

impl Window {
    fn header(&mut self, ui: &mut egui::Ui, link: &Link, last_effect: u8) {
        ui.horizontal(|ui| {
            for (tab, name) in [(Tab::Light, t().tab_light), (Tab::Paint, t().tab_paint)] {
                let text = RichText::new(name).size(18.0);
                if ui.selectable_label(self.tab == tab, text).clicked() && self.tab != tab {
                    self.tab = tab;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                language(ui);
                let Link::Connected { lighting, .. } = link else {
                    return;
                };
                let mut light = self.shown_light(*lighting);
                let mut on = light.effect != 0;
                if ui.checkbox(&mut on, t().on).changed() {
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
                self.painter.reactions = per_key.is_some_and(|p| p.frames.is_some());
                self.painter.heat_colors = per_key.is_some_and(|p| p.heat);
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
        let colors = board::to_wire(self.painter.colors());
        let _ = self.commands.send(Command::Colors(colors));
        let (reaction, heat) = (self.painter.reaction(), self.painter.heat());
        let _ = self.commands.send(Command::Reaction(reaction, heat));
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

        ui.strong(t().effect);
        egui::Grid::new("effects").num_columns(2).show(ui, |ui| {
            let own = per_key.map(|p| (p.effect as usize, t().own_colors));
            let stock = t().effects.into_iter().enumerate().skip(1);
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

        ui.strong(t().color);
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
                if response.on_hover_text(t().colors[name]).clicked() {
                    (light.hue, light.saturation) = (hue, saturation);
                    changes.push(Change::Color { hue, saturation });
                }
            }
        });
        let saturation = light.saturation;
        let hue_moved = gradient(ui, t().hue, &mut light.hue, |t| {
            color(t, saturation.max(90))
        });
        let hue = light.hue;
        let saturation_moved =
            gradient(ui, t().saturation, &mut light.saturation, |t| color(hue, t));
        if hue_moved || saturation_moved {
            changes.push(Change::Color {
                hue: light.hue,
                saturation: light.saturation,
            });
        }
        ui.weak(t().rainbow_hint);
        ui.separator();

        if percent(ui, t().brightness, &mut light.brightness) {
            changes.push(Change::Brightness(light.brightness));
        }
        if percent(ui, t().speed, &mut light.speed) {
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

pub fn percent(ui: &mut egui::Ui, name: &str, value: &mut u8) -> bool {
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
            title: lang::current(),
            light: None,
            edited: None,
            tab: Tab::Light,
            painter: Painter::new("нет такого файла".into()),
            fit: None,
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
                Command::Colors(_) | Command::Reaction(..) if per_key.is_some() => None,
                _ => panic!("неожиданная команда"),
            })
            .collect()
    }

    fn click(effect: u8, at: Pos2) -> Vec<Change> {
        press(effect, at, at)
    }

    #[test]
    fn clicks_send_changes() {
        let checkbox = pos2(365.0, 27.0);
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

    /// Остальные тесты от языка не зависят, поэтому общую настройку менять можно.
    #[test]
    fn language_list_offers_every_language() {
        let ctx = egui::Context::default();
        let click = |at: Pos2| {
            let button = |pressed| Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            for event in [Event::PointerMoved(at), button(true), button(false)] {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, LIGHT_SIZE)),
                    events: vec![event],
                    ..Default::default()
                };
                let draw = |ui: &mut egui::Ui| {
                    let line = egui::Layout::right_to_left(egui::Align::Min);
                    ui.with_layout(line, language);
                };
                ctx.run_ui(input, draw).textures_delta.clear();
            }
        };
        let list = pos2(435.0, 10.0);
        click(list); // первый кадр только узнаёт размеры
        let mut picked = vec![];
        for y in (24..180).step_by(6) {
            click(pos2(5.0, 600.0)); // закрыть список, если он открыт
            click(list);
            click(pos2(430.0, y as f32));
            if !picked.contains(&lang::current()) {
                picked.push(lang::current());
            }
        }
        lang::set(lang::Lang::En);
        assert_eq!(picked.len(), lang::ALL.len(), "{picked:?}");
    }

    #[test]
    fn own_colors_only_on_our_firmware() {
        let ours = Some(PerKey {
            leds: 99,
            effect: 23,
            frames: None,
            heat: false,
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
