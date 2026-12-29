//! Протокол VIA для Keychron C3 Pro RGB. Без доступа к железу.

use serde::{Deserialize, Serialize};

pub const VID: u16 = 0x3434;
pub const PID: u16 = 0x0433;
pub const USAGE_PAGE: u16 = 0xFF60;
pub const USAGE: u16 = 0x61;

pub const PACKET: usize = 32;
/// Заголовок ответа с буфером: команда, смещение (2 байта), размер.
pub const MAX_CHUNK: usize = PACKET - 4;
pub const ROWS: usize = 6;
pub const COLS: usize = 17;
pub const UNHANDLED: u8 = 0xFF;

const RGB_MATRIX: u8 = 3;
/// Канал команд прошивки keychorn, см. firmware/keychorn/per_key.h.
const PER_KEY: u8 = 0;
/// Сколько цветов помещается в один пакет после заголовка из 5 байт.
pub const MAX_COLORS: usize = (PACKET - 5) / 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    Brightness = 1,
    Effect = 2,
    Speed = 3,
    Color = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Query {
    ProtocolVersion,
    LayoutOptions,
    Light(Light),
    MacroCount,
    MacroSize,
    MacroBuffer {
        offset: u16,
        len: u8,
    },
    LayerCount,
    Keymap {
        offset: u16,
        len: u8,
    },
    /// Есть ли в прошивке «свои цвета». Заводская отвечает отказом.
    PerKeyInfo,
    Colors {
        first: u8,
        count: u8,
    },
}

impl Query {
    /// Пакет запроса и длина начала, которое клавиатура обязана повторить в ответе.
    pub fn encode(self) -> ([u8; PACKET], usize) {
        let buffer = |cmd, offset: u16, len: u8| {
            assert!(len as usize <= MAX_CHUNK);
            let [hi, lo] = offset.to_be_bytes();
            vec![cmd, hi, lo, len]
        };
        let head = match self {
            Query::ProtocolVersion => vec![0x01],
            Query::LayoutOptions => vec![0x02, 0x02],
            Query::Light(v) => vec![0x08, RGB_MATRIX, v as u8],
            Query::MacroCount => vec![0x0C],
            Query::MacroSize => vec![0x0D],
            Query::MacroBuffer { offset, len } => buffer(0x0E, offset, len),
            Query::LayerCount => vec![0x11],
            Query::Keymap { offset, len } => buffer(0x12, offset, len),
            Query::PerKeyInfo => vec![0x08, PER_KEY, 0x01],
            Query::Colors { first, count } => {
                assert!(count as usize <= MAX_COLORS);
                vec![0x08, PER_KEY, 0x02, first, count]
            }
        };
        let mut packet = [0; PACKET];
        packet[..head.len()].copy_from_slice(&head);
        (packet, head.len())
    }
}

/// Изменение подсветки. Действует сразу, но живёт до отключения питания,
/// пока не отправлен [`save_lighting`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Brightness(u8),
    /// 0 выключает подсветку.
    Effect(u8),
    Speed(u8),
    Color {
        hue: u8,
        saturation: u8,
    },
}

impl Change {
    pub fn encode(self) -> ([u8; PACKET], usize) {
        let (id, a, b) = match self {
            Change::Brightness(v) => (Light::Brightness, v, 0),
            Change::Effect(v) => (Light::Effect, v, 0),
            Change::Speed(v) => (Light::Speed, v, 0),
            Change::Color { hue, saturation } => (Light::Color, hue, saturation),
        };
        let mut packet = [0; PACKET];
        packet[..5].copy_from_slice(&[0x07, RGB_MATRIX, id as u8, a, b]);
        (packet, 5)
    }
}

/// Записывает текущую подсветку в постоянную память. Её ресурс ограничен.
pub fn save_lighting() -> ([u8; PACKET], usize) {
    let mut packet = [0; PACKET];
    packet[..2].copy_from_slice(&[0x09, RGB_MATRIX]);
    (packet, 2)
}

pub type Rgb = [u8; 3];

/// Меняет цвета светодиодов подряд, начиная с `first`, без записи в память.
pub fn set_colors(first: u8, colors: &[Rgb]) -> ([u8; PACKET], usize) {
    assert!(colors.len() <= MAX_COLORS);
    let mut packet = [0; PACKET];
    packet[..5].copy_from_slice(&[0x07, PER_KEY, 0x02, first, colors.len() as u8]);
    let bytes = colors.as_flattened();
    packet[5..5 + bytes.len()].copy_from_slice(bytes);
    (packet, 5 + bytes.len())
}

/// Записывает свои цвета в постоянную память. Её ресурс ограничен.
pub fn save_colors() -> ([u8; PACKET], usize) {
    let mut packet = [0; PACKET];
    packet[..2].copy_from_slice(&[0x09, PER_KEY]);
    (packet, 2)
}

