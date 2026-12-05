//! Win32 DWM Mica, registry, and preference-listener FFI backend.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{OnceLock, mpsc};
use std::thread::JoinHandle;

use gpui_kit::{Window, WindowAppearance, WindowBackgroundAppearance};

use super::high_contrast::{
    Win32SysColors, colorref_to_rgba_hex, synthesize_high_contrast_palette,
};
use super::probe::{
    MIN_MICA_WINDOWS_BUILD, MicaFallbackReason, MicaProbeInputs, evaluate_mica_availability,
    is_direct_composition_disabled_value, listener_class_name, parse_apps_use_light_theme,
};
use crate::palette::{PaletteTone, ThemeBackdrop, ThemePalette};

const PERSONALIZE_SUBKEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0";
const PERSONALIZE_SUBKEY_UTF16: [u16; PERSONALIZE_SUBKEY.len()] = {
    let bytes = PERSONALIZE_SUBKEY.as_bytes();
    let mut buf = [0u16; PERSONALIZE_SUBKEY.len()];
    let mut i = 0;
    while i < bytes.len() {
        buf[i] = bytes[i] as u16;
        i += 1;
    }
    buf
};

static DWM_REJECTED: AtomicBool = AtomicBool::new(false);
static NEXT_LISTENER_ID: AtomicU64 = AtomicU64::new(0);

pub(super) fn win32_hwnd(window: &Window) -> Option<windows_sys::Win32::Foundation::HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as windows_sys::Win32::Foundation::HWND),
        _ => None,
    }
}

fn windows_build_number() -> Option<u32> {
    use windows_sys::Wdk::System::SystemServices::RtlGetVersion;
    use windows_sys::Win32::System::SystemInformation::OSVERSIONINFOW;

    static BUILD: OnceLock<Option<u32>> = OnceLock::new();
    *BUILD.get_or_init(|| {
        let mut info: OSVERSIONINFOW = unsafe { std::mem::zeroed() };
        info.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOW>() as u32;
        let status = unsafe { RtlGetVersion(&mut info) };
        if status == 0 {
            Some(info.dwBuildNumber)
        } else {
            None
        }
    })
}

fn is_high_contrast_active() -> bool {
    use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETHIGHCONTRAST, SystemParametersInfoW};

    let mut hc: HIGHCONTRASTW = unsafe { std::mem::zeroed() };
    hc.cbSize = std::mem::size_of::<HIGHCONTRASTW>() as u32;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            (&mut hc as *mut HIGHCONTRASTW).cast::<std::ffi::c_void>(),
            0,
        )
    };
    ok != 0 && (hc.dwFlags & HCF_HIGHCONTRASTON) != 0
}

pub(super) fn high_contrast_palette() -> Option<ThemePalette> {
    if !is_high_contrast_active() {
        return None;
    }
    use windows_sys::Win32::Graphics::Gdi::{
        COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT,
        COLOR_HOTLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor, GetSysColorBrush,
    };

    // SAFETY: `GetSysColor` returns packed `COLORREF` (`0x00BBGGRR`) values for valid system
    // indices, and `GetSysColorBrush` returns a read-only system brush (never passed to
    // `DeleteObject`) that is null only when `COLOR_GRAYTEXT` disabled rendering is absent.
    let (window, window_text, btn_face, btn_text, highlight, highlight_text, hotlight, gray_text) = unsafe {
        (
            GetSysColor(COLOR_WINDOW),
            GetSysColor(COLOR_WINDOWTEXT),
            GetSysColor(COLOR_BTNFACE),
            GetSysColor(COLOR_BTNTEXT),
            GetSysColor(COLOR_HIGHLIGHT),
            GetSysColor(COLOR_HIGHLIGHTTEXT),
            GetSysColor(COLOR_HOTLIGHT),
            (!GetSysColorBrush(COLOR_GRAYTEXT).is_null()).then(|| GetSysColor(COLOR_GRAYTEXT)),
        )
    };

    Some(synthesize_high_contrast_palette(Win32SysColors {
        window: colorref_to_rgba_hex(window),
        window_text: colorref_to_rgba_hex(window_text),
        btn_face: colorref_to_rgba_hex(btn_face),
        btn_text: colorref_to_rgba_hex(btn_text),
        highlight: colorref_to_rgba_hex(highlight),
        highlight_text: colorref_to_rgba_hex(highlight_text),
        hotlight: colorref_to_rgba_hex(hotlight),
        gray_text: gray_text.map(colorref_to_rgba_hex),
    }))
}

fn read_personalize_dword(value_name: &str) -> Option<u32> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};

    let wide_name: Vec<u16> = value_name
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut data: u32 = 0;
    let mut data_size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PERSONALIZE_SUBKEY_UTF16.as_ptr(),
            wide_name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast::<std::ffi::c_void>(),
            &mut data_size,
        )
    };
    (status == ERROR_SUCCESS).then_some(data)
}

