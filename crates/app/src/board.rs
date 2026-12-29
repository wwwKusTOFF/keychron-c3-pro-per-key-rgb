//! Где на Keychron C3 Pro ANSI RGB находится каждый светодиод. Размеры в ширинах клавиши.

use crate::lang::Texts;
use kb_proto::Rgb;

pub const LEDS: usize = 99;
/// Светодиоды 0–86 под клавишами, остальные по бокам.
pub const KEYS: usize = 87;
pub const WIDTH: f32 = 19.25;
pub const HEIGHT: f32 = 6.25;
/// Место слева под боковую полосу.
const SIDE: f32 = 0.5;

pub struct Led {
    pub label: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
}

impl Led {
    /// Подпись на клавише. `label` служит именем и от языка не зависит.
    pub fn text(&self, t: &Texts) -> &'static str {
        match self.label {
            "Space" => t.key_space,
            "Light" => t.key_light,
            label => label,
        }
    }
}

/// Ряд: подпись и ширина. Пустая подпись означает промежуток.
type Row = &'static [(&'static str, f32)];

#[rustfmt::skip]
const ROWS: [(f32, Row); 6] = [
    (
        0.0,
        &[
            ("Esc", 1.0), ("", 1.0),
            ("F1", 1.0), ("F2", 1.0), ("F3", 1.0), ("F4", 1.0), ("", 0.5),
            ("F5", 1.0), ("F6", 1.0), ("F7", 1.0), ("F8", 1.0), ("", 0.5),
            ("F9", 1.0), ("F10", 1.0), ("F11", 1.0), ("F12", 1.0), ("", 0.25),
            ("PrtSc", 1.0), ("Scr", 1.0), ("Light", 1.0),
        ],
    ),
    (
        1.25,
        &[
            ("`", 1.0), ("1", 1.0), ("2", 1.0), ("3", 1.0), ("4", 1.0), ("5", 1.0), ("6", 1.0),
            ("7", 1.0), ("8", 1.0), ("9", 1.0), ("0", 1.0), ("-", 1.0), ("=", 1.0),
            ("Backspace", 2.0), ("", 0.25), ("Ins", 1.0), ("Home", 1.0), ("PgUp", 1.0),
        ],
    ),
    (
        2.25,
        &[
            ("Tab", 1.5), ("Q", 1.0), ("W", 1.0), ("E", 1.0), ("R", 1.0), ("T", 1.0), ("Y", 1.0),
            ("U", 1.0), ("I", 1.0), ("O", 1.0), ("P", 1.0), ("[", 1.0), ("]", 1.0),
            ("\\", 1.5), ("", 0.25), ("Del", 1.0), ("End", 1.0), ("PgDn", 1.0),
        ],
    ),
    (
        3.25,
        &[
            ("Caps", 1.75), ("A", 1.0), ("S", 1.0), ("D", 1.0), ("F", 1.0), ("G", 1.0),
            ("H", 1.0), ("J", 1.0), ("K", 1.0), ("L", 1.0), (";", 1.0), ("'", 1.0),
            ("Enter", 2.25),
        ],
    ),
    (
        4.25,
        &[
            ("Shift", 2.25), ("Z", 1.0), ("X", 1.0), ("C", 1.0), ("V", 1.0), ("B", 1.0),
            ("N", 1.0), ("M", 1.0), (",", 1.0), (".", 1.0), ("/", 1.0), ("Shift", 2.75),
            ("", 1.25), ("↑", 1.0),
        ],
    ),
    (
        5.25,
        &[
            ("Ctrl", 1.25), ("Win", 1.25), ("Alt", 1.25), ("Space", 6.25), ("Alt", 1.25),
            ("Win", 1.25), ("Fn", 1.25), ("Ctrl", 1.25), ("", 0.25),
            ("←", 1.0), ("↓", 1.0), ("→", 1.0),
        ],
    ),
];

/// Клавиши идут в том порядке, в каком их нумерует прошивка, боковые полосы сверху вниз.
/// Для отправки в клавиатуру порядок меняет [`to_wire`].
pub fn leds() -> Vec<Led> {
    let mut out = Vec::with_capacity(LEDS);
    for (y, row) in ROWS {
        let mut x = SIDE;
        for &(label, w) in row {
            if !label.is_empty() {
                out.push(Led { label, x, y, w });
            }
            x += w;
        }
    }
    for x in [0.0, WIDTH - 0.3] {
        for (y, _) in ROWS {
            let (label, w) = ("", 0.3);
            out.push(Led { label, x, y, w });
        }
    }
    out
}

/// Порядок для клавиатуры. Правая полоса в ней подключена снизу вверх,
/// хотя в описании QMK записана сверху вниз.
pub fn to_wire(colors: &[Rgb]) -> Vec<Rgb> {
    let mut out = colors.to_vec();
    if let Some(right) = out.get_mut(LEDS - ROWS.len()..) {
        right.reverse();
    }
    out
}

/// Название на нужном языке и номера светодиодов.
pub type Group = (fn(&Texts) -> &'static str, Vec<usize>);

/// Быстрое выделение.
pub fn groups() -> Vec<Group> {
    let leds = leds();
    let by = |test: &dyn Fn(&str) -> bool| (0..KEYS).filter(|&i| test(leds[i].label)).collect();
    let one = |s: &str, test: fn(&u8) -> bool| s.len() == 1 && s.bytes().all(|b| test(&b));
    vec![
        (|t| t.all, (0..LEDS).collect()),
        (|t| t.letters, by(&|s| one(s, u8::is_ascii_uppercase))),
        (|t| t.digits, by(&|s| one(s, u8::is_ascii_digit))),
        (
            |_| "F1–F12",
            by(&|s| s.len() > 1 && s.starts_with('F') && s != "Fn"),
        ),
        (|_| "WASD", by(&|s| ["W", "A", "S", "D"].contains(&s))),
        (|t| t.arrows, by(&|s| ["↑", "←", "↓", "→"].contains(&s))),
        (|t| t.sides, (KEYS..LEDS).collect()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_right_side_is_wired_upwards() {
        let drawn: Vec<Rgb> = (0..LEDS as u8).map(|i| [i, 0, 0]).collect();
        let wire = to_wire(&drawn);
        assert_eq!(wire[..93], drawn[..93]);
        let right: Vec<u8> = wire[93..].iter().map(|c| c[0]).collect();
        assert_eq!(right, [98, 97, 96, 95, 94, 93]);
        assert_eq!(leds()[93].y, 0.0);
    }

    /// Номера сверены с описанием клавиатуры в QMK.
    #[test]
    #[rustfmt::skip]
    fn numbering_matches_firmware() {
        let leds = leds();
        assert_eq!(leds.len(), LEDS);
        for (i, label) in [
            (0, "Esc"), (12, "F12"), (13, "PrtSc"), (16, "`"), (29, "Backspace"), (33, "Tab"),
            (46, "\\"), (50, "Caps"), (62, "Enter"), (63, "Shift"), (74, "Shift"), (75, "↑"),
            (76, "Ctrl"), (79, "Space"), (84, "←"), (86, "→"), (87, ""),
        ] {
            assert_eq!(leds[i].label, label, "{i}");
        }
        for (i, x) in [(13, 15.25), (29, 13.0), (49, 17.25), (74, 12.25), (75, 16.25), (83, 13.75)] {
            assert_eq!(leds[i].x - SIDE, x, "{i}");
        }
        let sizes: Vec<_> = groups().iter().map(|g| g.1.len()).collect();
        assert_eq!(sizes, [99, 26, 10, 12, 4, 4, 12]);
    }
}
