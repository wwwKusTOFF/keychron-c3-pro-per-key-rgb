//! Просмотр реакции на нажатие. Формула та же, что в firmware/keychorn/reaction.c,
//! одинаковые примеры проверяются в обоих тестах.

use kb_proto::{HeatColors, Reaction, Rgb};
use std::time::{Duration, Instant};

const SAME_ROW: u32 = 6;
const RISE: u32 = 60;
const HITS: usize = 48;

/// Нажатие на нарисованную клавишу. Ширина клавиши равна 10.
struct Hit {
    at: Instant,
    x: i32,
    y: i32,
    hue: u8,
}

pub struct Preview {
    /// Середины клавиш.
    points: Vec<(i32, i32)>,
    heat: Heat,
    start: Instant,
    hits: Vec<Hit>,
    presses: u8,
}

impl Preview {
    pub fn new(points: Vec<(i32, i32)>) -> Self {
        Self {
            heat: Heat::new(&points),
            points,
            start: Instant::now(),
            hits: Vec::new(),
            presses: 0,
        }
    }

    fn clock(&self, now: Instant) -> u64 {
        now.duration_since(self.start).as_millis() as u64
    }

    pub fn press(&mut self, r: &Reaction, led: usize, at: Instant) {
        if r.kind == Reaction::HEAT {
            self.heat.update(r, self.clock(at));
            self.heat.press(r, led);
            return;
        }
        let (x, y) = self.points[led];
        if self.hits.len() == HITS {
            self.hits.remove(0);
        }
        let hue = self.presses.wrapping_mul(159);
        self.presses = self.presses.wrapping_add(1);
        self.hits.push(Hit { at, x, y, hue });
    }

    /// Забывает догоревшие нажатия. `true`, пока есть что показывать.
    pub fn alive(&mut self, r: &Reaction, now: Instant) -> bool {
        if r.kind == Reaction::HEAT {
            self.heat.update(r, self.clock(now));
            return self.heat.alive();
        }
        let life = fade_time(r) + arrival(r, 10 + r.range as u32);
        let life = Duration::from_millis(life as u64);
        self.hits.retain(|h| now.duration_since(h.at) <= life);
        !self.hits.is_empty()
    }

    pub fn apply(
        &self,
        r: &Reaction,
        ramp: &HeatColors,
        led: usize,
        now: Instant,
        mut color: Rgb,
    ) -> Rgb {
        if r.kind == Reaction::HEAT {
            return heat_color(ramp, self.heat.heat[led]);
        }
        let (x, y) = self.points[led];
        for hit in &self.hits {
            let time = now.duration_since(hit.at).as_millis() as u32;
            let amount = amount(r, x - hit.x, y - hit.y, time) as u32;
            let top = if r.random { hue(hit.hue) } else { r.color };
            for (c, top) in color.iter_mut().zip(top) {
                *c = ((*c as u32 * (255 - amount) + top as u32 * amount) / 255) as u8;
            }
        }
        color
    }
}

const HEAT_MAX: i32 = 65535;
const HEAT_TICK: u64 = 20;
const HEAT_NEAR: i32 = 20;

/// Клавиши раскаляются от частых нажатий и греют соседние.
struct Heat {
    links: Vec<(usize, usize, i32)>,
    heat: Vec<i32>,
    fuel: Vec<i32>,
    time: u64,
}

impl Heat {
    fn new(points: &[(i32, i32)]) -> Self {
        let mut links = Vec::new();
        for (a, p) in points.iter().enumerate() {
            for (b, q) in points.iter().enumerate().skip(a + 1) {
                let (dx, dy) = (p.0 - q.0, p.1 - q.1);
                let distance = (dx * dx + dy * dy).isqrt();
                if distance < HEAT_NEAR {
                    links.push((a, b, HEAT_NEAR - distance));
                }
            }
        }
        Self {
            links,
            heat: vec![0; points.len()],
            fuel: vec![0; points.len()],
            time: 0,
        }
    }

    fn press(&mut self, r: &Reaction, led: usize) {
        let fuel = self.fuel[led] + 3000 + 100 * r.speed as i32;
        self.fuel[led] = fuel.min(HEAT_MAX);
    }

    fn alive(&self) -> bool {
        self.heat.iter().chain(&self.fuel).any(|h| *h > 0)
    }

    fn update(&mut self, r: &Reaction, now: u64) {
        if now - self.time > 1000 {
            self.heat.fill(0);
            self.fuel.fill(0);
            self.time = now;
        }
        while now - self.time >= HEAT_TICK {
            self.tick(r);
            self.time += HEAT_TICK;
        }
    }

    fn tick(&mut self, r: &Reaction) {
        let spread = 8 + r.range as i32;
        let cool = 1_310_720 / (1000 + 40 * r.fade as i32);
        let mut next = self.heat.clone();
        for &(a, b, weight) in &self.links {
            let flow = (self.heat[a] - self.heat[b]) * weight * spread / 131_072;
            next[a] -= flow;
            next[b] += flow;
        }
        for (h, fuel) in next.iter_mut().zip(&mut self.fuel) {
            let part = (*fuel + 7) / 8;
            *fuel -= part;
            *h += part;
            *h = (*h - *h * cool / 65536 - 1).clamp(0, HEAT_MAX);
        }
        self.heat = next;
    }
}

