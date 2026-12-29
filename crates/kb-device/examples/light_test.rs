//! Проверка подсветки на настоящей клавиатуре. Перебирает эффекты и цвета,
//! затем возвращает всё как было. В постоянную память ничего не пишет.

use kb_device::Keyboard;
use kb_proto::Change;
use std::{thread::sleep, time::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // С аргументом: только вернуть эту яркость.
    let brightness = std::env::args().nth(1).map(|a| a.parse()).transpose()?;
    let mut api = kb_device::usb()?;
    let mut k = Keyboard::open(&mut api)?;
    if let Some(v) = brightness {
        k.set(Change::Brightness(v))?;
        println!("{:?}", k.lighting()?);
        return Ok(());
    }
    let before = k.lighting()?;
    let result = check(&mut k);
    k.set(Change::Brightness(before.brightness))?;
    k.set(Change::Speed(before.speed))?;
    k.set(Change::Color {
        hue: before.hue,
        saturation: before.saturation,
    })?;
    k.set(Change::Effect(before.effect))?;
    println!("возвращено как было: {}", k.lighting()? == before);
    result
}

fn check(k: &mut Keyboard) -> Result<(), Box<dyn std::error::Error>> {
    k.set(Change::Effect(200))?;
    println!("последний эффект в прошивке: {}", k.lighting()?.effect);
    for id in 0..kb_proto::EFFECTS.len() as u8 {
        k.set(Change::Effect(id))?;
        let got = k.lighting()?.effect;
        if got != id {
            println!("эффект {id}: клавиатура выбрала {got}");
        }
        sleep(Duration::from_millis(60));
    }
    for v in [0, 1, 64, 128, 200, 255] {
        k.set(Change::Brightness(v))?;
        k.set(Change::Speed(v))?;
        k.set(Change::Color {
            hue: v,
            saturation: 255 - v,
        })?;
        println!("{v}: {:?}", k.lighting()?);
    }
    Ok(())
}