/// Возможности прошивки keychorn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerKey {
    pub leds: u8,
    /// Номер эффекта «Свои цвета».
    pub effect: u8,
}

impl PerKey {
    /// `None`, если это не наша прошивка или её версия незнакома.
    pub fn parse(data: &[u8]) -> Option<Self> {
        match *data {
            [b'K', b'C', 1, leds, effect, ..] if leds > 0 && effect > 0 => {
                Some(Self { leds, effect })
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lighting {
    pub brightness: u8,
    pub effect: u8,
    pub speed: u8,
    pub hue: u8,
    pub saturation: u8,
}

/// Полный снимок настроек, которые можно прочитать через VIA.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub format: u32,
    pub vid: u16,
    pub pid: u16,
    pub protocol: u16,
    pub layout_options: u32,
    pub lighting: Lighting,
    /// `layers[слой][ряд][столбец]`: коды клавиш QMK.
    pub layers: Vec<Vec<Vec<u16>>>,
    pub macro_count: u8,
    pub macros: Vec<u8>,
}

pub fn parse_layers(bytes: &[u8]) -> Vec<Vec<Vec<u16>>> {
    let (pairs, _) = bytes.as_chunks::<2>();
    let keys: Vec<u16> = pairs.iter().map(|b| u16::from_be_bytes(*b)).collect();
    let (rows, _) = keys.as_chunks::<COLS>();
    let (layers, _) = rows.as_chunks::<ROWS>();
    layers
        .iter()
        .map(|layer| layer.iter().map(|row| row.to_vec()).collect())
        .collect()
}

/// Порядок взят из исходников QMK; с заводской прошивкой ещё не сверен глазами.
pub const EFFECTS: [&str; 23] = [
    "Выключено",
    "Один цвет",
    "Дыхание",
    "Цветная спираль",
    "Смена цвета",
    "Радуга слева направо",
    "Радуга сверху вниз",
    "Радужный шеврон",
    "Радуга от центра",
    "Радуга от двух центров",
    "Вертушка",
    "Спираль",
    "Двойной маяк",
    "Радужный маяк",
    "Цветные капли",
    "Пиксельный дождь",
    "Тепловая карта",
    "Цифровой дождь",
    "Отклик клавиши",
    "Широкий отклик",
    "Отклик крестом",
    "Всплеск",
    "Одноцветный всплеск",
];

pub fn effect_name(id: u8) -> &'static str {
    EFFECTS.get(id as usize).copied().unwrap_or("Неизвестный")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_queries() {
        let (p, n) = Query::Keymap {
            offset: 0x0198,
            len: 28,
        }
        .encode();
        assert_eq!((&p[..5], n), (&[0x12, 0x01, 0x98, 28, 0][..], 4));
        let (p, n) = Query::Light(Light::Color).encode();
        assert_eq!((&p[..4], n), (&[0x08, 3, 4, 0][..], 3));
    }

    #[test]
    fn encodes_lighting_changes() {
        let color = Change::Color {
            hue: 85,
            saturation: 200,
        };
        assert_eq!(color.encode().0[..6], [0x07, 3, 4, 85, 200, 0]);
        assert_eq!(Change::Effect(0).encode().0[..4], [0x07, 3, 2, 0]);
        assert_eq!(Change::Brightness(204).encode().0[..4], [0x07, 3, 1, 204]);
        assert_eq!(save_lighting().0[..3], [0x09, 3, 0]);
    }

    #[test]
    fn encodes_per_key_commands() {
        let (p, n) = set_colors(97, &[[1, 2, 3], [4, 5, 6]]);
        assert_eq!(p[..12], [7, 0, 2, 97, 2, 1, 2, 3, 4, 5, 6, 0]);
        assert_eq!((n, MAX_COLORS), (11, 9));
        assert_eq!(set_colors(0, &[[9; 3]; MAX_COLORS]).1, PACKET);
        assert_eq!(save_colors().0[..3], [9, 0, 0]);
        let info = PerKey {
            leds: 99,
            effect: 23,
        };
        assert_eq!(PerKey::parse(b"KC\x01\x63\x17\0"), Some(info));
        assert_eq!(PerKey::parse(b"KC\x02\x63\x17\0"), None);
        assert_eq!(PerKey::parse(&[0; 5]), None);
    }

    #[test]
    fn layers_are_big_endian_and_shaped() {
        let mut raw = vec![0; ROWS * COLS * 2 * 2];
        let at = (ROWS * COLS + COLS + 3) * 2;
        raw[at..at + 2].copy_from_slice(&[0x52, 0x23]);
        let layers = parse_layers(&raw);
        assert_eq!(
            (layers.len(), layers[0].len(), layers[0][0].len()),
            (2, ROWS, COLS)
        );
        assert_eq!(layers[1][1][3], 0x5223);
    }

    #[test]
    fn effect_names_are_bounded() {
        assert_eq!(effect_name(14), "Цветные капли");
        assert_eq!(effect_name(200), "Неизвестный");
    }
}