fn is_transparency_enabled() -> bool {
    read_personalize_dword("EnableTransparency").is_none_or(|data| data != 0)
}

pub(super) fn initial_os_appearance() -> WindowAppearance {
    parse_apps_use_light_theme(read_personalize_dword("AppsUseLightTheme"))
}

pub(super) fn mica_availability() -> Result<(), MicaFallbackReason> {
    let env_val = std::env::var("GPUI_DISABLE_DIRECT_COMPOSITION").ok();
    evaluate_mica_availability(MicaProbeInputs {
        windows_build: windows_build_number(),
        direct_composition_disabled: is_direct_composition_disabled_value(env_val.as_deref()),
        high_contrast_active: is_high_contrast_active(),
        transparency_enabled: is_transparency_enabled(),
        dwm_rejected: DWM_REJECTED.load(Ordering::Relaxed),
    })
}

fn set_dwm_dark_mode(hwnd: windows_sys::Win32::Foundation::HWND, is_dark: bool) -> i32 {
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};

    let dark: i32 = i32::from(is_dark);
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&dark as *const i32).cast::<std::ffi::c_void>(),
            std::mem::size_of::<i32>() as u32,
        )
    }
}

fn set_dwm_backdrop_type(hwnd: windows_sys::Win32::Foundation::HWND, backdrop_type: i32) -> i32 {
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_SYSTEMBACKDROP_TYPE, DwmSetWindowAttribute};

    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            (&backdrop_type as *const i32).cast::<std::ffi::c_void>(),
            std::mem::size_of::<i32>() as u32,
        )
    }
}

fn check_dwm_hr(hr: i32, op: &'static str, window: &Window) -> Result<(), String> {
    if hr < 0 {
        DWM_REJECTED.store(true, Ordering::Relaxed);
        window.set_background_appearance(WindowBackgroundAppearance::Opaque);
        return Err(format!("{op} failed (HRESULT 0x{:08X})", hr as u32));
    }
    Ok(())
}

pub(super) fn apply_window_backdrop(
    window: &Window,
    backdrop: ThemeBackdrop,
    tone: PaletteTone,
) -> Result<(), String> {
    use windows_sys::Win32::Graphics::Dwm::{DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMSBT_TABBEDWINDOW};

    window.set_background_appearance(backdrop.to_window_background());

    let Some(hwnd) = win32_hwnd(window) else {
        return Ok(());
    };
    let is_dark = tone == PaletteTone::Dark;

    match backdrop {
        ThemeBackdrop::Mica | ThemeBackdrop::MicaAlt => {
            let backdrop_value = match backdrop {
                ThemeBackdrop::Mica => DWMSBT_MAINWINDOW,
                ThemeBackdrop::MicaAlt => DWMSBT_TABBEDWINDOW,
                ThemeBackdrop::Opaque => unreachable!(),
            };

            check_dwm_hr(
                set_dwm_dark_mode(hwnd, is_dark),
                "DWMWA_USE_IMMERSIVE_DARK_MODE",
                window,
            )?;
            check_dwm_hr(
                set_dwm_backdrop_type(hwnd, backdrop_value),
                "DWMWA_SYSTEMBACKDROP_TYPE",
                window,
            )?;
        }
        ThemeBackdrop::Opaque => {
            if windows_build_number().is_some_and(|build| build >= MIN_MICA_WINDOWS_BUILD) {
                let _ = set_dwm_backdrop_type(hwnd, DWMSBT_NONE);
            }
            let _ = set_dwm_dark_mode(hwnd, is_dark);
        }
    }

    Ok(())
}

pub(super) fn assert_window_dark_mode(window: &Window, is_dark: bool) {
    if let Some(hwnd) = win32_hwnd(window) {
        let _ = set_dwm_dark_mode(hwnd, is_dark);
    }
}

std::thread_local! {
    static MICA_PREF_CALLBACK: std::cell::RefCell<Option<Box<dyn Fn()>>> =
        const { std::cell::RefCell::new(None) };
}

unsafe extern "system" fn mica_pref_wnd_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, WM_SETTINGCHANGE, WM_SYSCOLORCHANGE, WM_THEMECHANGED,
    };

    if matches!(msg, WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE) {
        MICA_PREF_CALLBACK.with(|slot| {
            if let Some(cb) = slot.borrow().as_ref() {
                cb();
            }
        });
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

pub(super) struct ListenerInner {
    thread_id: u32,
    join_handle: JoinHandle<()>,
}

impl ListenerInner {
    pub(super) fn shutdown(self) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
        unsafe {
            PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0);
        }
        if std::thread::current().id() != self.join_handle.thread().id() {
            let _ = self.join_handle.join();
        }
    }
}

