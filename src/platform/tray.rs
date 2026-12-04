//! Icono residente en la bandeja del sistema de Windows (`SystemTray`).
//!
//! Mantiene LyraFlow activo en segundo plano al cerrar la ventana principal:
//! - Clic izquierdo o doble clic: restaura y enfoca la ventana.
//! - Clic derecho: menú contextual ("Abrir LyraFlow", "Iniciar / detener dictado", "Salir").
//! - Retirada limpia con `NIM_DELETE` al salir definitivamente.

use std::sync::mpsc::Sender;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayEvent {
    OpenApp,
    ToggleDictation,
    QuitApp,
}

#[cfg(target_os = "windows")]
mod win_tray {
    use super::TrayEvent;
    use std::sync::mpsc::Sender;
    use std::sync::{Arc, Mutex};
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::{
        NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, GetCursorPos, GetMessageW, IDI_APPLICATION, LoadIconW, MF_SEPARATOR,
        MF_STRING, MSG, PostMessageW, PostQuitMessage, RegisterClassExW, SetForegroundWindow,
        TPM_BOTTOMALIGN, TPM_RIGHTBUTTON, TrackPopupMenu, TranslateMessage, WINDOW_EX_STYLE,
        WM_APP, WM_COMMAND, WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP,
        WM_SETTINGCHANGE, WM_USER, WNDCLASSEXW, WS_OVERLAPPED,
    };
    use windows::core::{PCWSTR, w};

    const WM_TRAYICON: u32 = WM_USER + 100;
    const WM_TRAY_QUIT: u32 = WM_APP + 101;
    const IDM_OPEN: usize = 1001;
    const IDM_TOGGLE_DICTATION: usize = 1002;
    const IDM_QUIT: usize = 1003;
    const TRAY_UID: u32 = 1;

    static EVENT_SENDER: Mutex<Option<Sender<TrayEvent>>> = Mutex::new(None);

    fn copy_utf16_truncated(dst: &mut [u16], text: &str) {
        if dst.is_empty() {
            return;
        }
        dst.fill(0);
        let max_units = dst.len() - 1;
        let mut count = 0usize;
        for unit in text.encode_utf16() {
            if count >= max_units {
                break;
            }
            dst[count] = unit;
            count += 1;
        }
    }

    fn emit(event: TrayEvent) {
        if let Ok(guard) = EVENT_SENDER.lock()
            && let Some(ref tx) = *guard
        {
            let _ = tx.send(event);
        }
    }

