//! Вкладка «Цвет клавиш»: нарисованная клавиатура, выделение и выбор цвета.

use crate::board::{self, Group, LEDS, Led};
use crate::lang::{fill, t};
use crate::paintings::{Note, Paintings};
use crate::reaction::{Preview, heat_color};
use crate::window::{gradient, percent};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Key, Modifiers, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, Vec2, ecolor::Hsva,
};
use kb_proto::{HEAT_COLORS, HeatColors, Reaction, Rgb};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const UNIT: f32 = 44.0;
const SAVE_DELAY: Duration = Duration::from_secs(1);
const UNDO_LIMIT: usize = 100;
/// Два ряда под готовыми цветами.
const PALETTE_LIMIT: usize = 24;

/// Названия лежат в `Texts::colors` в том же порядке.
const PALETTE: [Rgb; 12] = [
    [255, 0, 0],
    [255, 80, 0],
    [255, 200, 0],
    [128, 255, 0],
    [0, 255, 0],
    [0, 255, 140],
    [0, 200, 255],
    [0, 0, 255],
    [140, 0, 255],
    [255, 0, 140],
    [255, 255, 255],
    [0, 0, 0],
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

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// Цвет выбран заранее, щелчок по клавише красит её.
    Brush,
    /// Сначала выделяются клавиши, потом для них подбирается цвет.
    Select,
    /// Настройка реакции на нажатие, щелчок по клавише её показывает.
    React,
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
    groups: Vec<Group>,
    mode: Mode,
    brush: Rgb,
    /// Где была кисть в прошлом кадре, пока кнопка мыши нажата.
    stroke: Option<Pos2>,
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
    /// Следующий щелчок по клавише берёт её цвет.
    pipette: bool,
    preview: Preview,
    /// Умеет ли прошивка реакцию на нажатие.
    pub reactions: bool,
    /// Умеет ли прошивка свои цвета жара.
    pub heat_colors: bool,
    /// Какой из цветов жара настраивается.
    heat_stop: usize,
    note: Option<Note>,
}

impl Painter {
    pub fn new(path: PathBuf) -> Self {
        let (book, note) = Paintings::load(&path);
        Self {
            path,
            book,
            leds: board::leds(),
            groups: board::groups(),
            mode: Mode::Brush,
            brush: PALETTE[0],
            stroke: None,
            selected: vec![false; LEDS],
            kept: vec![false; LEDS],
            anchor: None,
            hsv: to_hsv(PALETTE[0]),
            undo: Vec::new(),
            picking: false,
            save_at: None,
            name: String::new(),
            delete: None,
            pipette: false,
            preview: Preview::new(board::leds().iter().map(middle).collect()),
            reactions: false,
            heat_colors: false,
            heat_stop: 0,
            note,
        }
    }

    pub fn colors(&self) -> &[Rgb] {
        &self.book.current
    }

    pub fn reaction(&self) -> Reaction {
        self.book.reaction
    }

    pub fn heat(&self) -> HeatColors {
        self.book.heat
    }

    fn is_heat(&self) -> bool {
        self.book.reaction.kind == Reaction::HEAT
    }

    /// Цвет, который настраивается у реакции.
    fn react_color(&self) -> Rgb {
        match self.is_heat() {
            true => self.book.heat[self.heat_stop],
            false => self.book.reaction.color,
        }
    }

