//! Размер окна. Содержимое нарисовано под один размер и целиком масштабируется под окно.

use eframe::egui::{self, Vec2};
use std::path::PathBuf;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetWindowRect, IsIconic, IsZoomed, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

const SCALES: std::ops::RangeInclusive<f32> = 0.3..=4.0;

pub struct Fit {
    /// Масштаб, который выбрал человек. На маленьком экране окно бывает меньше.
    scale: f32,
    /// Размер, который окну дала программа, в пикселях. Другой размер значит, что его меняли мышью.
    placed: Option<(i32, i32)>,
    file: PathBuf,
    saved: f32,
}

impl Fit {
    pub fn load(file: PathBuf) -> Self {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let scale = text.trim().parse().ok();
        let scale = scale.filter(|s| SCALES.contains(s)).unwrap_or(1.0);
        Self {
            scale,
            placed: None,
            file,
            saved: scale,
        }
    }

    /// Ставит окну размер под содержимое, не выходя за рабочую область экрана.
    pub fn place(
        &mut self,
        ctx: &egui::Context,
        window: &impl HasWindowHandle,
        design: Vec2,
        center: bool,
    ) {
        let Some(hwnd) = handle(window) else { return };
        // SAFETY: окно принадлежит этому потоку и живо, структуры заполняет система.
        unsafe {
            if IsZoomed(hwnd) != 0 || IsIconic(hwnd) != 0 {
                return;
            }
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = size_of::<MONITORINFO>() as u32;
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let (mut outer, mut inner): (RECT, RECT) = std::mem::zeroed();
            let known = GetMonitorInfoW(monitor, &mut info) != 0
                && GetWindowRect(hwnd, &mut outer) != 0
                && GetClientRect(hwnd, &mut inner) != 0;
            if !known {
                return;
            }
            let frame = (
                outer.right - outer.left - inner.right,
                outer.bottom - outer.top - inner.bottom,
            );
            let area = info.rcWork;
            let room = (
                area.right - area.left - frame.0,
                area.bottom - area.top - frame.1,
            );
            let native = native(ctx, hwnd);
            let size = shrink(design * native * self.scale, room);
            let full = (size.0 + frame.0, size.1 + frame.1);
            let (x, y) = match center {
                true => (
                    (area.left + area.right - full.0) / 2,
                    (area.top + area.bottom - full.1) / 2,
                ),
                false => (
                    outer.left.min(area.right - full.0).max(area.left),
                    outer.top.min(area.bottom - full.1).max(area.top),
                ),
            };
            let flags = SWP_NOZORDER | SWP_NOACTIVATE;
            SetWindowPos(hwnd, std::ptr::null_mut(), x, y, full.0, full.1, flags);
            self.placed = client(hwnd);
            ctx.set_zoom_factor(zoom(size, design, native));
        }
    }

    /// Подгоняет содержимое под нынешний размер окна.
    pub fn follow(&mut self, ctx: &egui::Context, window: &impl HasWindowHandle, design: Vec2) {
        let Some(hwnd) = handle(window) else { return };
        let Some(size) = client(hwnd) else { return };
        let zoom = zoom(size, design, native(ctx, hwnd));
        ctx.set_zoom_factor(zoom);
        // SAFETY: окно живо.
        let free = unsafe { IsZoomed(hwnd) == 0 };
        if free && self.placed.is_some_and(|placed| placed != size) {
            self.placed = Some(size);
            self.scale = zoom;
        }
    }
}

impl Drop for Fit {
    fn drop(&mut self) {
        if self.scale != self.saved {
            let _ = std::fs::write(&self.file, self.scale.to_string());
        }
    }
}

fn handle(window: &impl HasWindowHandle) -> Option<HWND> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
        _ => None,
    }
}

/// Масштаб экрана в Windows. До первого кадра egui его ещё не знает.
fn native(ctx: &egui::Context, hwnd: HWND) -> f32 {
    // SAFETY: окно живо.
    match unsafe { windows_sys::Win32::UI::HiDpi::GetDpiForWindow(hwnd) } {
        0 => ctx.native_pixels_per_point().unwrap_or(1.0),
        dpi => dpi as f32 / 96.0,
    }
}

/// Размер содержимого окна в пикселях. У свёрнутого его нет.
fn client(hwnd: HWND) -> Option<(i32, i32)> {
    // SAFETY: окно живо, структуру заполняет система.
    unsafe {
        let mut rect: RECT = std::mem::zeroed();
        let known = GetClientRect(hwnd, &mut rect) != 0;
        (known && rect.right > 0 && rect.bottom > 0).then_some((rect.right, rect.bottom))
    }
}

/// Уменьшает размер, сохраняя пропорции, чтобы он уместился в `room`.
fn shrink(size: Vec2, room: (i32, i32)) -> (i32, i32) {
    let k = (room.0 as f32 / size.x)
        .min(room.1 as f32 / size.y)
        .min(1.0);
    ((size.x * k).round() as i32, (size.y * k).round() as i32)
}

/// При каком масштабе содержимое целиком видно в окне.
fn zoom(size: (i32, i32), design: Vec2, native: f32) -> f32 {
    let zoom = (size.0 as f32 / design.x).min(size.1 as f32 / design.y) / native;
    zoom.clamp(*SCALES.start(), *SCALES.end())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESIGN: Vec2 = Vec2::new(880.0, 690.0);

    #[test]
    fn window_never_exceeds_the_screen() {
        // Рабочая область без рамки: 1366×768, 1280×720, 1024×600, 1920×1080 и крупный шрифт.
        for (room, native) in [
            ((1350, 699), 1.0),
            ((1264, 641), 1.0),
            ((1008, 521), 1.0),
            ((1904, 1001), 1.0),
            ((1904, 985), 1.5),
            ((1350, 680), 1.25),
        ] {
            for scale in [0.5, 1.0, 3.0] {
                let size = shrink(DESIGN * native * scale, room);
                assert!(size.0 <= room.0 && size.1 <= room.1, "{size:?} {room:?}");
                // Содержимое при этом помещается в окно целиком.
                let z = zoom(size, DESIGN, native) * native;
                assert!(DESIGN.x * z <= size.0 as f32 + 0.1);
                assert!(DESIGN.y * z <= size.1 as f32 + 0.1);
            }
        }
        assert_eq!(shrink(DESIGN, (1350, 699)), (880, 690));
        assert_eq!(zoom((880, 690), DESIGN, 1.0), 1.0);
        assert_eq!(zoom((2000, 345), DESIGN, 1.0), 0.5);
    }

    #[test]
    fn chosen_scale_is_kept_in_a_file() {
        let file = std::env::temp_dir().join(format!("keychorn-scale-{}", std::process::id()));
        let mut fit = Fit::load(file.clone());
        assert_eq!(fit.scale, 1.0);
        fit.scale = 0.75;
        drop(fit);
        assert_eq!(Fit::load(file.clone()).scale, 0.75);
        for bad in ["", "NaN", "0", "900"] {
            std::fs::write(&file, bad).unwrap();
            assert_eq!(Fit::load(file.clone()).scale, 1.0, "{bad}");
        }
        std::fs::remove_file(file).unwrap();
    }
}
