//! Поиск клавиатуры, обмен с ней и резервные копии.

pub mod backup;

use hidapi::{HidApi, HidDevice};
use kb_proto::*;
use std::fmt;
use std::time::{Duration, Instant};

const REPLY_TIMEOUT: Duration = Duration::from_millis(500);
const ERASE_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    NotFound,
    Hid(String),
    Timeout,
    /// Прошивка не знает эту команду.
    Unsupported,
    BadReply(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::NotFound => write!(f, "клавиатура не подключена"),
            Error::Hid(e) => write!(f, "ошибка USB: {e}"),
            Error::Timeout => write!(f, "клавиатура не ответила"),
            Error::Unsupported => write!(f, "прошивка не поддерживает команду"),
            Error::BadReply(what) => write!(f, "странный ответ: {what}"),
        }
    }
}

impl std::error::Error for Error {}

pub trait Transport {
    fn send(&mut self, packet: &[u8; PACKET]) -> Result<(), Error>;
    /// `None`, если за указанное время ничего не пришло.
    fn receive(&mut self, timeout: Duration) -> Result<Option<[u8; PACKET]>, Error>;
}

pub struct Usb(HidDevice);

impl Transport for Usb {
    fn send(&mut self, packet: &[u8; PACKET]) -> Result<(), Error> {
        let mut report = [0; PACKET + 1]; // первый байт: номер отчёта, у VIA это 0
        report[1..].copy_from_slice(packet);
        self.0.write(&report).map(drop).map_err(hid)
    }

    fn receive(&mut self, timeout: Duration) -> Result<Option<[u8; PACKET]>, Error> {
        let mut packet = [0; PACKET];
        match self
            .0
            .read_timeout(&mut packet, timeout.as_millis() as i32)
            .map_err(hid)?
        {
            0 => Ok(None),
            PACKET => Ok(Some(packet)),
            _ => Err(Error::BadReply("short packet")),
        }
    }
}

fn hid(e: hidapi::HidError) -> Error {
    Error::Hid(e.to_string())
}

/// Доступ к USB без опроса всех устройств: он занимает секунды.
pub fn usb() -> Result<HidApi, Error> {
    HidApi::disable_device_discovery();
    HidApi::new().map_err(hid)
}

pub struct Keyboard<T = Usb> {
    link: T,
}

impl Keyboard<Usb> {
    pub fn open(api: &mut HidApi) -> Result<Self, Error> {
        api.reset_devices().map_err(hid)?;
        api.add_devices(VID, PID).map_err(hid)?;
        let info = api
            .device_list()
            .find(|d| {
                (d.vendor_id(), d.product_id()) == (VID, PID)
                    && (d.usage_page(), d.usage()) == (USAGE_PAGE, USAGE)
            })
            .ok_or(Error::NotFound)?;
        Ok(Self::new(Usb(info.open_device(api).map_err(hid)?)))
    }
}

impl<T: Transport> Keyboard<T> {
    pub fn new(link: T) -> Self {
        Self { link }
    }

    /// Отправляет запрос и возвращает данные после повторённого заголовка.
    fn ask(&mut self, query: Query) -> Result<Vec<u8>, Error> {
        self.exchange(query.encode())
    }

    /// Меняет подсветку сразу, без записи в постоянную память.
    pub fn set(&mut self, change: Change) -> Result<(), Error> {
        self.exchange(change.encode())?;
        // Заводская прошивка при округлении теряет единицу яркости, keychorn нет.
        if let Change::Brightness(v @ 1..=254) = change
            && self.ask(Query::Light(Light::Brightness))?[0] < v
        {
            self.exchange(Change::Brightness(v + 1).encode())?;
        }
        Ok(())
    }

    pub fn save_lighting(&mut self) -> Result<(), Error> {
        self.exchange(kb_proto::save_lighting()).map(drop)
    }

