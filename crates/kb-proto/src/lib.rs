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
    Reaction,
    Frames,
    Heat,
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
            Query::Reaction => vec![0x08, PER_KEY, 0x03],
            Query::Frames => vec![0x08, PER_KEY, 0x04],
            Query::Heat => vec![0x08, PER_KEY, 0x07],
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

/// Записывает свои цвета и реакцию в постоянную память. Её ресурс ограничен.
pub fn save_colors() -> ([u8; PACKET], usize) {
    let mut packet = [0; PACKET];
    packet[..2].copy_from_slice(&[0x09, PER_KEY]);
    (packet, 2)
}

/// Как подсветка отвечает на нажатие. Смысл чисел описан в firmware/keychorn/reaction.c.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reaction {
    pub kind: u8,
    /// Каждому нажатию свой цвет.
    pub random: bool,
    pub color: Rgb,
    pub speed: u8,
    pub range: u8,
    pub fade: u8,
}

impl Default for Reaction {
    fn default() -> Self {
        Self {
            kind: Self::NONE,
            random: false,
            color: [255; 3],
            speed: 100,
            range: 60,
            fade: 50,
        }
    }
}

impl Reaction {
    pub const NONE: u8 = 0;
    pub const FLASH: u8 = 1;
    pub const WAVE: u8 = 2;
    pub const GLOW: u8 = 3;
    pub const ROW: u8 = 4;
    pub const HEAT: u8 = 5;

    pub fn parse(data: &[u8]) -> Option<Self> {
        match *data {
            [
                kind @ ..=Self::HEAT,
                random @ ..=1,
                r,
                g,
                b,
                speed,
                range,
                fade,
                ..,
            ] => Some(Self {
                kind,
                random: random == 1,
                color: [r, g, b],
                speed,
                range,
                fade,
            }),
            _ => None,
        }
    }

    /// Меняет реакцию без записи в память.
    pub fn encode(self) -> ([u8; PACKET], usize) {
        let [r, g, b] = self.color;
        command(
            0x03,
            &[
                self.kind,
                self.random as u8,
                r,
                g,
                b,
                self.speed,
                self.range,
                self.fade,
            ],
        )
    }
}

/// Цвета жара от холодной клавиши до раскалённой.
pub type HeatColors = [Rgb; 5];

/// Те же цвета стоят в firmware/keychorn/reaction.c.
pub const HEAT_COLORS: HeatColors = [
    [0, 0, 40],
    [70, 0, 130],
    [170, 0, 50],
    [255, 15, 0],
    [255, 130, 25],
];

/// Меняет цвета жара без записи в память.
pub fn set_heat(colors: &HeatColors) -> ([u8; PACKET], usize) {
    command(0x07, colors.as_flattened())
}

fn command(id: u8, data: &[u8]) -> ([u8; PACKET], usize) {
    let mut packet = [0; PACKET];
    packet[..3].copy_from_slice(&[0x07, PER_KEY, id]);
    packet[3..3 + data.len()].copy_from_slice(data);
    (packet, 3 + data.len())
}

/// Кадр своей анимации в том виде, в каком он лежит в клавиатуре.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Не ноль.
    pub ms: u16,
    /// Плавно перейти в следующий кадр.
    pub smooth: bool,
    pub colors: Vec<Rgb>,
}

pub const FRAME_LEDS: usize = 99;
const FRAME_SIZE: usize = 304;
/// Перед кадрами лежит заголовок, его пишет сама прошивка.
const FRAMES_START: u32 = 16;
const FRAMES_CHUNK: usize = 24;

