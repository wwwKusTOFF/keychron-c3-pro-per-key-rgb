#![windows_subsystem = "windows"]

mod autostart;
mod board;
mod painter;
mod paintings;
mod state;
mod window;
mod worker;

use eframe::egui::{UserAttentionType, ViewportCommand};
use kb_proto::{Change, EFFECTS};
use state::{Link, Shared};
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::mpsc;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent, WaitForSingleObject};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MB_ICONERROR, MessageBoxW, SetTimer, TranslateMessage,
};
use worker::Command;

const BRIGHTNESS: [(&str, u8); 4] = [("25%", 64), ("50%", 128), ("75%", 191), ("100%", 255)];

fn main() {
    // Программа работает в одном экземпляре. Повторный запуск просит первый открыть окно.
    let name = wide("Local\\keychorn-show-window");
    let (show, already_running) = unsafe {
        let show = CreateEventW(null(), 0, 0, name.as_ptr());
        (show, GetLastError() == ERROR_ALREADY_EXISTS)
    };
    if already_running {
        unsafe { SetEvent(show) };
        return;
    }
    if let Err(e) = run(show) {
        error(&e.to_string());
    }
}

fn error(text: &str) {
    let (text, title) = (wide(text), wide("Keychorn"));
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
}

fn run(show_event: HANDLE) -> Result<(), Box<dyn std::error::Error>> {
    let home = std::env::var_os("USERPROFILE").ok_or("не найдена папка пользователя")?;
    let home = PathBuf::from(home).join(".keychorn");
    let backups = home.join("backups");
    std::fs::create_dir_all(&backups)?;
    let last_effect_file = home.join("last-effect.txt");
    let last_effect = std::fs::read_to_string(&last_effect_file)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .filter(|id| (1..=EFFECTS.len() as u8).contains(id))
        .unwrap_or(1);

    let status = MenuItem::new("Поиск клавиатуры…", false, None);
    let open = MenuItem::new("Настроить подсветку…", true, None);
    let power = CheckMenuItem::new("Подсветка включена", false, false, None);
    let effects = Submenu::new("Эффект", false);
    let effect_items: Vec<_> = EFFECTS[1..]
        .iter()
        .map(|name| CheckMenuItem::new(name, true, false, None))
        .collect();
    for item in &effect_items {
        effects.append(item)?;
    }
    let brightness = Submenu::new("Яркость", false);
    let brightness_items = BRIGHTNESS.map(|(name, _)| CheckMenuItem::new(name, true, false, None));
    for item in &brightness_items {
        brightness.append(item)?;
    }
    let save = MenuItem::new("Сохранить копию настроек", false, None);
    let folder = MenuItem::new("Открыть папку с копиями", true, None);
    let last_backup = MenuItem::new("", false, None);
    let startup = CheckMenuItem::new(
        "Запускать вместе с Windows",
        true,
        autostart::enabled(),
        None,
    );
    let quit = MenuItem::new("Выход", true, None);
    let menu = Menu::with_items(&[
        &status,
        &open,
        &PredefinedMenuItem::separator(),
        &power,
        &effects,
        &brightness,
        &PredefinedMenuItem::separator(),
        &save,
        &folder,
        &last_backup,
        &PredefinedMenuItem::separator(),
        &startup,
        &quit,
    ])?;
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("Keychorn: поиск клавиатуры")
        .with_icon(icon(false)?)
        .build()?;

    let shared = Shared::new(last_effect);
    let (commands, command_rx) = mpsc::channel();
    let worker = {
        let (shared, original) = (shared.clone(), backups.join("original.json"));
        std::thread::spawn(move || worker::run(command_rx, shared, original))
    };
    let (show_window, window_rx) = mpsc::channel::<()>();
    {
        let (shared, commands) = (shared.clone(), commands.clone());
        let paintings = home.join("paintings.json");
        std::thread::spawn(move || {
            while window_rx.recv().is_ok() {
                if let Err(e) = window::show(&shared, &commands, &paintings) {
                    error(&format!("Не удалось открыть окно: {e}"));
                }
                while window_rx.try_recv().is_ok() {} // лишние щелчки за время работы окна
            }
        });
    }
    let open_window = || {
        let ctx = shared.lock().window.clone();
        match ctx {
            Some(ctx) => {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
                ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(
                    UserAttentionType::Informational,
                ));
                ctx.request_repaint();
            }
            None => drop(show_window.send(())),
        }
    };
    if !std::env::args().any(|a| a == "--tray") {
        open_window();
    }

    // Таймер будит цикл, чтобы показать изменения из рабочего потока.
    if unsafe { SetTimer(null_mut(), 0, 250, None) } == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    let mut shown_link = None;
    let mut shown_backup = String::new();
    let mut shown_connected = None;
    loop {
        unsafe {
            let mut msg = std::mem::zeroed();
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if unsafe { WaitForSingleObject(show_event, 0) } == WAIT_OBJECT_0 {
            open_window();
        }
        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                open_window();
            }
        }
        let mut quitting = false;
        while let Ok(MenuEvent { id }) = MenuEvent::receiver().try_recv() {
            shown_link = None; // Windows сама переключила галочку, вернём настоящую
            if id == *quit.id() {
                quitting = true;
            } else if id == *open.id() {
                open_window();
            } else if id == *power.id() {
                let (is_on, last) = {
                    let state = shared.lock();
                    let on = matches!(&state.link, Link::Connected { lighting, .. } if lighting.effect != 0);
                    (on, state.last_effect)
                };
                commands.send(Command::Set(Change::Effect(if is_on { 0 } else { last })))?;
            } else if id == *save.id() {
                shared.lock().backup = "Копия: сохраняется…".into();
                commands.send(Command::Backup(backups.join(backup_name())))?;
            } else if id == *folder.id() {
                std::process::Command::new("explorer")
                    .arg(&backups)
                    .spawn()?;
            } else if id == *startup.id() {
                if let Err(e) = autostart::set(!autostart::enabled()) {
                    error(&format!("Не удалось изменить автозапуск: {e}"));
                }
                startup.set_checked(autostart::enabled());
            } else if let Some(i) = effect_items.iter().position(|item| id == *item.id()) {
                commands.send(Command::Set(Change::Effect(i as u8 + 1)))?;
            } else if let Some(i) = brightness_items.iter().position(|item| id == *item.id()) {
                commands.send(Command::Set(Change::Brightness(BRIGHTNESS[i].1)))?;
            }
        }
        if quitting {
            break;
        }

        let (link, backup) = {
            let state = shared.lock();
            (state.link.clone(), state.backup.clone())
        };
        if shown_backup != backup {
            last_backup.set_text(&backup);
            shown_backup = backup;
        }
        if shown_link.as_ref() == Some(&link) {
            continue;
        }
        let light = match &link {
            Link::Connected {
                protocol, lighting, ..
            } => {
                status.set_text(format!("Keychron C3 Pro подключена (VIA {protocol})"));
                Some(*lighting)
            }
            Link::Searching => {
                status.set_text("Поиск клавиатуры…");
                None
            }
            Link::Lost(reason) => {
                status.set_text(format!("Нет связи: {reason}"));
                None
            }
        };
        let connected = light.is_some();
        power.set_checked(light.is_some_and(|l| l.effect != 0));
        for (i, item) in effect_items.iter().enumerate() {
            item.set_checked(light.is_some_and(|l| l.effect as usize == i + 1));
        }
        for (item, (_, value)) in brightness_items.iter().zip(BRIGHTNESS) {
            item.set_checked(light.is_some_and(|l| l.brightness.abs_diff(value) <= 2));
        }
        shown_link = Some(link);
        if shown_connected != Some(connected) {
            shown_connected = Some(connected);
            power.set_enabled(connected);
            effects.set_enabled(connected);
            brightness.set_enabled(connected);
            save.set_enabled(connected);
            tray.set_icon(Some(icon(connected)?))?;
            tray.set_tooltip(Some(if connected {
                "Keychorn: клавиатура подключена"
            } else {
                "Keychorn: нет связи с клавиатурой"
            }))?;
        }
    }

    // Рабочий поток допишет несохранённую подсветку в клавиатуру.
    let _ = commands.send(Command::Quit);
    let _ = worker.join();
    let _ = std::fs::write(&last_effect_file, shared.lock().last_effect.to_string());
    Ok(())
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn backup_name() -> String {
    let t = unsafe {
        let mut t = std::mem::zeroed();
        GetLocalTime(&mut t);
        t
    };
    format!(
        "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}.json",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

/// Клавиатура 32×32: цветная при наличии связи, серая без неё.
pub fn icon_rgba(connected: bool) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32u32 {
        for x in 0..32u32 {
            let body = (1..31).contains(&x) && (6..26).contains(&y);
            let key =
                (4..28).contains(&x) && (9..23).contains(&y) && x % 6 != 3 && (y - 9) % 5 != 4;
            let pixel = match (body, key) {
                (false, _) => [0, 0, 0, 0],
                (true, false) => [45, 48, 56, 255],
                (true, true) if connected => {
                    [255 - (x * 7) as u8, 90 + (y * 5) as u8, x as u8 * 8, 255]
                }
                (true, true) => [130, 130, 130, 255],
            };
            rgba.extend(pixel);
        }
    }
    rgba
}

fn icon(connected: bool) -> Result<Icon, tray_icon::BadIcon> {
    Icon::from_rgba(icon_rgba(connected), 32, 32)
}