    /// `None` на заводской прошивке.
    pub fn per_key(&mut self) -> Result<Option<PerKey>, Error> {
        match self.ask(Query::PerKeyInfo) {
            Ok(data) => Ok(PerKey::parse(&data)),
            Err(Error::Unsupported) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn colors(&mut self, leds: u8) -> Result<Vec<Rgb>, Error> {
        let mut out = Vec::with_capacity(leds as usize);
        while out.len() < leds as usize {
            let count = (leds as usize - out.len()).min(MAX_COLORS);
            let data = self.ask(Query::Colors {
                first: out.len() as u8,
                count: count as u8,
            })?;
            out.extend_from_slice(&data.as_chunks::<3>().0[..count]);
        }
        Ok(out)
    }

    /// Меняет цвета сразу, без записи в постоянную память.
    pub fn set_colors(&mut self, first: u8, colors: &[Rgb]) -> Result<(), Error> {
        for (i, part) in colors.chunks(MAX_COLORS).enumerate() {
            let at = first as usize + i * MAX_COLORS;
            let at = u8::try_from(at).map_err(|_| Error::BadReply("LED number"))?;
            self.exchange(kb_proto::set_colors(at, part))?;
        }
        Ok(())
    }

    /// Что сейчас стоит в клавиатуре. Есть только в прошивке с реакцией.
    pub fn reaction(&mut self) -> Result<Reaction, Error> {
        let data = self.ask(Query::Reaction)?;
        Reaction::parse(&data).ok_or(Error::BadReply("reaction"))
    }

    /// Меняет реакцию сразу, без записи в постоянную память.
    pub fn set_reaction(&mut self, reaction: Reaction) -> Result<(), Error> {
        self.exchange(reaction.encode()).map(drop)
    }

    pub fn heat(&mut self) -> Result<HeatColors, Error> {
        let data = self.ask(Query::Heat)?;
        Ok(std::array::from_fn(|i| data.as_chunks::<3>().0[i]))
    }

    /// Меняет цвета жара сразу, без записи в постоянную память.
    pub fn set_heat(&mut self, colors: &HeatColors) -> Result<(), Error> {
        self.exchange(kb_proto::set_heat(colors)).map(drop)
    }

    /// Сколько кадров готово к показу и сколько помещается. `None`, пока идёт стирание.
    pub fn frames(&mut self) -> Result<Option<(u16, u16)>, Error> {
        let d = self.ask(Query::Frames)?;
        let number = |i| u16::from_le_bytes([d[i], d[i + 1]]);
        Ok((d[0] != 2).then(|| (number(1), number(3))))
    }

    /// Стирает прежнюю анимацию и пишет новую. Пустой список только стирает.
    pub fn write_frames(&mut self, frames: &[Frame]) -> Result<(), Error> {
        self.exchange(erase_frames())?;
        let deadline = Instant::now() + ERASE_TIMEOUT;
        loop {
            match self.frames() {
                Ok(Some((_, max))) if frames.len() > max as usize => {
                    return Err(Error::BadReply("too many frames"));
                }
                Ok(Some(_)) => break,
                Ok(None) | Err(Error::Timeout) if Instant::now() < deadline => {}
                Ok(None) => return Err(Error::Timeout),
                Err(e) => return Err(e),
            }
        }
        if !frames.is_empty() {
            for packet in kb_proto::write_frames(frames) {
                self.exchange(packet)?;
            }
        }
        Ok(())
    }

    pub fn save_colors(&mut self) -> Result<(), Error> {
        self.exchange(kb_proto::save_colors()).map(drop)
    }

    fn exchange(&mut self, (packet, head): ([u8; PACKET], usize)) -> Result<Vec<u8>, Error> {
        self.link.send(&packet)?;
        let deadline = Instant::now() + REPLY_TIMEOUT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(Error::Timeout);
            }
            let Some(reply) = self.link.receive(left)? else {
                return Err(Error::Timeout);
            };
            if reply[..head] == packet[..head] {
                return Ok(reply[head..].to_vec());
            }
            if reply[0] == UNHANDLED && reply[1..head] == packet[1..head] {
                return Err(Error::Unsupported);
            }
            // Иначе это опоздавший ответ или ответ другой программе: ждём свой.
        }
    }

    fn read_buffer(
        &mut self,
        size: usize,
        query: impl Fn(u16, u8) -> Query,
    ) -> Result<Vec<u8>, Error> {
        let mut out = Vec::with_capacity(size);
        while out.len() < size {
            let len = (size - out.len()).min(MAX_CHUNK);
            let offset = u16::try_from(out.len()).map_err(|_| Error::BadReply("buffer size"))?;
            let data = self.ask(query(offset, len as u8))?;
            out.extend_from_slice(&data[..len]);
        }
        Ok(out)
    }

    pub fn protocol(&mut self) -> Result<u16, Error> {
        let d = self.ask(Query::ProtocolVersion)?;
        Ok(u16::from_be_bytes([d[0], d[1]]))
    }