/// Команды записи кадров по порядку. Последняя проверяет запись и включает анимацию.
pub fn write_frames(frames: &[Frame]) -> Vec<([u8; PACKET], usize)> {
    let mut bytes = Vec::with_capacity(frames.len() * FRAME_SIZE);
    for frame in frames {
        assert_eq!(frame.colors.len(), FRAME_LEDS);
        bytes.extend(frame.ms.to_le_bytes());
        bytes.extend([frame.smooth as u8, 0]);
        bytes.extend(frame.colors.as_flattened());
        bytes.extend([0; 3]);
    }
    let mut out = Vec::new();
    for (i, part) in bytes.chunks(FRAMES_CHUNK).enumerate() {
        let at = FRAMES_START + (i * FRAMES_CHUNK) as u32;
        let mut data = at.to_le_bytes().to_vec();
        data.push(part.len() as u8);
        data.extend(part);
        out.push(command(0x05, &data));
    }
    let sum = bytes.iter().fold(2_166_136_261u32, |h, b| {
        (h ^ *b as u32).wrapping_mul(16_777_619)
    });
    let mut data = (frames.len() as u16).to_le_bytes().to_vec();
    data.extend(sum.to_le_bytes());
    out.push(command(0x06, &data));
    out
}

/// Клавиатура стирает уже после ответа и на секунду-другую замирает.
pub fn erase_frames() -> ([u8; PACKET], usize) {
    command(0x04, b"ERAS")
}

/// Возможности прошивки keychorn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerKey {
    pub leds: u8,
    /// Номер эффекта «Свои цвета».
    pub effect: u8,
    /// Номер эффекта «Своя анимация». Есть, если прошивка умеет реакцию и кадры.
    pub frames: Option<u8>,
    /// Настраиваются ли цвета жара.
    pub heat: bool,
}

impl PerKey {
    /// `None`, если это не наша прошивка или её версия незнакома.
    pub fn parse(data: &[u8]) -> Option<Self> {
        match *data {
            [b'K', b'C', 1, leds, effect, features, frames, ..] if leds > 0 && effect > 0 => {
                let frames = (features >= 1 && frames > 0).then_some(frames);
                Some(Self {
                    leds,
                    effect,
                    frames,
                    heat: features & 2 != 0,
                })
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
            frames: None,
            heat: false,
        };
        assert_eq!(PerKey::parse(b"KC\x01\x63\x17\0\0"), Some(info));
        let new = PerKey {
            frames: Some(24),
            ..info
        };
        assert_eq!(PerKey::parse(b"KC\x01\x63\x17\x01\x18"), Some(new));
        let heat = PerKey { heat: true, ..new };
        assert_eq!(PerKey::parse(b"KC\x01\x63\x17\x03\x18"), Some(heat));
        let (p, n) = set_heat(&HEAT_COLORS);
        assert_eq!(
            (&p[..6], &p[15..19], n),
            (&[7, 0, 7, 0, 0, 40][..], &[255, 130, 25, 0][..], 18)
        );
        assert_eq!(PerKey::parse(b"KC\x02\x63\x17\0\0"), None);
        assert_eq!(PerKey::parse(&[0; 5]), None);
    }

    #[test]
    fn reaction_round_trips() {
        let r = Reaction {
            kind: Reaction::ROW,
            random: true,
            color: [1, 2, 3],
            speed: 4,
            range: 5,
            fade: 6,
        };
        let (p, n) = r.encode();
        assert_eq!(
            (&p[..12], n),
            (&[7, 0, 3, 4, 1, 1, 2, 3, 4, 5, 6, 0][..], 11)
        );
        assert_eq!(Reaction::parse(&p[3..]), Some(r));
        assert_eq!(Reaction::parse(&[6, 0, 0, 0, 0, 0, 0, 0]), None);
    }

    #[test]
    fn frames_are_cut_into_packets() {
        let frame = Frame {
            ms: 0x0102,
            smooth: true,
            colors: vec![[7; 3]; FRAME_LEDS],
        };
        let packets = write_frames(&[frame.clone(), frame]);
        assert_eq!(packets.len(), 608usize.div_ceil(24) + 1);
        assert_eq!(
            packets[0].0[..13],
            [7, 0, 5, 16, 0, 0, 0, 24, 2, 1, 1, 0, 7]
        );
        assert_eq!(packets[1].0[3], 40);
        assert_eq!(packets.last().unwrap().0[..5], [7, 0, 6, 2, 0]);
        assert_eq!(erase_frames().0[..8], *b"\x07\0\x04ERAS\0");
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