/// Нагрев от 0 до 65535.
pub fn heat_color(ramp: &HeatColors, heat: i32) -> Rgb {
    let (part, mix) = ((heat >> 14) as usize, heat >> 6 & 0xFF);
    [0, 1, 2].map(|i| {
        ((ramp[part][i] as i32 * (255 - mix) + ramp[part + 1][i] as i32 * mix) / 255) as u8
    })
}

fn fade_time(r: &Reaction) -> u32 {
    100 + 11 * r.fade as u32
}

fn arrival(r: &Reaction, distance: u32) -> u32 {
    distance * 1000 / (60 + 4 * r.speed as u32)
}

fn amount(r: &Reaction, dx: i32, dy: i32, time: u32) -> u8 {
    let (ax, ay) = (dx.unsigned_abs(), dy.unsigned_abs());
    let reach = 10 + r.range as u32;
    if ax >= reach || ay >= reach {
        return 0;
    }
    let around = || (ax * ax + ay * ay).isqrt();
    let (distance, moves) = match r.kind {
        Reaction::FLASH if (ax, ay) == (0, 0) => (0, false),
        Reaction::WAVE => (around(), true),
        Reaction::GLOW => (around(), false),
        Reaction::ROW if ay <= SAME_ROW => (ax, true),
        _ => return 0,
    };
    let start = if moves { arrival(r, distance) } else { 0 };
    let fade = fade_time(r);
    if distance >= reach || time < start || time - start >= fade {
        return 0;
    }
    let mut bright = 255 * (fade - (time - start)) / fade;
    if start > 0 && time - start < RISE {
        bright = bright * (time - start) / RISE;
    }
    (bright * (reach - distance) / reach) as u8
}

fn hue(hue: u8) -> Rgb {
    let at = hue as u16 * 6;
    let up = at as u8;
    let down = 255 - up;
    match at >> 8 {
        0 => [255, up, 0],
        1 => [down, 255, 0],
        2 => [0, 255, up],
        3 => [0, down, 255],
        4 => [up, 0, 255],
        _ => [255, 0, down],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kb_proto::HEAT_COLORS;

    #[test]
    fn matches_firmware() {
        let cases = include_str!("../../../firmware/test/reaction_cases.inc");
        let mut count = 0;
        for line in cases.lines() {
            let n: Vec<i32> = line
                .split(|c: char| !c.is_ascii_digit() && c != '-')
                .filter_map(|s| s.parse().ok())
                .collect();
            let raw: Vec<u8> = n[..8].iter().map(|v| *v as u8).collect();
            let r = Reaction::parse(&raw).unwrap();
            assert_eq!(amount(&r, n[8], n[9], n[10] as u32) as i32, n[11], "{line}");
            count += 1;
        }
        assert_eq!(count, 90);
        assert_eq!(
            [hue(0), hue(85), hue(159)],
            [[255, 0, 0], [1, 255, 0], [0, 69, 255]]
        );
    }

    #[test]
    fn heat_matches_firmware() {
        let points: Vec<_> = (0..99).map(|i| (i % 16 * 10, i / 16 * 12)).collect();
        let cases = include_str!("../../../firmware/test/heat_cases.inc");
        let mut count = 0;
        for line in cases.lines() {
            let n: Vec<i32> = line
                .split(|c: char| !c.is_ascii_digit())
                .filter_map(|s| s.parse().ok())
                .collect();
            let r = Reaction {
                kind: Reaction::HEAT,
                speed: n[0] as u8,
                range: n[1] as u8,
                fade: n[2] as u8,
                ..Default::default()
            };
            let mut heat = Heat::new(&points);
            for t in (0..=n[3] as u64).step_by(10) {
                heat.update(&r, t);
                if t % 200 == 0 && t <= 2000 {
                    heat.press(&r, 40);
                }
            }
            assert_eq!(heat.heat[n[4] as usize], n[5], "{line}");
            count += 1;
        }
        assert_eq!(count, 48);
        assert_eq!(
            [0, 49152, 65535].map(|h| heat_color(&HEAT_COLORS, h)),
            [[0, 0, 40], [255, 15, 0], [255, 130, 25]]
        );
    }

    #[test]
    fn hits_fade_and_are_forgotten() {
        let r = Reaction {
            kind: Reaction::FLASH,
            color: [200, 0, 0],
            fade: 0,
            ..Default::default()
        };
        let (mut p, start) = (Preview::new(vec![(20, 0), (30, 0)]), Instant::now());
        let after = |ms| start + Duration::from_millis(ms);
        p.press(&r, 0, start);
        assert_eq!(
            p.apply(&r, &HEAT_COLORS, 0, start, [0, 0, 100]),
            [200, 0, 0]
        );
        assert_eq!(
            p.apply(&r, &HEAT_COLORS, 1, start, [0, 0, 100]),
            [0, 0, 100]
        );
        assert_eq!(
            p.apply(&r, &HEAT_COLORS, 0, after(100), [0, 0, 100]),
            [0, 0, 100]
        );
        assert!(p.alive(&r, after(50)));
        assert!(!p.alive(&r, after(5000)));
    }
}