    unsafe extern "system" fn tray_window_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe {
            match msg {
                WM_TRAYICON => {
                    let event = (lparam.0 & 0xffff) as u32;
                    match event {
                        WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                            emit(TrayEvent::OpenApp);
                        }
                        WM_RBUTTONUP => {
                            let mut pt = POINT::default();
                            let _ = GetCursorPos(&mut pt);
                            if let Ok(hmenu) = CreatePopupMenu() {
                                let open_label = if crate::platform::single_instance::is_dev_mode() {
                                    w!("Abrir LyraFlow (Dev)")
                                } else {
                                    w!("Abrir LyraFlow")
                                };
                                let _ = AppendMenuW(hmenu, MF_STRING, IDM_OPEN, open_label);
                                let _ = AppendMenuW(
                                    hmenu,
                                    MF_STRING,
                                    IDM_TOGGLE_DICTATION,
                                    w!("Iniciar / detener dictado"),
                                );
                                let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
                                let _ = AppendMenuW(hmenu, MF_STRING, IDM_QUIT, w!("Salir"));

                                let _ = SetForegroundWindow(hwnd);
                                crate::platform::win::flush_native_menu_themes();
                                let _ = TrackPopupMenu(
                                    hmenu,
                                    TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
                                    pt.x,
                                    pt.y,
                                    None,
                                    hwnd,
                                    None,
                                );
                                let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
                                let _ = DestroyMenu(hmenu);
                            }
                        }
                        _ => {}
                    }
                    LRESULT(0)
                }
                WM_COMMAND => {
                    match wparam.0 & 0xffff {
                        IDM_OPEN => emit(TrayEvent::OpenApp),
                        IDM_TOGGLE_DICTATION => emit(TrayEvent::ToggleDictation),
                        IDM_QUIT => emit(TrayEvent::QuitApp),
                        _ => {}
                    }
                    LRESULT(0)
                }
                WM_TRAY_QUIT => {
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                }
                WM_SETTINGCHANGE => {
                    crate::platform::win::flush_native_menu_themes();
                    DefWindowProcW(hwnd, msg, wparam, lparam)
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
    }

    pub struct WinTrayHandle {
        hwnd: HWND,
    }

    unsafe impl Send for WinTrayHandle {}
    unsafe impl Sync for WinTrayHandle {}

    impl WinTrayHandle {
        pub fn stop(&self) {
            unsafe {
                let _ = PostMessageW(Some(self.hwnd), WM_TRAY_QUIT, WPARAM(0), LPARAM(0));
            }
        }
    }

    pub fn start_tray(tx: Sender<TrayEvent>) -> Option<Arc<WinTrayHandle>> {
        {
            let mut guard = EVENT_SENDER.lock().ok()?;
            *guard = Some(tx);
        }

        let (ready_tx, ready_rx) = std::sync::mpsc::channel();

        std::thread::Builder::new()
            .name("lyraflow-tray".into())
            .spawn(move || unsafe {
                let hinstance = GetModuleHandleW(None).unwrap_or_default();
                let is_dev = crate::platform::single_instance::is_dev_mode();
                let class_name = if is_dev {
                    w!("LyraFlowTrayClassDev")
                } else {
                    w!("LyraFlowTrayClass")
                };
                let window_name = if is_dev {
                    w!("LyraFlowTrayWindowDev")
                } else {
                    w!("LyraFlowTrayWindow")
                };

                let wnd_class = WNDCLASSEXW {
                    cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(tray_window_proc),
                    hInstance: hinstance.into(),
                    lpszClassName: class_name,
                    ..Default::default()
                };
                let _ = RegisterClassExW(&wnd_class);

                let hwnd = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    class_name,
                    window_name,
                    WS_OVERLAPPED,
                    0,
                    0,
                    0,
                    0,
                    None,
                    None,
                    Some(HINSTANCE(hinstance.0)),
                    None,
                );

                let Ok(hwnd) = hwnd else {
                    let _ = ready_tx.send(None);
                    return;
                };

                crate::platform::win::enable_native_dark_menus(hwnd.0 as isize);

                let hicon = LoadIconW(Some(HINSTANCE(hinstance.0)), PCWSTR(1 as *const u16))
                    .unwrap_or_else(|_| LoadIconW(None, IDI_APPLICATION).unwrap_or_default());

                let mut nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: hwnd,
                    uID: TRAY_UID,
                    uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                    uCallbackMessage: WM_TRAYICON,
                    hIcon: hicon,
                    ..Default::default()
                };

                copy_utf16_truncated(
                    &mut nid.szTip,
                    crate::platform::single_instance::window_title(),
                );

                let added = Shell_NotifyIconW(NIM_ADD, &nid).as_bool();
                if !added {
                    let _ = DestroyWindow(hwnd);
                    let _ = ready_tx.send(None);
                    return;
                }

                let handle = Arc::new(WinTrayHandle { hwnd });
                let _ = ready_tx.send(Some(handle));

                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            })
            .ok()?;

        ready_rx.recv().ok().flatten()
    }
}

pub struct TrayManager {
    #[cfg(target_os = "windows")]
    handle: Option<std::sync::Arc<win_tray::WinTrayHandle>>,
}

impl TrayManager {
    pub fn start(tx: Sender<TrayEvent>) -> Self {
        #[cfg(target_os = "windows")]
        {
            Self {
                handle: win_tray::start_tray(tx),
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = tx;
            Self {}
        }
    }

    pub fn is_active(&self) -> bool {
        #[cfg(target_os = "windows")]
        {
            self.handle.is_some()
        }
        #[cfg(not(target_os = "windows"))]
        {
            false
        }
    }

    pub fn stop(&mut self) {
        #[cfg(target_os = "windows")]
        if let Some(handle) = self.handle.take() {
            handle.stop();
        }
    }
}

impl Drop for TrayManager {
    fn drop(&mut self) {
        self.stop();
    }
}