    pub fn lighting(&mut self) -> Result<Lighting, Error> {
        let brightness = self.ask(Query::Light(Light::Brightness))?[0];
        let effect = self.ask(Query::Light(Light::Effect))?[0];
        let speed = self.ask(Query::Light(Light::Speed))?[0];
        let color = self.ask(Query::Light(Light::Color))?;
        Ok(Lighting {
            brightness,
            effect,
            speed,
            hue: color[0],
            saturation: color[1],
        })
    }

    pub fn snapshot(&mut self) -> Result<Snapshot, Error> {
        let protocol = self.protocol()?;
        let o = self.ask(Query::LayoutOptions)?;
        let layout_options = u32::from_be_bytes([o[0], o[1], o[2], o[3]]);
        let lighting = self.lighting()?;

        let layer_count = self.ask(Query::LayerCount)?[0] as usize;
        if !(1..=32).contains(&layer_count) {
            return Err(Error::BadReply("layer count"));
        }
        let keymap = self.read_buffer(layer_count * ROWS * COLS * 2, |offset, len| {
            Query::Keymap { offset, len }
        })?;

        let macro_count = self.ask(Query::MacroCount)?[0];
        let s = self.ask(Query::MacroSize)?;
        let macros = self
            .read_buffer(u16::from_be_bytes([s[0], s[1]]) as usize, |offset, len| {
                Query::MacroBuffer { offset, len }
            })?;

        Ok(Snapshot {
            format: 1,
            vid: VID,
            pid: PID,
            protocol,
            layout_options,
            lighting,
            layers: parse_layers(&keymap),
            macro_count,
            macros,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// Имитация клавиатуры: отвечает как VIA из памяти.
    #[derive(Default)]
    struct Fake {
        inbox: VecDeque<[u8; PACKET]>,
        silent: bool,
        unsupported: bool,
        colors: Vec<Rgb>,
        reaction: [u8; 8],
        heat: [u8; 15],
        /// Сколько ещё раз ответить, что идёт стирание.
        erasing: u8,
        frames: Vec<u8>,
        frame_count: u8,
        brightness: Option<u8>,
        /// Округляет яркость вниз, как заводская прошивка.
        rounds_down: bool,
    }

    fn keymap_byte(i: usize) -> u8 {
        (i % 251) as u8
    }

    impl Transport for Fake {
        fn send(&mut self, p: &[u8; PACKET]) -> Result<(), Error> {
            let mut r = *p;
            let at = u16::from_be_bytes([p[1], p[2]]) as usize;
            match p[0] {
                _ if self.silent => return Ok(()),
                _ if self.unsupported => r[0] = UNHANDLED,
                0x01 => r[1..3].copy_from_slice(&[0, 0x0C]),
                0x07 | 0x08 if p[1] == 0 && self.colors.is_empty() => r[0] = UNHANDLED,
                0x08 if p[1..3] == [0, 1] => {
                    r[3..8].copy_from_slice(&[b'K', b'C', 1, self.colors.len() as u8, 23])
                }
                0x07 | 0x08 if p[1..3] == [0, 2] => {
                    let mine = &mut self.colors[p[3] as usize..][..p[4] as usize];
                    let bytes = mine.as_flattened_mut();
                    let theirs = &mut r[5..5 + bytes.len()];
                    match p[0] {
                        0x07 => bytes.copy_from_slice(theirs),
                        _ => theirs.copy_from_slice(bytes),
                    }
                }
                0x07 if p[1..3] == [0, 3] => self.reaction.copy_from_slice(&p[3..11]),
                0x08 if p[1..3] == [0, 3] => r[3..11].copy_from_slice(&self.reaction),
                0x07 if p[1..3] == [0, 7] => self.heat.copy_from_slice(&p[3..18]),
                0x08 if p[1..3] == [0, 7] => r[3..18].copy_from_slice(&self.heat),
                0x07 if p[1..7] == *b"\0\x04ERAS" => {
                    (self.erasing, self.frame_count) = (3, 0);
                    self.frames.clear();
                }
                0x08 if p[1..3] == [0, 4] => {
                    let state = if self.erasing > 0 { 2 } else { 0 };
                    r[3..8].copy_from_slice(&[state, self.frame_count, 0, 0xAF, 1]);
                    self.erasing = self.erasing.saturating_sub(1);
                }
                0x07 if p[1..3] == [0, 5] => {
                    // Кадры идут подряд, сразу за заголовком, и только после стирания.
                    let at = u32::from_le_bytes([p[3], p[4], p[5], p[6]]) as usize;
                    assert_eq!((at, self.erasing), (16 + self.frames.len(), 0));
                    self.frames.extend(&p[8..8 + p[7] as usize]);
                }
                0x07 if p[1..3] == [0, 6] => self.frame_count = p[3],
                0x07 if p[1..3] == [3, 1] => {
                    let lost = (self.rounds_down && p[3] > 0) as u8;
                    self.brightness = Some(p[3] - lost);
                }
                0x08 if p[1..3] == [3, 1] => r[3] = self.brightness.unwrap_or(10),
                0x08 => r[3] = p[2] * 10,
                0x0C => r[1] = 16,
                0x0D => r[1..3].copy_from_slice(&[0, 30]),
                0x0E => r[4..4 + p[3] as usize].fill(7),
                0x11 => r[1] = 4,
                0x12 => (0..p[3] as usize).for_each(|i| r[4 + i] = keymap_byte(at + i)),
                _ => {}
            }
            self.inbox.push_back(r);
            Ok(())
        }
        fn receive(&mut self, _: Duration) -> Result<Option<[u8; PACKET]>, Error> {
            Ok(self.inbox.pop_front())
        }
    }

    #[test]
    fn reads_whole_snapshot() {
        let s = Keyboard::new(Fake::default()).snapshot().unwrap();
        assert_eq!((s.protocol, s.layers.len(), s.macro_count), (0x0C, 4, 16));
        assert_eq!(s.macros, vec![7; 30]);
        assert_eq!((s.lighting.brightness, s.lighting.hue), (10, 40));
        let flat: Vec<u8> = s
            .layers
            .iter()
            .flatten()
            .flatten()
            .flat_map(|k| k.to_be_bytes())
            .collect();
        assert_eq!(flat, (0..816).map(keymap_byte).collect::<Vec<_>>());
    }

    #[test]
    fn colors_round_trip_only_on_our_firmware() {
        assert_eq!(Keyboard::new(Fake::default()).per_key().unwrap(), None);
        let mut k = Keyboard::new(Fake {
            colors: vec![[0; 3]; 99],
            ..Default::default()
        });
        assert_eq!(k.per_key().unwrap().unwrap().leds, 99);
        let mut want: Vec<Rgb> = (0..99).map(|i| [i, 200 - i, 7]).collect();
        k.set_colors(0, &want).unwrap();
        assert_eq!(k.colors(99).unwrap(), want);
        k.set_colors(80, &[[1, 2, 3]; 19]).unwrap();
        want[80..].fill([1, 2, 3]);
        assert_eq!(k.colors(99).unwrap(), want);
    }

    #[test]
    fn reaction_and_frames_are_written() {
        let mut k = Keyboard::new(Fake {
            colors: vec![[0; 3]; 99],
            ..Default::default()
        });
        let want = Reaction {
            kind: Reaction::WAVE,
            random: true,
            ..Default::default()
        };
        k.set_reaction(want).unwrap();
        assert_eq!(k.reaction().unwrap(), want);
        k.set_heat(&kb_proto::HEAT_COLORS).unwrap();
        assert_eq!(k.heat().unwrap(), kb_proto::HEAT_COLORS);

        let frame = Frame {
            ms: 40,
            smooth: false,
            colors: vec![[1, 2, 3]; 99],
        };
        k.write_frames(&vec![frame.clone(); 3]).unwrap();
        assert_eq!(k.frames().unwrap(), Some((3, 431)));
        assert_eq!(k.link.frames.len(), 3 * 304);
        assert!(k.write_frames(&vec![frame; 432]).is_err());
        k.write_frames(&[]).unwrap();
        assert_eq!(k.frames().unwrap(), Some((0, 431)));
    }

    #[test]
    fn brightness_is_exact_on_both_firmwares() {
        for rounds_down in [false, true] {
            let mut k = Keyboard::new(Fake {
                rounds_down,
                ..Default::default()
            });
            for v in 0..=254 {
                k.set(Change::Brightness(v)).unwrap();
                assert_eq!(k.lighting().unwrap().brightness, v);
            }
        }
    }

    #[test]
    fn skips_stale_replies() {
        let mut fake = Fake::default();
        fake.inbox.push_back([0x12; PACKET]);
        assert_eq!(Keyboard::new(fake).protocol().unwrap(), 0x0C);
    }

    #[test]
    fn reports_silence_and_unknown_commands() {
        let silent = Fake {
            silent: true,
            ..Default::default()
        };
        assert!(matches!(
            Keyboard::new(silent).protocol(),
            Err(Error::Timeout)
        ));
        let old = Fake {
            unsupported: true,
            ..Default::default()
        };
        assert!(matches!(
            Keyboard::new(old).lighting(),
            Err(Error::Unsupported)
        ));
    }
}
