//! Вкладка «Цвет клавиш»: нарисованная клавиатура, выделение и выбор цвета.

use crate::board::{self, LEDS, Led};
use crate::paintings::Paintings;
use crate::window::gradient;
use eframe::egui::{
    self, Align2, Color32, FontId, Key, Modifiers, Rect, Sense, Stroke, StrokeKind, Vec2,
    ecolor::Hsva,
};
use kb_proto::Rgb;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const UNIT: f32 = 44.0;
const SAVE_DELAY: Duration = Duration::from_secs(1);
const UNDO_LIMIT: usize = 100;

const PALETTE: [(&str, Rgb); 12] = [
    ("Красный", [255, 0, 0]),
    ("Оранжевый", [255, 80, 0]),
    ("Жёлтый", [255, 200, 0]),
    ("Салатовый", [128, 255, 0]),
    ("Зелёный", [0, 255, 0]),
    ("Бирюзовый", [0, 255, 140]),
    ("Голубой", [0, 200, 255]),
    ("Синий", [0, 0, 255]),
    ("Фиолетовый", [140, 0, 255]),
    ("Розовый", [255, 0, 140]),
    ("Белый", [255, 255, 255]),
    ("Погасить", [0, 0, 0]),
];

/// Что сейчас с клавиатурой.
#[derive(Clone, Copy, PartialEq)]
pub enum Live {
    Offline,
    /// Заводская прошивка своих цветов не умеет.
    Stock,
    /// Прошивка умеет, но включён другой эффект.
    Ready,
    Shown,
}

#[derive(Default, PartialEq, Debug)]
pub struct Outcome {
    pub changed: bool,
    pub show: bool,
}

pub struct Painter {
    path: PathBuf,
    book: Paintings,
    leds: Vec<Led>,
    groups: Vec<(&'static str, Vec<usize>)>,
    selected: Vec<bool>,
    /// Что было выделено до начала рамки, если она рисуется с Ctrl.
    kept: Vec<bool>,
    /// Клавиша, от которой Shift отсчитывает область.
    anchor: Option<usize>,
    /// Оттенок, насыщенность и яркость на полосах, каждая 0–255.
    hsv: [u8; 3],
    undo: Vec<Vec<Rgb>>,
    /// Цвет подбирают, не отпуская кнопку: это одна правка.
    picking: bool,
    save_at: Option<Instant>,
    name: String,
    delete: Option<String>,
    note: Option<String>,
}

impl Painter {
    pub fn new(path: PathBuf) -> Self {
        let (book, note) = Paintings::load(&path);
        Self {
            path,
            book,
            leds: board::leds(),
            groups: board::groups(),
            selected: vec![false; LEDS],
            kept: vec![false; LEDS],
            anchor: None,
            hsv: [0, 0, 255],
            undo: Vec::new(),
            picking: false,
            save_at: None,
            name: String::new(),
            delete: None,
            note,
        }
    }

