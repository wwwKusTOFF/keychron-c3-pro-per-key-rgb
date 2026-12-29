use kb_device::{Keyboard, backup};

/// Сохраняет копию настроек в новый файл и сверяет бинды со старой: `backup_now новая старая`.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let new = args.next().ok_or("нужен путь новой копии")?;
    let s = Keyboard::open(&mut kb_device::usb()?)?.snapshot()?;
    backup::save(new.as_ref(), &s)?;
    if let Some(old) = args.next() {
        let old = backup::load(old.as_ref())?;
        let same = (&old.layers, &old.macros) == (&s.layers, &s.macros);
        println!("бинды и макросы как в старой копии: {same}");
    }
    Ok(())
}
