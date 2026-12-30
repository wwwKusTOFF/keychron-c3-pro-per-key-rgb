//! Единственный поток, который общается с клавиатурой.

use crate::state::{Backup, Link, Shared};
use kb_device::{Error, Keyboard, backup};
use kb_proto::{Change, HeatColors, Reaction, Rgb};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_secs(2);
/// Пауза после последнего изменения перед записью в постоянную память.
const SAVE_DELAY: Duration = Duration::from_secs(1);

pub enum Command {
    Set(Change),
    /// Все свои цвета сразу. На заводской прошивке ничего не делает.
    Colors(Vec<Rgb>),
    /// На прошивке без реакции ничего не делает.
    Reaction(Reaction, HeatColors),
    Backup(PathBuf),
    Quit,
}

pub fn run(commands: Receiver<Command>, shared: Shared, original: PathBuf) {
    let mut api = match kb_device::usb() {
        Ok(api) => api,
        Err(e) => return shared.set_link(Link::Lost(e)),
    };
    let mut keyboard: Option<Keyboard> = None;
    let mut save_at: Option<Instant> = None;
    let (mut light_unsaved, mut colors_unsaved) = (false, false);
    let mut poll_at = Instant::now();
    loop {
        let wake = save_at.map_or(poll_at, |s| s.min(poll_at));
        let first = match commands.recv_timeout(wake.saturating_duration_since(Instant::now())) {
            Ok(command) => Some(command),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => Some(Command::Quit),
        };
        let mut quit = false;
        let mut changes = Vec::new();
        let mut colors = None;
        let mut reaction = None;
        let mut backups = Vec::new();
        for command in first.into_iter().chain(commands.try_iter()) {
            match command {
                Command::Set(change) => merge(&mut changes, change),
                Command::Colors(new) => colors = Some(new),
                Command::Reaction(new, heat) => reaction = Some((new, heat)),
                Command::Backup(path) => backups.push(path),
                Command::Quit => quit = true,
            }
        }

        let result = (|| {
            if let Some(k) = &mut keyboard {
                // Сначала цвета, потом эффект: иначе мелькнёт старая раскраска.
                if let Some(colors) = &colors
                    && let Some(own) = k.per_key()?
                    && own.leds as usize == colors.len()
                {
                    k.set_colors(0, colors)?;
                    colors_unsaved = true;
                    save_at = Some(Instant::now() + SAVE_DELAY);
                }
                if let Some((reaction, heat)) = reaction
                    && let Some(own) = k.per_key()?
                    && own.frames.is_some()
                {
                    if own.heat {
                        k.set_heat(&heat)?;
                    }
                    k.set_reaction(reaction)?;
                    colors_unsaved = true;
                    save_at = Some(Instant::now() + SAVE_DELAY);
                }
                for change in &changes {
                    k.set(*change)?;
                    light_unsaved = true;
                    save_at = Some(Instant::now() + SAVE_DELAY);
                }
                if save_at.is_some_and(|at| quit || at <= Instant::now()) {
                    if std::mem::take(&mut light_unsaved) {
                        k.save_lighting()?;
                    }
                    if std::mem::take(&mut colors_unsaved) {
                        k.save_colors()?;
                    }
                    save_at = None;
                }
            }
            if !quit && (!changes.is_empty() || poll_at <= Instant::now()) {
                poll_at = Instant::now() + POLL;
                poll(&mut api, &mut keyboard, &shared, &original)?;
            }
            Ok::<_, Error>(())
        })();
        if let Err(e) = result {
            keyboard = None; // при следующем опросе откроем заново
            save_at = None;
            (light_unsaved, colors_unsaved) = (false, false);
            poll_at = Instant::now() + POLL;
            shared.set_link(Link::Lost(e));
        }
        for path in backups {
            save_copy(keyboard.as_mut(), &path, &shared);
        }
        if quit {
            return;
        }
    }
}

/// Пока ползунок тянут, важно только последнее значение каждого вида.
fn merge(changes: &mut Vec<Change>, new: Change) {
    changes.retain(|old| std::mem::discriminant(old) != std::mem::discriminant(&new));
    changes.push(new);
}

fn poll(
    api: &mut hidapi::HidApi,
    slot: &mut Option<Keyboard>,
    shared: &Shared,
    original: &Path,
) -> Result<(), Error> {
    let keyboard = match slot {
        Some(k) => k,
        None => slot.insert(Keyboard::open(api)?),
    };
    // Самая первая копия снимается один раз, до того как интерфейс разрешит изменения.
    if !original.exists() {
        save_copy(Some(keyboard), original, shared);
    }
    let protocol = keyboard.protocol()?;
    let lighting = keyboard.lighting()?;
    let per_key = keyboard.per_key()?;
    shared.set_link(Link::Connected {
        protocol,
        lighting,
        per_key,
    });
    Ok(())
}

fn save_copy(keyboard: Option<&mut Keyboard>, path: &Path, shared: &Shared) {
    let result = keyboard
        .ok_or(Error::NotFound)
        .and_then(|k| k.snapshot())
        .map(|s| backup::save(path, &s));
    shared.lock().backup = match result {
        Ok(Ok(())) => {
            let name = path.file_name().unwrap_or_default();
            Backup::Done(name.to_string_lossy().into())
        }
        Ok(Err(e)) => Backup::Disk(e.to_string()),
        Err(e) => Backup::NoLink(e),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_keeps_only_latest_of_each_kind() {
        let mut changes = Vec::new();
        for c in [
            Change::Brightness(1),
            Change::Effect(5),
            Change::Brightness(2),
        ] {
            merge(&mut changes, c);
        }
        assert_eq!(changes, [Change::Effect(5), Change::Brightness(2)]);
    }

    /// На настоящей клавиатуре: `cargo test -p keychorn -- --ignored`.
    /// Программа в трее должна быть закрыта. Подсветка возвращается как была.
    #[test]
    #[ignore]
    fn hardware_round_trip() {
        let shared = Shared::new(1);
        let (tx, rx) = std::sync::mpsc::channel();
        let original =
            std::env::temp_dir().join(format!("keychorn-hw-{}.json", std::process::id()));
        let worker = {
            let (shared, original) = (shared.clone(), original.clone());
            std::thread::spawn(move || run(rx, shared, original))
        };
        let read = || {
            std::thread::sleep(Duration::from_millis(1500));
            match shared.lock().link.clone() {
                Link::Connected { lighting, .. } => lighting,
                _ => panic!("нет клавиатуры"),
            }
        };
        let before = read();
        for change in [
            Change::Effect(1),
            Change::Brightness(100),
            Change::Color {
                hue: 85,
                saturation: 200,
            },
            Change::Speed(50),
        ] {
            tx.send(Command::Set(change)).unwrap();
        }
        let changed = read();
        for change in [
            Change::Effect(before.effect),
            Change::Brightness(before.brightness),
            Change::Color {
                hue: before.hue,
                saturation: before.saturation,
            },
            Change::Speed(before.speed),
        ] {
            tx.send(Command::Set(change)).unwrap();
        }
        let restored = read();
        tx.send(Command::Quit).unwrap();
        worker.join().unwrap();
        assert_eq!(backup::load(&original).unwrap().lighting, before);
        std::fs::remove_file(original).unwrap();
        assert_eq!(
            (
                changed.effect,
                changed.brightness,
                changed.hue,
                changed.saturation,
                changed.speed
            ),
            (1, 100, 85, 200, 50)
        );
        assert_eq!(restored, before);
    }
}
