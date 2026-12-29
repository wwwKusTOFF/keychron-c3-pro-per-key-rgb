//! Возвращает подсветку из копии и записывает её в память: `restore_light копия.json`.

use kb_device::{Keyboard, backup};
use kb_proto::Change;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("нужен путь к копии")?;
    let light = backup::load(path.as_ref())?.lighting;
    let mut k = Keyboard::open(&mut kb_device::usb()?)?;
    for change in [
        Change::Effect(light.effect),
        Change::Brightness(light.brightness),
        Change::Speed(light.speed),
        Change::Color {
            hue: light.hue,
            saturation: light.saturation,
        },
    ] {
        k.set(change)?;
    }
    k.save_lighting()?;
    println!("подсветка как в копии: {}", k.lighting()? == light);
    Ok(())
}
