//! Показывает настройки подключённой клавиатуры. Ничего не записывает в неё.
//! С аргументом-путём сверяет клавиатуру с сохранённой копией.

use kb_device::{Keyboard, backup};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = kb_device::usb()?;
    let mut k = Keyboard::open(&mut api)?;
    match k.per_key()? {
        Some(p) => println!("прошивка keychorn, светодиодов {}", p.leds),
        None => println!("заводская прошивка: своих цветов нет"),
    }
    let s = k.snapshot()?;
    println!(
        "протокол {:#06x}, слоёв {}, макросов {}, память макросов {} байт",
        s.protocol,
        s.layers.len(),
        s.macro_count,
        s.macros.len()
    );
    println!(
        "эффект {} ({}), {:?}",
        s.lighting.effect,
        kb_proto::effect_name(s.lighting.effect),
        s.lighting
    );
    if let Some(path) = std::env::args_os().nth(1) {
        println!("совпадает с копией: {}", backup::load(path.as_ref())? == s);
    }
    Ok(())
}
