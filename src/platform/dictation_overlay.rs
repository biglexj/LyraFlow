use crate::features::coordinator::DictationState;
use std::mem::size_of;
use std::sync::OnceLock;
use windows::Win32::{
    Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM},
    Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
        CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC,
        GetDeviceCaps, GetMonitorInfoW, LOGPIXELSX, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
        MonitorFromPoint, ReleaseDC, SelectObject,
    },
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        HiDpi::GetDpiForWindow,
        WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, HTTRANSPARENT, HWND_TOPMOST,
            IsWindowVisible, RegisterClassW, SWP_NOACTIVATE, SWP_SHOWWINDOW, SetWindowPos,
            ULW_ALPHA, UpdateLayeredWindow, WM_NCHITTEST, WNDCLASSW, WS_EX_LAYERED,
            WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
        },
    },
};
use windows::core::w;

const LOGICAL_WIDTH: f32 = 68.0;
const LOGICAL_HEIGHT: f32 = 30.0;
const BOTTOM_MARGIN: f32 = 18.0;
const BAR_COUNT: usize = 9;
/// ~2 s a 50 ms por tick.
const WATCHDOG_EVERY_TICKS: u32 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayStatus {
    Idle,
    Listening,
    Transcribing,
    AttemptFailed,
}

impl OverlayStatus {
    pub fn from_dictation_state(state: &DictationState) -> Self {
        match state {
            DictationState::Listening => Self::Listening,
            DictationState::Transcribing { .. } => Self::Transcribing,
            DictationState::AttemptFailed { .. } => Self::AttemptFailed,
            DictationState::Idle
            | DictationState::Completed { .. }
            | DictationState::Failed(_) => Self::Idle,
        }
    }

    pub fn rgb(self) -> (u8, u8, u8) {
        match self {
            Self::Idle => (0x7C, 0x85, 0x8B),
            Self::Listening => (0x00, 0xA8, 0x96),
            Self::Transcribing => (0x7F, 0x52, 0xFF),
            Self::AttemptFailed => (0xE5, 0x53, 0x53),
        }
    }
}

pub struct DictationOverlay {
    hwnd: HWND,
    smoothed_level: f32,
    tick: u32,
    last_status: Option<OverlayStatus>,
    last_bounds: Option<(i32, i32, i32, i32)>,
    buf: Vec<u32>,
}

impl DictationOverlay {
    pub fn new() -> Option<Self> {
        static REGISTERED: OnceLock<bool> = OnceLock::new();
        let module = unsafe { GetModuleHandleW(None) }.ok()?;
        let instance = HINSTANCE(module.0);
        let is_dev = crate::platform::single_instance::is_dev_mode();
        let class = if is_dev {
            w!("LyraFlowDictationOverlayDev")
        } else {
            w!("LyraFlowDictationOverlay")
        };
        let window_title = if is_dev {
            w!("Indicador de dictado de LyraFlow (Dev)")
        } else {
            w!("Indicador de dictado de LyraFlow")
        };
        let registered = REGISTERED.get_or_init(|| {
            let window_class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance,
                lpszClassName: class,
                ..Default::default()
            };
            unsafe { RegisterClassW(&window_class) != 0 }
        });
        if !registered {
            return None;
        }