    pub fn colors(&self) -> &[Rgb] {
        &self.book.current
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, live: Live) -> Outcome {
        let before = self.book.current.clone();
        let mut show = false;

        self.board(ui);
        ui.horizontal(|ui| {
            ui.label("Выделить:");
            let mut wanted = None;
            for (name, group) in &self.groups {
                if ui.button(*name).clicked() {
                    wanted = Some(group.clone());
                }
            }
            if ui.button("Ничего").clicked() {
                wanted = Some(Vec::new());
            }
            if let Some(group) = wanted {
                let add = ui.input(|i| i.modifiers.command);
                if !add {
                    self.selected.fill(false);
                }
                group.iter().for_each(|&i| self.selected[i] = true);
                self.selection_changed();
            }
            ui.weak("Shift или рамка: область. Ctrl: добавить.");
        });
        ui.separator();

        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(420.0);
                self.picker(ui);
            });
            ui.separator();
            ui.vertical(|ui| {
                self.palette(ui);
                ui.add_space(6.0);
                self.sets(ui);
                ui.add_space(6.0);
                show = self.status(ui, live);
            });
        });

        let changed = self.book.current != before;
        self.autosave(ui, changed);
        Outcome { changed, show }
    }

    fn board(&mut self, ui: &mut egui::Ui) {
        let size = Vec2::new(board::WIDTH, board::HEIGHT) * UNIT;
        let (area, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let place = |led: &Led| {
            let at = area.min + Vec2::new(led.x, led.y) * UNIT;
            Rect::from_min_size(at, Vec2::new(led.w, 1.0) * UNIT).shrink(2.0)
        };
        let (add, area_mode, origin) = ui.input(|i| {
            let m = i.modifiers;
            (m.command, m.shift, i.pointer.press_origin())
        });

        if response.clicked()
            && let Some(at) = response.interact_pointer_pos()
        {
            let hit = self.leds.iter().position(|led| place(led).contains(at));
            match hit {
                Some(i) if area_mode && self.anchor.is_some() => {
                    let from = &self.leds[self.anchor.unwrap_or(i)];
                    let rect =
                        Rect::from_two_pos(place(from).center(), place(&self.leds[i]).center());
                    for (n, led) in self.leds.iter().enumerate() {
                        self.selected[n] = place(led).intersects(rect) || add && self.selected[n];
                    }
                }
                Some(i) if add => self.selected[i] = !self.selected[i],
                _ => {
                    self.selected.fill(false);
                    hit.into_iter().for_each(|i| self.selected[i] = true);
                }
            }
            if !area_mode || self.anchor.is_none() {
                self.anchor = hit;
            }
            self.selection_changed();
        }
        if response.drag_started() {
            self.kept = match add {
                true => self.selected.clone(),
                false => vec![false; LEDS],
            };
        }
        let mut frame = None;
        if response.dragged()
            && let (Some(from), Some(to)) = (origin, response.interact_pointer_pos())
        {
            let rect = Rect::from_two_pos(from, to);
            for (i, led) in self.leds.iter().enumerate() {
                self.selected[i] = self.kept[i] || place(led).intersects(rect);
            }
            self.selection_changed();
            frame = Some(rect);
        }

        let painter = ui.painter_at(area.expand(2.0));
        let accent = ui.visuals().strong_text_color();
        for (i, led) in self.leds.iter().enumerate() {
            let rect = place(led);
            let [r, g, b] = self.book.current[i];
            let fill = Color32::from_rgb(r, g, b);
            painter.rect(
                rect,
                4.0,
                fill,
                Stroke::new(1.0, Color32::from_gray(90)),
                StrokeKind::Inside,
            );
            let light = r as u32 * 3 + g as u32 * 6 + b as u32 > 1100;
            let ink = if light {
                Color32::BLACK
            } else {
                Color32::WHITE
            };
            // Стрелок нет в шрифте, поэтому рисуем их сами.
            let arrow = match led.label {
                "↑" => Some(Vec2::new(0.0, -1.0)),
                "←" => Some(Vec2::new(-1.0, 0.0)),
                "↓" => Some(Vec2::new(0.0, 1.0)),
                "→" => Some(Vec2::new(1.0, 0.0)),
                _ => None,
            };
            if let Some(way) = arrow {
                painter.arrow(rect.center() - way * 7.0, way * 14.0, Stroke::new(1.5, ink));
            } else {
                let (at, font) = (rect.center(), FontId::proportional(12.0));
                painter.text(at, Align2::CENTER_CENTER, led.label, font, ink);
            }
            if self.selected[i] {
                // Две линии: рамка видна на любом цвете.
                painter.rect_stroke(
                    rect,
                    4.0,
                    Stroke::new(5.0, Color32::BLACK),
                    StrokeKind::Inside,
                );
                painter.rect_stroke(rect, 4.0, Stroke::new(3.0, accent), StrokeKind::Inside);
            }
        }
        if let Some(rect) = frame {
            painter.rect_stroke(rect, 0.0, Stroke::new(1.0, accent), StrokeKind::Inside);
        }
    }

    /// Показывает в палитре цвет выделенных клавиш, если он у них один.
    fn selection_changed(&mut self) {
        let mut colors = (0..LEDS)
            .filter(|&i| self.selected[i])
            .map(|i| self.book.current[i]);
        if let Some(first) = colors.next()
            && colors.all(|c| c == first)
        {
            self.hsv = to_hsv(first);
        }
    }

    fn picker(&mut self, ui: &mut egui::Ui) {
        let count = self.selected.iter().filter(|s| **s).count();
        ui.strong(match count {
            0 => "Сначала выделите клавиши".to_string(),
            n => format!("Цвет выделенных: {n}"),
        });
        ui.add_enabled_ui(count > 0, |ui| {
            let [h, s, v] = self.hsv;
            let [hue, saturation, value] = &mut self.hsv;
            let moved = [
                gradient(ui, "Оттенок", hue, |t| color([t, s.max(90), 255])),
                gradient(ui, "Насыщенность", saturation, |t| {
                    color([h, t, v.max(90)])
                }),
                gradient(ui, "Яркость", value, |t| color([h, s, t])),
            ];
            let (rect, _) = ui.allocate_exact_size(Vec2::new(418.0, 36.0), Sense::hover());
            let edge = Stroke::new(1.0, ui.visuals().weak_text_color());
            ui.painter()
                .rect(rect, 5.0, color(self.hsv), edge, StrokeKind::Inside);
            if moved[0] {
                // У белого и чёрного оттенка нет: без этого полоса ничего бы не меняла.
                self.hsv[1..]
                    .iter_mut()
                    .filter(|x| **x == 0)
                    .for_each(|x| *x = 255);
            }
            if moved.contains(&true) {
                if !self.picking {
                    self.remember();
                }
                self.picking = true;
                let [r, g, b, _] = color(self.hsv).to_array();
                self.fill([r, g, b]);
            }
        });
        if !ui.input(|i| i.pointer.any_down()) {
            self.picking = false;
        }
    }

    fn palette(&mut self, ui: &mut egui::Ui) {
        ui.strong("Готовые цвета");
        let enabled = self.selected.contains(&true);
        ui.horizontal(|ui| {
            for (name, [r, g, b]) in PALETTE {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                let edge = match response.hovered() && enabled {
                    true => Stroke::new(2.0, ui.visuals().strong_text_color()),
                    false => Stroke::new(1.0, ui.visuals().weak_text_color()),
                };
                let fill = Color32::from_rgb(r, g, b);
                ui.painter().rect(rect, 5.0, fill, edge, StrokeKind::Inside);
                if response.on_hover_text(name).clicked() && enabled {
                    self.remember();
                    self.hsv = to_hsv([r, g, b]);
                    self.fill([r, g, b]);
                }
            }
        });
        let typing = ui.ctx().memory(|m| m.focused().is_some());
        let shortcut = !typing && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z));
        let button = ui.add_enabled(
            !self.undo.is_empty(),
            egui::Button::new("Отменить (Ctrl+Z)"),
        );
        if (button.clicked() || shortcut)
            && let Some(old) = self.undo.pop()
        {
            self.book.current = old;
            self.selection_changed();
        }
    }

    fn sets(&mut self, ui: &mut egui::Ui) {
        ui.strong("Мои раскраски");
        let mut load = None;
        let mut touched = false;
        egui::ScrollArea::vertical()
            .max_height(84.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if self.book.saved.is_empty() {
                    ui.weak("Пока нет. Раскрасьте клавиши и сохраните под именем.");
                }
                let mut remove = None;
                for (name, colors) in &self.book.saved {
                    ui.horizontal(|ui| {
                        let current = *colors == self.book.current;
                        if ui.selectable_label(current, name).clicked() {
                            load = Some(colors.clone());
                        }
                        if self.delete.as_ref() == Some(name) {
                            if ui.button("Удалить насовсем").clicked() {
                                remove = Some(name.clone());
                            }
                            if ui.button("Оставить").clicked() {
                                self.delete = None;
                            }
                        } else if ui.small_button("Удалить").clicked() {
                            self.delete = Some(name.clone());
                        }
                    });
                }
                if let Some(name) = remove {
                    self.book.saved.remove(&name);
                    self.delete = None;
                    touched = true;
                }
            });
        if let Some(colors) = load {
            self.remember();
            self.book.current = colors;
            self.selection_changed();
        }
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut self.name)
                .hint_text("Название")
                .char_limit(40)
                .desired_width(200.0);
            ui.add(field);
            let name = self.name.trim().to_string();
            let text = match self.book.saved.contains_key(&name) {
                true => "Перезаписать",
                false => "Сохранить",
            };
            if ui
                .add_enabled(!name.is_empty(), egui::Button::new(text))
                .clicked()
            {
                self.book.saved.insert(name, self.book.current.clone());
                self.name.clear();
                touched = true;
            }
        });
        if touched {
            self.write();
        }
    }

    fn status(&self, ui: &mut egui::Ui, live: Live) -> bool {
        if let Some(note) = &self.note {
            ui.colored_label(ui.visuals().error_fg_color, note);
        }
        match live {
            Live::Offline => ui.weak("Клавиатура не подключена. Раскраска хранится на компьютере."),
            Live::Stock => ui.weak(
                "На заводской прошивке свои цвета не покажутся.\n\
                 Раскраску можно подготовить заранее, она хранится на компьютере.",
            ),
            Live::Ready => return ui.button("Показать на клавиатуре").clicked(),
            Live::Shown => ui.weak("Цвета сразу видны на клавиатуре."),
        };
        false
    }

    fn remember(&mut self) {
        if self.undo.len() == UNDO_LIMIT {
            self.undo.remove(0);
        }
        self.undo.push(self.book.current.clone());
    }

    fn fill(&mut self, new: Rgb) {
        for (color, selected) in self.book.current.iter_mut().zip(&self.selected) {
            if *selected {
                *color = new;
            }
        }
    }

    fn autosave(&mut self, ui: &egui::Ui, changed: bool) {
        if changed {
            self.save_at = Some(Instant::now() + SAVE_DELAY);
            ui.ctx().request_repaint_after(SAVE_DELAY);
        }
        if self.save_at.is_some_and(|at| at <= Instant::now()) {
            self.write();
        }
    }

    fn write(&mut self) {
        self.save_at = None;
        self.note = self
            .book
            .save(&self.path)
            .err()
            .map(|e| format!("Раскраска не сохранена: {e}"));
    }
}