    fn set_react_color(&mut self, new: Rgb) {
        if self.is_heat() {
            self.book.heat[self.heat_stop] = new;
        } else {
            self.book.reaction.color = new;
            self.book.reaction.random = false;
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, live: Live) -> Outcome {
        let before = (
            self.book.current.clone(),
            self.book.reaction,
            self.book.heat,
        );
        let mut show = false;

        self.board(ui);
        ui.horizontal(|ui| {
            if self.pipette {
                ui.label(t().pipette_hint);
                return;
            }
            if self.mode == Mode::React {
                ui.label(match self.is_heat() {
                    true => t().heat_hint,
                    false => t().react_hint,
                });
                return;
            }
            let brush = self.mode == Mode::Brush;
            ui.label(if brush { t().paint_group } else { t().select });
            let mut wanted = None;
            for (name, group) in &self.groups {
                if ui.button(name(t())).clicked() {
                    wanted = Some(group.clone());
                }
            }
            if !brush && ui.button(t().nothing).clicked() {
                wanted = Some(Vec::new());
            }
            if let Some(group) = wanted.take_if(|_| brush) {
                self.paint(&group, true);
            }
            if let Some(group) = wanted {
                let add = ui.input(|i| i.modifiers.command);
                if !add {
                    self.selected.fill(false);
                }
                group.iter().for_each(|&i| self.selected[i] = true);
                self.selection_changed();
            }
            ui.weak(if brush {
                t().brush_hint
            } else {
                t().select_hint
            });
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

        let changed = (&self.book.current, self.book.reaction, self.book.heat)
            != (&before.0, before.1, before.2);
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
        let pipette = self.pipette;
        let sample = if pipette {
            self.pipette_over(ui, &response, place)
        } else {
            None
        };
        let brush = !pipette && self.mode == Mode::Brush;
        let select = !pipette && self.mode == Mode::Select;
        if brush {
            self.brush_over(ui, &response, place);
        }
        let now = Instant::now();
        let react = self.mode == Mode::React;
        if react
            && !pipette
            && response.is_pointer_button_down_on()
            && ui.input(|i| i.pointer.primary_pressed())
            && let Some(at) = response.interact_pointer_pos()
            && let Some(led) = self.leds.iter().position(|led| place(led).contains(at))
        {
            self.preview.press(&self.book.reaction, led, now);
        }
        let moving = react && self.preview.alive(&self.book.reaction, now);
        if moving {
            ui.ctx().request_repaint();
        }
        let (add, area_mode, origin) = ui.input(|i| {
            let m = i.modifiers;
            (m.command, m.shift, i.pointer.press_origin())
        });

        if select
            && response.clicked()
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
        if select
            && response.dragged()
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
            let mut color = self.book.current[i];
            if moving || (react && self.is_heat()) {
                let reaction = &self.book.reaction;
                color = self.preview.apply(reaction, &self.book.heat, i, now, color);
            }
            let [r, g, b] = color;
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
                painter.text(at, Align2::CENTER_CENTER, led.text(t()), font, ink);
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
        if let Some((at, [r, g, b])) = sample {
            // Взятый цвет рядом с указателем, чтобы не гадать по цвету клавиши.
            let rect = Rect::from_min_size(at + Vec2::new(14.0, -34.0), Vec2::splat(26.0));
            let fill = Color32::from_rgb(r, g, b);
            painter.rect_filled(rect.expand(2.0), 6.0, Color32::BLACK);
            let edge = Stroke::new(2.0, Color32::WHITE);
            painter.rect(rect, 5.0, fill, edge, StrokeKind::Inside);
        }
        if let Some(rect) = frame {
            painter.rect_stroke(rect, 0.0, Stroke::new(1.0, accent), StrokeKind::Inside);
        }
    }

    /// Показывает цвет клавиши под указателем, а по щелчку берёт его.
    fn pipette_over(
        &mut self,
        ui: &egui::Ui,
        response: &Response,
        place: impl Fn(&Led) -> Rect,
    ) -> Option<(Pos2, Rgb)> {
        self.stroke = None;
        let at = response.interact_pointer_pos().or(response.hover_pos())?;
        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        let hit = self.leds.iter().position(|led| place(led).contains(at))?;
        let color = self.book.current[hit];
        if response.clicked() || response.drag_stopped() {
            self.pipette = false;
            if self.mode == Mode::Select && !self.selected.contains(&true) {
                // Красить пока нечего: цвет достаётся кисти.
                self.set_mode(Mode::Brush);
            }
            self.choose(color);
            return None;
        }
        Some((at, color))
    }

    /// Можно ли сейчас куда-нибудь применить цвет из палитры.
    fn can_choose(&self) -> bool {
        match self.mode {
            Mode::Brush => true,
            Mode::Select => self.selected.contains(&true),
            Mode::React => self.has_color(),
        }
    }

    /// Готовый цвет: кисти, выделенным клавишам или реакции.
    fn choose(&mut self, new: Rgb) {
        if !self.can_choose() {
            return;
        }
        self.hsv = to_hsv(new);
        match self.mode {
            Mode::Brush => self.brush = new,
            Mode::Select => {
                self.remember();
                self.fill(new);
            }
            Mode::React => self.set_react_color(new),
        }
    }

    /// Цвет, который сейчас настроен.
    fn chosen(&self) -> Rgb {
        let mut selected = (0..LEDS).filter(|&i| self.selected[i]);
        let [r, g, b, _] = color(self.hsv).to_array();
        match self.mode {
            Mode::Brush => self.brush,
            Mode::React => self.react_color(),
            Mode::Select => match selected.next().map(|i| self.book.current[i]) {
                // Полосы округляют, поэтому точный цвет берём с самих клавиш.
                Some(first) if selected.all(|i| self.book.current[i] == first) => first,
                _ => [r, g, b],
            },
        }
    }

    /// Красит клавиши под указателем, а правой кнопкой берёт цвет с клавиши.
    fn brush_over(&mut self, ui: &egui::Ui, response: &Response, place: impl Fn(&Led) -> Rect) {
        let Some(at) = response.interact_pointer_pos().or(response.hover_pos()) else {
            self.stroke = None;
            return;
        };
        let hit = self.leds.iter().position(|led| place(led).contains(at));
        if hit.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if let Some(i) = hit
            && response.secondary_clicked()
        {
            self.take(self.book.current[i]);
        }
        let down = response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
        if down || response.clicked() {
            // Между кадрами мышь может перескочить клавишу, поэтому проходим весь отрезок.
            let from = self.stroke.unwrap_or(at);
            let steps = (from.distance(at) / 4.0).ceil().max(1.0) as usize;
            let path: Vec<Pos2> = (0..=steps)
                .map(|n| from.lerp(at, n as f32 / steps as f32))
                .collect();
            let touched: Vec<usize> = (0..LEDS)
                .filter(|&i| path.iter().any(|p| place(&self.leds[i]).contains(*p)))
                .collect();
            self.paint(&touched, false);
        }
        self.stroke = down.then_some(at);
    }

    /// Красит кистью. Мазок без отрыва считается одной правкой, `whole` всегда отдельная.
    fn paint(&mut self, keys: &[usize], whole: bool) {
        if keys.iter().all(|&i| self.book.current[i] == self.brush) {
            return;
        }
        if whole || !self.picking {
            self.remember();
        }
        self.picking = !whole;
        keys.iter().for_each(|&i| self.book.current[i] = self.brush);
    }

    fn take(&mut self, new: Rgb) {
        self.brush = new;
        self.hsv = to_hsv(new);
    }

    fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.pipette = false;
        self.selected.fill(false);
        self.anchor = None;
        self.hsv = to_hsv(match mode {
            Mode::React => self.react_color(),
            _ => self.brush,
        });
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
        ui.horizontal(|ui| {
            for (mode, name) in [
                (Mode::Brush, t().brush),
                (Mode::Select, t().selection),
                (Mode::React, t().react),
            ] {
                if ui.selectable_label(self.mode == mode, name).clicked() && self.mode != mode {
                    self.set_mode(mode);
                }
            }
        });
        let react = self.mode == Mode::React;
        if react {
            self.reaction_kind(ui);
        }
        let brush = self.mode == Mode::Brush;
        let count = self.selected.iter().filter(|s| **s).count();
        if !react {
            ui.strong(match count {
                _ if brush => t().brush_first.to_string(),
                0 => t().select_first.to_string(),
                n => fill(t().selected_color, n),
            });
        }
        let enabled = match react {
            true => self.has_color(),
            false => brush || count > 0,
        };
        ui.add_enabled_ui(enabled, |ui| {
            let [h, s, v] = self.hsv;
            let [hue, saturation, value] = &mut self.hsv;
            let moved = [
                gradient(ui, t().hue, hue, |t| color([t, s.max(90), 255])),
                gradient(ui, t().saturation, saturation, |t| color([h, t, v.max(90)])),
                gradient(ui, t().brightness, value, |t| color([h, s, t])),
            ];
            if !react {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(418.0, 36.0), Sense::hover());
                let edge = Stroke::new(1.0, ui.visuals().weak_text_color());
                ui.painter()
                    .rect(rect, 5.0, color(self.hsv), edge, StrokeKind::Inside);
            }
            if moved[0] {
                // У белого и чёрного оттенка нет: без этого полоса ничего бы не меняла.
                self.hsv[1..]
                    .iter_mut()
                    .filter(|x| **x == 0)
                    .for_each(|x| *x = 255);
            }
            let [r, g, b, _] = color(self.hsv).to_array();
            if moved.contains(&true) && react {
                self.set_react_color([r, g, b]);
            } else if moved.contains(&true) && brush {
                self.brush = [r, g, b];
            } else if moved.contains(&true) {
                if !self.picking {
                    self.remember();
                }
                self.picking = true;
                self.fill([r, g, b]);
            }
        });
        if react {
            if self.is_heat() {
                self.heat_bar(ui);
            }
            self.reaction_shape(ui);
        }
        if !ui.input(|i| i.pointer.any_down()) {
            self.picking = false;
        }
    }

    /// Есть ли у выбранной реакции свой цвет.
    fn has_color(&self) -> bool {
        self.book.reaction.kind != Reaction::NONE
    }

    fn reaction_kind(&mut self, ui: &mut egui::Ui) {
        let kind = &mut self.book.reaction.kind;
        let before = *kind;
        ui.horizontal(|ui| {
            for (value, name) in t().reactions.into_iter().enumerate() {
                ui.selectable_value(kind, value as u8, name);
            }
        });
        if *kind != before {
            self.hsv = to_hsv(self.react_color());
        }
    }

    /// Полоса цветов от холодной клавиши до раскалённой: щелчок выбирает, какой менять.
    fn heat_bar(&mut self, ui: &mut egui::Ui) {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(418.0, 30.0), Sense::click());
        let steps = 104;
        let slice = rect.width() / steps as f32;
        for i in 0..steps {
            let [r, g, b] = heat_color(&self.book.heat, i * 65535 / (steps - 1));
            let left = rect.min + Vec2::new(i as f32 * slice, 11.0);
            // Полоски чуть заходят друг на друга, чтобы между ними не было щелей.
            let part = Rect::from_min_size(left, Vec2::new(slice + 0.5, 8.0));
            ui.painter()
                .rect_filled(part, 0.0, Color32::from_rgb(r, g, b));
        }
        let last = HEAT_COLORS.len() - 1;
        let gap = (rect.width() - 30.0) / last as f32;
        if let Some(at) = response.interact_pointer_pos()
            && response.clicked()
        {
            let nearest = ((at.x - rect.min.x - 15.0) / gap).round().max(0.0) as usize;
            self.heat_stop = nearest.min(last);
            self.hsv = to_hsv(self.react_color());
        }
        response.on_hover_cursor(CursorIcon::PointingHand);
        for (i, [r, g, b]) in self.book.heat.into_iter().enumerate() {
            let middle = rect.min + Vec2::new(15.0 + i as f32 * gap, 15.0);
            let stop = Rect::from_center_size(middle, Vec2::splat(28.0));
            let edge = match i == self.heat_stop {
                true => Stroke::new(3.0, ui.visuals().strong_text_color()),
                false => Stroke::new(1.0, Color32::from_gray(120)),
            };
            let fill = Color32::from_rgb(r, g, b);
            ui.painter().rect(stop, 5.0, fill, edge, StrokeKind::Inside);
        }
        ui.horizontal(|ui| {
            let mut new = self.book.heat;
            let smooth = blend(new[0], new[last]);
            let button = ui.add_enabled(new != smooth, egui::Button::new(t().heat_blend));
            if button.on_hover_text(t().heat_blend_hint).clicked() {
                new = smooth;
            }
            let button = egui::Button::new(t().heat_reset);
            if ui.add_enabled(new != HEAT_COLORS, button).clicked() {
                new = HEAT_COLORS;
            }
            if new != self.book.heat {
                self.book.heat = new;
                self.hsv = to_hsv(self.react_color());
            }
        });
    }