pub(super) fn spawn_mica_preference_listener<F>(on_change: F) -> Option<ListenerInner>
where
    F: Fn() + Send + 'static,
{
    let listener_id = NEXT_LISTENER_ID.fetch_add(1, Ordering::Relaxed);
    let class_name_utf8 = listener_class_name(listener_id);
    let (tx, rx) = mpsc::sync_channel::<u32>(1);

    let join_handle = std::thread::Builder::new()
        .name(format!("chronophoto-mica-pref-listener-{listener_id}"))
        .spawn(move || {
            use windows_sys::Win32::Foundation::{
                CloseHandle, ERROR_SUCCESS, HANDLE, WAIT_OBJECT_0,
            };
            use windows_sys::Win32::System::Registry::{
                HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, REG_NOTIFY_CHANGE_LAST_SET, RegCloseKey,
                RegNotifyChangeKeyValue, RegOpenKeyExW,
            };
            use windows_sys::Win32::System::Threading::{
                CreateEventW, GetCurrentThreadId, INFINITE,
            };
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                CreateWindowExW, DestroyWindow, DispatchMessageW, GetMessageW, MSG,
                MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW, QS_ALLINPUT, RegisterClassW,
                TranslateMessage, UnregisterClassW, WM_QUIT, WNDCLASSW, WS_OVERLAPPED,
            };

            MICA_PREF_CALLBACK.with(|slot| {
                *slot.borrow_mut() = Some(Box::new(on_change));
            });

            let class_name: Vec<u16> = class_name_utf8.encode_utf16().collect();
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(mica_pref_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: std::ptr::null_mut(),
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            let class_atom = unsafe { RegisterClassW(&wc) };

            // Must be a hidden top-level WS_OVERLAPPED window (never HWND_MESSAGE,
            // which does not receive HWND_BROADCAST WM_SETTINGCHANGE/WM_THEMECHANGED).
            let hwnd = unsafe {
                CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    class_name.as_ptr(),
                    WS_OVERLAPPED,
                    0,
                    0,
                    0,
                    0,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                )
            };

            let mut msg: MSG = unsafe { std::mem::zeroed() };
            // Ensure the thread message queue exists before publishing the thread ID.
            unsafe {
                PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 0);
            }
            let _ = tx.send(unsafe { GetCurrentThreadId() });

            let mut hkey: HKEY = std::ptr::null_mut();
            let reg_opened = unsafe {
                RegOpenKeyExW(
                    HKEY_CURRENT_USER,
                    PERSONALIZE_SUBKEY_UTF16.as_ptr(),
                    0,
                    KEY_NOTIFY,
                    &mut hkey,
                )
            } == ERROR_SUCCESS;

            let reg_event: HANDLE = if reg_opened {
                unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) }
            } else {
                std::ptr::null_mut()
            };

            let arm_reg_watch = |key: HKEY, event: HANDLE| -> bool {
                if key.is_null() || event.is_null() {
                    return false;
                }
                unsafe {
                    RegNotifyChangeKeyValue(key, 0, REG_NOTIFY_CHANGE_LAST_SET, event, 1)
                        == ERROR_SUCCESS
                }
            };

            let mut reg_watch_active = arm_reg_watch(hkey, reg_event);
            let mut quit = false;

            if reg_watch_active {
                let handles = [reg_event];
                loop {
                    let wait = unsafe {
                        MsgWaitForMultipleObjects(
                            handles.len() as u32,
                            handles.as_ptr(),
                            0,
                            INFINITE,
                            QS_ALLINPUT,
                        )
                    };
                    if wait == WAIT_OBJECT_0 {
                        reg_watch_active = arm_reg_watch(hkey, reg_event);
                        MICA_PREF_CALLBACK.with(|slot| {
                            if let Some(cb) = slot.borrow().as_ref() {
                                cb();
                            }
                        });
                        if !reg_watch_active {
                            break;
                        }
                    } else if wait == WAIT_OBJECT_0 + handles.len() as u32 {
                        while unsafe {
                            PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE)
                        } != 0
                        {
                            if msg.message == WM_QUIT {
                                quit = true;
                                break;
                            }
                            unsafe {
                                TranslateMessage(&msg);
                                DispatchMessageW(&msg);
                            }
                        }
                        if quit {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
            // Fall through to window message pumping whenever registry watch was unavailable
            // or failed to re-arm so `WM_SYSCOLORCHANGE | WM_THEMECHANGED | WM_SETTINGCHANGE`
            // notifications still reach `mica_pref_wnd_proc`.
            if !quit && !reg_watch_active && !hwnd.is_null() {
                while unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
                    unsafe {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            }

            if !reg_event.is_null() {
                unsafe { CloseHandle(reg_event) };
            }
            if reg_opened && !hkey.is_null() {
                unsafe { RegCloseKey(hkey) };
            }
            if !hwnd.is_null() {
                unsafe { DestroyWindow(hwnd) };
            }
            if class_atom != 0 {
                unsafe { UnregisterClassW(class_name.as_ptr(), std::ptr::null_mut()) };
            }
            MICA_PREF_CALLBACK.with(|slot| {
                *slot.borrow_mut() = None;
            });
        })
        .ok()?;

    let thread_id = rx.recv().ok()?;
    Some(ListenerInner {
        thread_id,
        join_handle,
    })
}