fn color([h, s, v]: [u8; 3]) -> Color32 {
    let part = |x: u8| x as f32 / 255.0;
    Hsva::new(part(h), part(s), part(v), 1.0).into()
}

fn to_hsv([r, g, b]: Rgb) -> [u8; 3] {
    let hsva = Hsva::from(Color32::from_rgb(r, g, b));
    [hsva.h, hsva.s, hsva.v].map(|x| (x * 255.0).round() as u8)
}

impl Drop for Painter {
    fn drop(&mut self) {
        if self.save_at.is_some() {
            self.write();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, pos2};

    struct Bench {
        painter: Painter,
        ctx: egui::Context,
        dir: PathBuf,
    }

    impl Bench {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("keychorn-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Self {
                painter: Painter::new(dir.join("paintings.json")),
                ctx: Default::default(),
                dir,
            }
        }

        fn frame(&mut self, live: Live, modifiers: Modifiers, mut events: Vec<Event>) -> Outcome {
            events.insert(0, Event::ModifiersChanged(modifiers));
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(880.0, 690.0))),
                events,
                ..Default::default()
            };
            let mut outcome = Outcome::default();
            self.ctx
                .run_ui(input, |ui| outcome = self.painter.ui(ui, live))
                .textures_delta
                .clear();
            outcome
        }

        fn drag(&mut self, modifiers: Modifiers, from: Pos2, to: Pos2) -> bool {
            let button = |pos, pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers,
            };
            let mut changed = false;
            for events in [
                vec![],
                vec![Event::PointerMoved(from)],
                vec![button(from, true)],
                vec![Event::PointerMoved(to)],
                vec![button(to, false)],
            ] {
                changed |= self.frame(Live::Shown, modifiers, events).changed;
            }
            changed
        }

        fn key(&self, label: &str) -> Pos2 {
            let led = self.painter.leds.iter().find(|l| l.label == label).unwrap();
            pos2(led.x + led.w / 2.0, led.y + 0.5) * UNIT
        }

        fn click(&mut self, label: &str, modifiers: Modifiers) {
            let at = self.key(label);
            self.drag(modifiers, at, at);
        }

        fn selected(&self) -> Vec<&str> {
            let leds = self.painter.leds.iter().zip(&self.painter.selected);
            leds.filter(|(_, s)| **s).map(|(l, _)| l.label).collect()
        }
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            self.painter.save_at = None;
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn selects_by_click_ctrl_and_frame() {
        let mut b = Bench::new("select");
        b.click("W", Modifiers::NONE);
        assert_eq!(b.selected(), ["W"]);
        b.click("A", Modifiers::NONE);
        assert_eq!(b.selected(), ["A"]);
        b.click("D", Modifiers::COMMAND);
        assert_eq!(b.selected(), ["A", "D"]);
        b.click("A", Modifiers::COMMAND);
        assert_eq!(b.selected(), ["D"]);
        let (from, to) = (b.key("Q"), b.key("S"));
        b.drag(Modifiers::COMMAND, from, to);
        assert_eq!(b.selected(), ["Q", "W", "A", "S", "D"]);
        b.drag(Modifiers::NONE, from, to);
        assert_eq!(b.selected(), ["Q", "W", "A", "S"]);
        b.drag(Modifiers::NONE, pos2(88.0, 22.0), pos2(88.0, 22.0));
        assert!(b.selected().is_empty());
    }

    #[test]
    fn shift_selects_area_between_two_keys() {
        let mut b = Bench::new("shift");
        b.click("Q", Modifiers::NONE);
        b.click("D", Modifiers::SHIFT);
        assert_eq!(b.selected(), ["Q", "W", "E", "A", "S", "D"]);
        // Отсчёт остаётся от первой клавиши, в том числе в обратную сторону.
        b.click("1", Modifiers::SHIFT);
        assert_eq!(b.selected(), ["1", "Q"]);
        b.click("P", Modifiers::COMMAND);
        b.click("O", Modifiers::COMMAND | Modifiers::SHIFT);
        assert_eq!(b.selected(), ["1", "Q", "O", "P"]);
        assert!(b.drag(Modifiers::NONE, pos2(400.0, 378.0), pos2(200.0, 378.0)));
        let painted = b.painter.book.current.iter().filter(|c| **c != [255; 3]);
        assert_eq!(painted.count(), 4);
    }

    #[test]
    fn picker_paints_selection_as_one_undoable_edit() {
        let mut b = Bench::new("paint");
        let picker = (pos2(400.0, 378.0), pos2(200.0, 378.0));
        assert!(
            !b.drag(Modifiers::NONE, picker.0, picker.1),
            "без выделения"
        );
        b.click("W", Modifiers::NONE);
        assert!(b.drag(Modifiers::NONE, picker.0, picker.1));
        let w = b.painter.leds.iter().position(|l| l.label == "W").unwrap();
        let painted = b.painter.book.current[w];
        assert_ne!(painted, [255; 3]);
        assert_eq!(b.painter.book.current[w + 1], [255; 3]);
        assert_eq!(b.painter.undo.len(), 1);
        let undo = Event::Key {
            key: Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        assert!(b.frame(Live::Shown, Modifiers::COMMAND, vec![undo]).changed);
        assert_eq!(b.painter.book.current[w], [255; 3]);
    }

    #[test]
    fn hue_works_on_white_keys() {
        let mut b = Bench::new("hue");
        b.click("Esc", Modifiers::NONE);
        b.drag(Modifiers::NONE, pos2(300.0, 342.0), pos2(222.0, 342.0));
        let [red, green, blue] = b.painter.book.current[0];
        assert!(
            green > 200 && red < 120 && blue < 150,
            "{red} {green} {blue}"
        );
    }

    #[test]
    fn closing_window_saves_painting() {
        let mut b = Bench::new("close");
        b.click("W", Modifiers::NONE);
        b.drag(Modifiers::NONE, pos2(400.0, 378.0), pos2(200.0, 378.0));
        let (path, want) = (b.painter.path.clone(), b.painter.book.clone());
        drop(std::mem::replace(
            &mut b.painter,
            Painter::new("нет".into()),
        ));
        assert_eq!(Paintings::load(&path), (want, None));
    }
}