    fn reaction_shape(&mut self, ui: &mut egui::Ui) {
        let colored = self.has_color();
        let heat = self.is_heat();
        let r = &mut self.book.reaction;
        let moves = [Reaction::WAVE, Reaction::ROW, Reaction::HEAT].contains(&r.kind);
        let spreads = moves || r.kind == Reaction::GLOW;
        ui.add_enabled_ui(r.kind != Reaction::NONE, |ui| {
            if !heat {
                ui.add_enabled_ui(colored, |ui| ui.checkbox(&mut r.random, t().random));
            }
            ui.add_enabled_ui(moves, |ui| percent(ui, t().speed, &mut r.speed));
            ui.add_enabled_ui(spreads, |ui| percent(ui, t().range, &mut r.range));
            percent(ui, t().fade, &mut r.fade);
        });
    }

    fn palette(&mut self, ui: &mut egui::Ui) {
        ui.strong(t().palette);
        let enabled = self.can_choose();
        let chosen = match self.mode {
            Mode::Brush => Some(self.brush),
            Mode::React if enabled && (self.is_heat() || !self.book.reaction.random) => {
                Some(self.react_color())
            }
            _ => None,
        };
        let swatch = |ui: &mut egui::Ui, [r, g, b]: Rgb| {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
            let edge = match chosen == Some([r, g, b]) || response.hovered() && enabled {
                true => Stroke::new(2.0, ui.visuals().strong_text_color()),
                false => Stroke::new(1.0, ui.visuals().weak_text_color()),
            };
            let fill = Color32::from_rgb(r, g, b);
            ui.painter().rect(rect, 5.0, fill, edge, StrokeKind::Inside);
            response
        };
        let (mut wanted, mut remove) = (None, None);
        ui.horizontal(|ui| {
            for (name, color) in t().colors.into_iter().zip(PALETTE) {
                if swatch(ui, color).on_hover_text(name).clicked() {
                    wanted = Some(color);
                }
            }
        });
        for (row, colors) in self.book.palette.chunks(PALETTE.len()).enumerate() {
            ui.horizontal(|ui| {
                for (i, &color) in colors.iter().enumerate() {
                    let response = swatch(ui, color).on_hover_text(t().palette_remove);
                    if response.clicked() {
                        wanted = Some(color);
                    } else if response.secondary_clicked() {
                        remove = Some(row * PALETTE.len() + i);
                    }
                }
            });
        }
        if let Some(color) = wanted {
            self.choose(color);
        }

        let typing = ui.ctx().memory(|m| m.focused().is_some());
        let key = |ui: &egui::Ui, modifiers, key| {
            !typing && ui.input_mut(|i| i.consume_key(modifiers, key))
        };
        ui.horizontal(|ui| {
            // Без выделения пипетка тоже нужна: она отдаст цвет кисти.
            let ready = self.mode != Mode::React || self.has_color();
            let button = egui::Button::selectable(self.pipette, t().pipette);
            if ui.add_enabled(ready, button).clicked() || ready && key(ui, Modifiers::NONE, Key::I)
            {
                self.pipette = !self.pipette;
            }
            if !ready || self.pipette && key(ui, Modifiers::NONE, Key::Escape) {
                self.pipette = false;
            }

            let new = self.chosen();
            let mine = &self.book.palette;
            let fresh = !mine.contains(&new) && !PALETTE.contains(&new);
            let free = enabled && fresh && mine.len() < PALETTE_LIMIT;
            let button = ui.add_enabled(free, egui::Button::new(t().palette_add));
            if let Some(i) = remove {
                self.book.palette.remove(i);
                self.write();
            } else if button.clicked() {
                self.book.palette.push(new);
                self.write();
            }

            let shortcut = key(ui, Modifiers::COMMAND, Key::Z);
            let button = ui.add_enabled(!self.undo.is_empty(), egui::Button::new(t().undo));
            if (button.clicked() || shortcut)
                && let Some(old) = self.undo.pop()
            {
                self.book.current = old;
                self.selection_changed();
            }
        });
    }