        // No llamar SetLayeredWindowAttributes: inhabilita UpdateLayeredWindow con alfa por píxel.
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_LAYERED
                    | WS_EX_TRANSPARENT,
                class,
                window_title,
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance),
                None,
            )
        }
        .ok()?;

        Some(Self {
            hwnd,
            smoothed_level: 0.0,
            tick: 0,
            last_status: None,
            last_bounds: None,
            buf: Vec::new(),
        })
    }

    pub fn sync(&mut self, state: &DictationState, audio_level: f32) {
        self.tick = self.tick.wrapping_add(1);
        let status = OverlayStatus::from_dictation_state(state);
        match status {
            OverlayStatus::Listening => {
                let clamped = audio_level.clamp(0.0, 1.0);
                self.smoothed_level += (clamped - self.smoothed_level) * 0.35;
            }
            OverlayStatus::Idle => {
                self.smoothed_level = 0.0;
            }
            OverlayStatus::Transcribing | OverlayStatus::AttemptFailed => {
                self.smoothed_level *= 0.65;
            }
        }

        let was_visible = unsafe { IsWindowVisible(self.hwnd) }.as_bool();
        let watchdog_due = self.tick.is_multiple_of(WATCHDOG_EVERY_TICKS) || !was_visible;

        if self.last_status == Some(status) && status == OverlayStatus::Idle && !watchdog_due {
            return;
        }

        let screen_dc = unsafe { GetDC(None) };
        if screen_dc.is_invalid() {
            return;
        }

        if let Some((x, y, width, height, scale)) = resolve_overlay_geometry(self.hwnd, screen_dc) {
            let bounds = (x, y, width, height);
            let needs_paint = self.last_status != Some(status)
                || status != OverlayStatus::Idle
                || self.last_bounds != Some(bounds);

            if needs_paint {
                let pixel_count = (width as usize).saturating_mul(height as usize);
                if pixel_count > 0 {
                    if self.buf.len() != pixel_count {
                        self.buf.resize(pixel_count, 0);
                    }
                    render_bars_bgra(
                        width as usize,
                        height as usize,
                        scale,
                        status,
                        self.smoothed_level,
                        self.tick,
                        &mut self.buf,
                    );
                    if self.present_layered(screen_dc, x, y, width, height) {
                        self.last_status = Some(status);
                        self.last_bounds = Some(bounds);
                    }
                }
            }

            if !was_visible || watchdog_due {
                unsafe {
                    let _ = SetWindowPos(
                        self.hwnd,
                        Some(HWND_TOPMOST),
                        x,
                        y,
                        width,
                        height,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                }
            }
        }

        unsafe {
            let _ = ReleaseDC(None, screen_dc);
        }
    }

    fn present_layered(
        &self,
        screen_dc: windows::Win32::Graphics::Gdi::HDC,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> bool {
        unsafe {
            let mem_dc = CreateCompatibleDC(Some(screen_dc));
            if mem_dc.is_invalid() {
                return false;
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
            let Ok(hbm) = CreateDIBSection(
                Some(mem_dc),
                &bmi,
                DIB_RGB_COLORS,
                &mut bits_ptr,
                None,
                0,
            ) else {
                let _ = DeleteDC(mem_dc);
                return false;
            };
            if bits_ptr.is_null() {
                let _ = DeleteObject(hbm.into());
                let _ = DeleteDC(mem_dc);
                return false;
            }

            std::ptr::copy_nonoverlapping(self.buf.as_ptr(), bits_ptr as *mut u32, self.buf.len());
            let old_obj = SelectObject(mem_dc, hbm.into());
            let dst_pt = POINT { x, y };
            let win_size = SIZE {
                cx: width,
                cy: height,
            };
            let src_pt = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let updated = UpdateLayeredWindow(
                self.hwnd,
                Some(screen_dc),
                Some(&dst_pt),
                Some(&win_size),
                Some(mem_dc),
                Some(&src_pt),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
            .is_ok();

            let _ = SelectObject(mem_dc, old_obj);
            let _ = DeleteObject(hbm.into());
            let _ = DeleteDC(mem_dc);
            updated
        }
    }

    #[cfg(test)]
    pub fn hide(&mut self) {
        use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};

        if unsafe { IsWindowVisible(self.hwnd) }.as_bool() {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
        self.smoothed_level = 0.0;
        self.last_status = None;
    }
}

impl Drop for DictationOverlay {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

pub(crate) fn render_bars_bgra(
    width: usize,
    height: usize,
    scale: f32,
    status: OverlayStatus,
    smoothed_level: f32,
    tick: u32,
    out: &mut [u32],
) {
    out.fill(0);
    if width == 0 || height == 0 || out.len() < width * height {
        return;
    }

    let (r, g, b) = status.rgb();
    let cy = height as f32 * 0.5;
    let radius = (2.0 * scale).max(1.0);
    let moving = status != OverlayStatus::Idle;

    for index in 0..BAR_COUNT {
        let wave = if moving {
            ((tick as f32 * 0.33 + index as f32 * 0.72).sin() + 1.0) * 0.5
        } else {
            0.15
        };
        let bar_h_logical = match status {
            OverlayStatus::Idle => 6.0,
            OverlayStatus::Listening => {
                (5.0 + wave * 3.0 + smoothed_level.clamp(0.0, 1.0) * 16.0 * (0.6 + wave * 0.8))
                    .min(24.0)
            }
            OverlayStatus::Transcribing | OverlayStatus::AttemptFailed => 7.0 + wave * 9.0,
        };

        let cx = (8.0 + index as f32 * 6.0 + 2.0) * scale;
        let half_h = (bar_h_logical * 0.5 * scale).max(radius);
        let seg_h = (half_h - radius).max(0.0);

        let x0 = (cx - radius - 1.5).floor().max(0.0) as usize;
        let x1 = ((cx + radius + 1.5).ceil() as usize).min(width);
        let y0 = (cy - half_h - 1.5).floor().max(0.0) as usize;
        let y1 = ((cy + half_h + 1.5).ceil() as usize).min(height);

        for py in y0..y1 {
            let dy = ((py as f32 + 0.5 - cy).abs() - seg_h).max(0.0);
            let row_offset = py * width;
            for px in x0..x1 {
                let dx = (px as f32 + 0.5 - cx).abs();
                let dist = (dx * dx + dy * dy).sqrt() - radius;
                let alpha = (0.5 - dist).clamp(0.0, 1.0);
                if alpha > 0.0 {
                    let a_u8 = (alpha * 255.0).round() as u8;
                    let r_u8 = (r as f32 * alpha).round() as u8;
                    let g_u8 = (g as f32 * alpha).round() as u8;
                    let b_u8 = (b as f32 * alpha).round() as u8;
                    out[row_offset + px] = u32::from_le_bytes([b_u8, g_u8, r_u8, a_u8]);
                }
            }
        }
    }
}

fn resolve_overlay_geometry(
    hwnd: HWND,
    screen_dc: windows::Win32::Graphics::Gdi::HDC,
) -> Option<(i32, i32, i32, i32, f32)> {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return None;
        }

        let win_dpi = GetDpiForWindow(hwnd);
        let dpi = if win_dpi > 0 {
            win_dpi as i32
        } else {
            GetDeviceCaps(Some(screen_dc), LOGPIXELSX)
        }
        .max(96);

        let scale = dpi as f32 / 96.0;
        let width = (LOGICAL_WIDTH * scale).round() as i32;
        let height = (LOGICAL_HEIGHT * scale).round() as i32;
        let margin = (BOTTOM_MARGIN * scale).round() as i32;

        let work = info.rcWork;
        let x = work.left + (work.right - work.left - width) / 2;
        let y = work.bottom - height - margin;
        Some((x, y, width, height, scale))
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        _ => unsafe { DefWindowProcW(hwnd, message, w, l) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW};

    #[test]
    fn status_maps_states_and_renders_antialiased_transparent_bars() {
        assert_eq!(
            OverlayStatus::from_dictation_state(&DictationState::Idle),
            OverlayStatus::Idle
        );
        assert_eq!(
            OverlayStatus::from_dictation_state(&DictationState::Listening),
            OverlayStatus::Listening
        );
        assert_eq!(
            OverlayStatus::from_dictation_state(&DictationState::Transcribing {
                model: "gemini".into(),
                attempt: 1,
                max_attempts: 2,
            }),
            OverlayStatus::Transcribing
        );
        assert_eq!(
            OverlayStatus::from_dictation_state(&DictationState::AttemptFailed {
                attempt: 1,
                max_attempts: 2,
            }),
            OverlayStatus::AttemptFailed
        );

        let mut idle_buf = vec![0u32; 68 * 30];
        render_bars_bgra(68, 30, 1.0, OverlayStatus::Idle, 0.0, 1, &mut idle_buf);
        assert_eq!(idle_buf[0], 0);
        assert_eq!(idle_buf[68 * 30 - 1], 0);

        let mid_y = 15;
        let first_bar_center_x = 10;
        assert_ne!(idle_buf[mid_y * 68 + first_bar_center_x] >> 24, 0);

        let mut listen_buf = vec![0u32; 68 * 30];
        render_bars_bgra(68, 30, 1.0, OverlayStatus::Listening, 0.95, 5, &mut listen_buf);

        let count_lit_in_col = |buf: &[u32], x: usize| {
            (0..30)
                .filter(|&y| (buf[y * 68 + x] >> 24) > 0)
                .count()
        };
        assert!(count_lit_in_col(&listen_buf, first_bar_center_x) > count_lit_in_col(&idle_buf, first_bar_center_x));
    }

    #[test]
    fn native_indicator_stays_visible_in_idle_without_taking_focus() {
        let mut overlay = DictationOverlay::new().expect("ventana del indicador");
        assert!(!unsafe { IsWindowVisible(overlay.hwnd) }.as_bool());

        overlay.sync(&DictationState::Idle, 0.0);
        assert!(unsafe { IsWindowVisible(overlay.hwnd) }.as_bool());
        assert_ne!(unsafe { GetForegroundWindow() }, overlay.hwnd);

        let style = unsafe { GetWindowLongPtrW(overlay.hwnd, GWL_EXSTYLE) } as u32;
        let required = (WS_EX_NOACTIVATE
            | WS_EX_TRANSPARENT
            | WS_EX_TOOLWINDOW
            | WS_EX_LAYERED
            | WS_EX_TOPMOST)
            .0;
        assert_eq!(style & required, required);

        overlay.sync(&DictationState::Listening, 0.7);
        assert!(unsafe { IsWindowVisible(overlay.hwnd) }.as_bool());

        overlay.hide();
        assert!(!unsafe { IsWindowVisible(overlay.hwnd) }.as_bool());
    }
}
