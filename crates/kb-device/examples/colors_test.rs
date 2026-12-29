//! Проверка своих цветов на клавиатуре с прошивкой keychorn. Красит клавиши радугой,
//! читает обратно и возвращает всё как было. В постоянную память ничего не пишет.

use kb_device::Keyboard;
use kb_proto::{Change, Rgb};
use std::{thread::sleep, time::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = kb_device::usb()?;
    let mut k = Keyboard::open(&mut api)?;
    let info = k.per_key()?.ok_or("это не прошивка keychorn")?;
    let (light, colors) = (k.lighting()?, k.colors(info.leds)?);

    let rainbow: Vec<Rgb> = (0..info.leds)
        .map(|i| [[255, 0, 0], [0, 255, 0], [0, 0, 255]][i as usize % 3])
        .collect();
    k.set_colors(0, &rainbow)?;
    k.set(Change::Effect(info.effect))?;
    println!("цвета приняты: {}", k.colors(info.leds)? == rainbow);
    println!("эффект включён: {}", k.lighting()?.effect == info.effect);
    println!("клавиши должны идти: красная, зелёная, синяя");
    sleep(Duration::from_secs(10));

    k.set_colors(0, &colors)?;
    k.set(Change::Effect(light.effect))?;
    let restored = k.lighting()? == light && k.colors(info.leds)? == colors;
    println!("возвращено как было: {restored}");
    Ok(())
}