    fn sets(&mut self, ui: &mut egui::Ui) {
        ui.strong(t().paintings);
        let mut load = None;
        let mut touched = false;
        egui::ScrollArea::vertical()
            .max_height(56.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if self.book.saved.is_empty() {
                    ui.weak(t().no_paintings);
                }
                let mut remove = None;
                for (name, colors) in &self.book.saved {
                    ui.horizontal(|ui| {
                        let current = *colors == self.book.current;
                        if ui.selectable_label(current, name).clicked() {
                            load = Some(colors.clone());
                        }
                        if self.delete.as_ref() == Some(name) {
                            if ui.button(t().delete_forever).clicked() {
                                remove = Some(name.clone());
                            }
                            if ui.button(t().keep).clicked() {
                                self.delete = None;
                            }
                        } else if ui.small_button(t().delete).clicked() {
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
                .hint_text(t().name)
                .char_limit(40)
                .desired_width(200.0);
            ui.add(field);
            let name = self.name.trim().to_string();
            let text = match self.book.saved.contains_key(&name) {
                true => t().overwrite,
                false => t().save,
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
            ui.colored_label(ui.visuals().error_fg_color, note.text());
        }
        match live {
            Live::Ready | Live::Shown if self.mode == Mode::React && !self.reactions => {
                ui.weak(t().react_old)
            }
            Live::Ready | Live::Shown
                if self.mode == Mode::React && self.is_heat() && !self.heat_colors =>
            {
                ui.weak(t().heat_old)
            }
            Live::Offline => ui.weak(t().offline),
            Live::Stock => ui.weak(t().stock),
            Live::Ready => return ui.button(t().show).clicked(),
            Live::Shown => ui.weak(t().shown),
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
            .map(|e| Note::Unsaved(e.to_string()));
    }
}

/// Середина клавиши в единицах прошивки, где ширина клавиши равна 10.
fn middle(led: &Led) -> (i32, i32) {
    let x = (led.x + led.w / 2.0) * 10.0;
    (x.round() as i32, (led.y * 12.0).round() as i32)
}

fn color([h, s, v]: [u8; 3]) -> Color32 {
    let part = |x: u8| x as f32 / 255.0;
    Hsva::new(part(h), part(s), part(v), 1.0).into()
}

fn to_hsv([r, g, b]: Rgb) -> [u8; 3] {
    let hsva = Hsva::from(Color32::from_rgb(r, g, b));
    [hsva.h, hsva.s, hsva.v].map(|x| (x * 255.0).round() as u8)
}

/// Ровный переход от первого цвета до последнего.
fn blend(from: Rgb, to: Rgb) -> HeatColors {
    let last = HEAT_COLORS.len() - 1;
    std::array::from_fn(|n| {
        std::array::from_fn(|i| {
            let sum = from[i] as usize * (last - n) + to[i] as usize * n;
            ((sum + last / 2) / last) as u8
        })
    })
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
    use egui::{Event, PointerButton, pos2};

    /// Полосы цвета: оттенок и насыщенность.
    const HUE: f32 = 364.0;
    const SATURATION: f32 = 400.0;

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

        fn selecting(name: &str) -> Self {
            let mut bench = Self::new(name);
            bench.painter.set_mode(Mode::Select);
            bench
        }

        fn color(&self, label: &str) -> Rgb {
            let i = self.painter.leds.iter().position(|l| l.label == label);
            self.painter.book.current[i.unwrap()]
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
        let mut b = Bench::selecting("select");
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
        let mut b = Bench::selecting("shift");
        b.click("Q", Modifiers::NONE);
        b.click("D", Modifiers::SHIFT);
        assert_eq!(b.selected(), ["Q", "W", "E", "A", "S", "D"]);
        // Отсчёт остаётся от первой клавиши, в том числе в обратную сторону.
        b.click("1", Modifiers::SHIFT);
        assert_eq!(b.selected(), ["1", "Q"]);
        b.click("P", Modifiers::COMMAND);
        b.click("O", Modifiers::COMMAND | Modifiers::SHIFT);
        assert_eq!(b.selected(), ["1", "Q", "O", "P"]);
        assert!(b.drag(
            Modifiers::NONE,
            pos2(400.0, SATURATION),
            pos2(200.0, SATURATION)
        ));
        let painted = b.painter.book.current.iter().filter(|c| **c != [255; 3]);
        assert_eq!(painted.count(), 4);
    }

    #[test]
    fn picker_paints_selection_as_one_undoable_edit() {
        let mut b = Bench::selecting("picker");
        let picker = (pos2(400.0, SATURATION), pos2(200.0, SATURATION));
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
        let mut b = Bench::selecting("hue");
        b.click("Esc", Modifiers::NONE);
        b.drag(Modifiers::NONE, pos2(300.0, HUE), pos2(222.0, HUE));
        let [red, green, blue] = b.painter.book.current[0];
        assert!(
            green > 200 && red < 120 && blue < 150,
            "{red} {green} {blue}"
        );
    }

    #[test]
    fn closing_window_saves_painting() {
        let mut b = Bench::selecting("close");
        b.click("W", Modifiers::NONE);
        b.drag(
            Modifiers::NONE,
            pos2(400.0, SATURATION),
            pos2(200.0, SATURATION),
        );
        let (path, want) = (b.painter.path.clone(), b.painter.book.clone());
        drop(std::mem::replace(
            &mut b.painter,
            Painter::new("нет".into()),
        ));
        assert_eq!(Paintings::load(&path), (want, None));
    }

    #[test]
    fn reaction_is_set_and_shown_without_touching_colors() {
        let mut b = Bench::new("react");
        b.painter.set_mode(Mode::React);
        let before = b.painter.book.current.clone();
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        // Реакция выключена: щелчок ничего не меняет.
        b.click("W", Modifiers::NONE);
        assert_eq!(b.painter.reaction(), Reaction::default());
        // Кнопки видов стоят в ряд, вторая и дальше включают реакцию.
        let row = 338.0;
        let changed = (30..300).step_by(15).any(|x| {
            let at = pos2(x as f32, row);
            b.drag(Modifiers::NONE, at, at)
        });
        assert!(changed);
        b.painter.book.reaction.kind = Reaction::WAVE;
        // Полоса оттенка меняет цвет реакции, а не клавиш.
        b.painter.book.reaction.color = [255, 0, 0];
        b.painter.hsv = to_hsv([255, 0, 0]);
        assert!(b.drag(Modifiers::NONE, pos2(300.0, HUE), pos2(222.0, HUE)));
        let [red, green, _] = b.painter.reaction().color;
        assert!(green > 200 && red < 120);
        b.click("G", Modifiers::NONE);
        assert!(
            b.painter
                .preview
                .alive(&b.painter.book.reaction, Instant::now())
        );
        wait(60);
        let g = b.painter.leds.iter().position(|l| l.label == "G").unwrap();
        let shown = b.painter.preview.apply(
            &b.painter.book.reaction,
            &HEAT_COLORS,
            g,
            Instant::now(),
            [255; 3],
        );
        assert_ne!(shown, [255; 3]);
        assert_eq!(b.painter.book.current, before);
        assert!(b.painter.undo.is_empty() && b.selected().is_empty());
    }

    #[test]
    fn pipette_takes_the_exact_color_of_a_key() {
        let mut b = Bench::new("pipette");
        let odd = [13, 57, 201]; // полосы такой цвет округляют
        let g = b.painter.leds.iter().position(|l| l.label == "G").unwrap();
        b.painter.book.current[g] = odd;
        let start = b.painter.book.current.clone();

        // Кисть: щелчок пипеткой ничего не красит, следующий уже красит.
        let press = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        b.frame(Live::Shown, Modifiers::NONE, vec![press(Key::I)]);
        assert!(b.painter.pipette);
        b.frame(Live::Shown, Modifiers::NONE, vec![press(Key::Escape)]);
        assert!(!b.painter.pipette);
        b.painter.pipette = true;
        b.click("G", Modifiers::NONE);
        assert_eq!((b.painter.brush, b.painter.pipette), (odd, false));
        assert_eq!(b.painter.book.current, start);
        assert!(b.painter.undo.is_empty());
        b.click("W", Modifiers::NONE);
        assert_eq!(b.color("W"), odd);

        // Выделение: цвет получают выделенные клавиши, выделение остаётся.
        b.painter.set_mode(Mode::Select);
        b.click("A", Modifiers::NONE);
        b.painter.pipette = true;
        b.click("G", Modifiers::NONE);
        assert_eq!((b.color("A"), b.selected()), (odd, vec!["A"]));
        assert_eq!(b.painter.chosen(), odd);

        // Без выделения цвет достаётся кисти.
        b.painter.set_mode(Mode::Select);
        b.painter.brush = [0; 3];
        b.painter.pipette = true;
        b.click("G", Modifiers::NONE);
        assert!(b.painter.mode == Mode::Brush && b.painter.brush == odd);

        // Реакция.
        b.painter.set_mode(Mode::React);
        b.painter.book.reaction.kind = Reaction::WAVE;
        b.painter.book.reaction.random = true;
        b.painter.pipette = true;
        b.click("G", Modifiers::NONE);
        let r = b.painter.reaction();
        assert_eq!((r.color, r.random), (odd, false));
        assert!(!b.painter.preview.alive(&r, Instant::now()));
    }

    #[test]
    fn heat_colors_are_set_one_by_one_and_blended() {
        let mut b = Bench::new("heat");
        b.painter.set_mode(Mode::React);
        b.painter.book.reaction.kind = Reaction::HEAT;
        let click = |b: &mut Bench, x, y| b.drag(Modifiers::NONE, pos2(x, y), pos2(x, y));
        // Щелчок по полосе только выбирает цвет.
        let y = (456..500)
            .step_by(4)
            .map(|y| y as f32)
            .find(|&y| {
                assert!(!click(&mut b, 403.0, y), "{y}");
                b.painter.heat_stop == 4
            })
            .unwrap();
        assert_eq!(b.painter.chosen(), HEAT_COLORS[4]);
        // Готовый цвет достаётся выбранному, остальные не меняются.
        b.painter.choose([0, 255, 0]);
        assert_eq!(b.painter.heat()[4], [0, 255, 0]);
        assert_eq!(b.painter.heat()[..4], HEAT_COLORS[..4]);
        // Полоса оттенка тоже меняет его, а цвет других реакций не трогает.
        assert!(b.drag(Modifiers::NONE, pos2(300.0, HUE), pos2(222.0, HUE)));
        assert_ne!(b.painter.heat()[4], [0, 255, 0]);
        assert_eq!(b.painter.reaction().color, [255; 3]);
        // Пипетка.
        b.painter.pipette = true;
        b.click("G", Modifiers::NONE);
        assert_eq!(b.painter.heat()[4], [255; 3]);
        // Кнопка плавного перехода стоит сразу под полосой.
        assert!(
            (20..60)
                .step_by(4)
                .any(|down| click(&mut b, 40.0, y + down as f32))
        );
        assert_eq!(b.painter.heat(), blend([0, 0, 40], [255; 3]));
        assert!(b.painter.book.current.iter().all(|c| *c == [255; 3]));
        assert!(b.painter.undo.is_empty());
        assert_eq!(blend([0, 0, 0], [200, 100, 4])[2], [100, 50, 2]);
        assert_eq!(b.color("G"), [255; 3]);
    }

    #[test]
    fn own_colors_are_kept_in_the_palette() {
        let mut b = Bench::new("palette");
        // Кнопка сохранения стоит в ряду с пипеткой, сразу под готовыми цветами.
        let found = (460..870).step_by(20).any(|x| {
            b.painter.brush = [13, 57, 201];
            let at = pos2(x as f32, 368.0);
            b.drag(Modifiers::NONE, at, at);
            !b.painter.book.palette.is_empty()
        });
        assert!(found);
        assert_eq!(b.painter.book.palette, [[13, 57, 201]]);
        let (saved, note) = Paintings::load(&b.painter.path);
        assert_eq!((saved.palette, note), (vec![[13, 57, 201]], None));
    }

    #[test]
    fn brush_paints_each_clicked_key() {
        let mut b = Bench::new("brush");
        for key in ["W", "P", "Esc"] {
            b.click(key, Modifiers::NONE);
            assert_eq!(b.color(key), [255, 0, 0], "{key}");
        }
        assert_eq!(b.color("Q"), [255; 3]);
        assert!(b.selected().is_empty());
        assert_eq!(b.painter.undo.len(), 3);
        // Повторный щелчок ничего не меняет и отмену не засоряет.
        b.click("W", Modifiers::NONE);
        assert_eq!(b.painter.undo.len(), 3);
    }

    #[test]
    fn brush_stroke_covers_skipped_keys_as_one_edit() {
        let mut b = Bench::new("stroke");
        let (from, to) = (b.key("Q"), b.key("T"));
        assert!(b.drag(Modifiers::NONE, from, to));
        for key in ["Q", "W", "E", "R", "T"] {
            assert_eq!(b.color(key), [255, 0, 0], "{key}");
        }
        assert_eq!(b.color("Y"), [255; 3]);
        assert_eq!(b.painter.undo.len(), 1);
        // Следующий мазок не тянется от конца прошлого.
        b.click("Z", Modifiers::NONE);
        assert_eq!(b.color("D"), [255; 3]);
        assert_eq!(b.painter.undo.len(), 2);
    }

    #[test]
    fn brush_color_comes_from_bars_and_right_click() {
        let mut b = Bench::new("take");
        let bars = (pos2(300.0, HUE), pos2(222.0, HUE));
        assert!(!b.drag(Modifiers::NONE, bars.0, bars.1), "клавиши те же");
        b.click("W", Modifiers::NONE);
        let green = b.color("W");
        assert!(green[1] > 200 && green[0] < 120, "{green:?}");

        b.painter.take([0, 0, 255]);
        let at = b.key("W");
        for pressed in [true, false] {
            let press = Event::PointerButton {
                pos: at,
                button: PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            let events = vec![Event::PointerMoved(at), press];
            assert!(!b.frame(Live::Shown, Modifiers::NONE, events).changed);
        }
        assert_eq!(b.painter.brush, green);
        b.click("E", Modifiers::NONE);
        assert_eq!(b.color("E"), green);
    }
}
