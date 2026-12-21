use std::sync::Arc;
use std::thread;

use crate::config::AppPaths;
use crate::ffmpeg::FfmpegEngine;
use crate::recorder::ScreenRecorder;

/// Launches (or brings to front) the native Windows always-on-top floating recorder bar.
/// Excluded from screen captures via `WDA_EXCLUDEFROMCAPTURE` so it never appears in recordings.
#[cfg(windows)]
pub fn show_overlay(
    paths: Arc<AppPaths>,
    ffmpeg: FfmpegEngine,
    recorder: ScreenRecorder,
    editor_url: String,
) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static RUNNING: AtomicBool = AtomicBool::new(false);

    if RUNNING.swap(true, Ordering::SeqCst) {
        if let Some(hwnd) = find_existing_window() {
            unsafe {
                use windows_sys::Win32::UI::WindowsAndMessaging::{
                    SetForegroundWindow, ShowWindow, SW_SHOW,
                };
                ShowWindow(hwnd, SW_SHOW);
                SetForegroundWindow(hwnd);
            }
            return;
        }
    }

    thread::spawn(move || {
        run_overlay_loop(paths, ffmpeg, recorder, editor_url);
        RUNNING.store(false, Ordering::SeqCst);
    });
}

#[cfg(not(windows))]
pub fn show_overlay(
    _paths: Arc<AppPaths>,
    _ffmpeg: FfmpegEngine,
    _recorder: ScreenRecorder,
    _editor_url: String,
) {
}

#[cfg(windows)]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn find_existing_window() -> Option<windows_sys::Win32::Foundation::HWND> {
    use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;
    let cls = to_wide("KidCutRecorderOverlay");
    let hwnd = unsafe { FindWindowW(cls.as_ptr(), std::ptr::null()) };
    if hwnd.is_null() {
        None
    } else {
        Some(hwnd)
    }
}

#[cfg(windows)]
struct OverlayContext {
    paths: Arc<AppPaths>,
    ffmpeg: FfmpegEngine,
    recorder: ScreenRecorder,
    editor_url: String,
    btn_rec: windows_sys::Win32::Foundation::HWND,
    btn_zone: windows_sys::Win32::Foundation::HWND,
    btn_cam: windows_sys::Win32::Foundation::HWND,
    btn_voz: windows_sys::Win32::Foundation::HWND,
    cam_enabled: std::sync::atomic::AtomicBool,
    voz_enabled: std::sync::atomic::AtomicBool,
}

#[cfg(windows)]
const ID_BTN_REC: usize = 1001;
#[cfg(windows)]
const ID_BTN_ZONE: usize = 1002;
#[cfg(windows)]
const ID_BTN_CAM: usize = 1003;
#[cfg(windows)]
const ID_BTN_VOZ: usize = 1004;
#[cfg(windows)]
const ID_BTN_SHOT: usize = 1005;
#[cfg(windows)]
const ID_BTN_FOLDER: usize = 1006;
#[cfg(windows)]
const ID_BTN_EDITOR: usize = 1007;
#[cfg(windows)]
const ID_BTN_HIDE: usize = 1008;
#[cfg(windows)]
const ID_TRAY_SHOW: usize = 2001;
#[cfg(windows)]
const ID_TRAY_EXIT: usize = 2002;
#[cfg(windows)]
const WM_TRAYICON: u32 = 0x8000 + 101;
#[cfg(windows)]
const WDA_EXCLUDEFROMCAPTURE: u32 = 0x00000011;

#[cfg(windows)]
fn run_overlay_loop(
    paths: Arc<AppPaths>,
    ffmpeg: FfmpegEngine,
    recorder: ScreenRecorder,
    editor_url: String,
) {
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{CreateSolidBrush, GetStockObject, DEFAULT_GUI_FONT};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, GetCursorPos, GetMessageW, GetSystemMetrics, GetWindowLongPtrW,
        IsWindowVisible, LoadCursorW, LoadIconW, PostQuitMessage, RegisterClassW,
        SetForegroundWindow, SetWindowDisplayAffinity, SetWindowLongPtrW, SetWindowTextW,
        ShowWindow, TrackPopupMenu, TranslateMessage, BS_PUSHBUTTON, CS_HREDRAW, CS_VREDRAW,
        GWLP_USERDATA, HTCAPTION, IDC_ARROW, IDI_APPLICATION, MF_SEPARATOR, MF_STRING, MSG,
        SM_CXSCREEN, SW_HIDE, SW_SHOW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_COMMAND, WM_DESTROY,
        WM_LBUTTONUP, WM_NCHITTEST, WM_RBUTTONUP, WNDCLASSW, WS_CHILD, WS_EX_APPWINDOW,
        WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
    };

    unsafe fn add_tray_icon(hwnd: HWND, hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON) {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAYICON;
        nid.hIcon = hicon;
        let tip = to_wide("KidCut - Grabador y Estudio 8-Bit");
        let len = tip.len().min(nid.szTip.len());
        nid.szTip[..len].copy_from_slice(&tip[..len]);
        Shell_NotifyIconW(NIM_ADD, &nid);
    }

    unsafe fn remove_tray_icon(hwnd: HWND) {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }

    unsafe fn show_tray_menu(hwnd: HWND, is_recording: bool) {
        let hmenu = CreatePopupMenu();
        if hmenu.is_null() {
            return;
        }
        let show_txt = to_wide("Mostrar Barra Flotante");
        let rec_txt = to_wide(if is_recording { "Detener Grabacion" } else { "Grabar Pantalla" });
        let voz_txt = to_wide("Alternar KidNoez (VOZ)");
        let shot_txt = to_wide("Captura PNG");
        let folder_txt = to_wide("Abrir Carpeta Grabaciones");
        let editor_txt = to_wide("Abrir Editor KidCut");
        let exit_txt = to_wide("Cerrar Barra");

        AppendMenuW(hmenu, MF_STRING, ID_TRAY_SHOW, show_txt.as_ptr());
        AppendMenuW(hmenu, MF_STRING, ID_BTN_REC, rec_txt.as_ptr());
        AppendMenuW(hmenu, MF_STRING, ID_BTN_VOZ, voz_txt.as_ptr());
        AppendMenuW(hmenu, MF_STRING, ID_BTN_SHOT, shot_txt.as_ptr());
        AppendMenuW(hmenu, MF_STRING, ID_BTN_FOLDER, folder_txt.as_ptr());
        AppendMenuW(hmenu, MF_STRING, ID_BTN_EDITOR, editor_txt.as_ptr());
        AppendMenuW(hmenu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(hmenu, MF_STRING, ID_TRAY_EXIT, exit_txt.as_ptr());

        let mut pt = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(hmenu, TPM_LEFTALIGN | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, std::ptr::null());
        DestroyMenu(hmenu);
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_NCHITTEST => {
                // Allow dragging the floating bar by its background
                let hit = DefWindowProcW(hwnd, msg, wparam, lparam);
                if hit == 1 {
                    HTCAPTION as LRESULT
                } else {
                    hit
                }
            }
            WM_COMMAND => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayContext;
                if !ptr.is_null() {
                    let ctx = &*ptr;
                    let id = wparam & 0xFFFF;
                    match id {
                        ID_BTN_REC => {
                            let (is_rec, _, _, _) = ctx.recorder.status();
                            if is_rec {
                                ctx.recorder.stop();
                                let txt = to_wide("REC");
                                SetWindowTextW(ctx.btn_rec, txt.as_ptr());
                            } else {
                                let use_cam = ctx.cam_enabled.load(std::sync::atomic::Ordering::Relaxed);
                                if ctx
                                    .recorder
                                    .start_with_options(&ctx.ffmpeg, 30, true, true, use_cam, true)
                                    .is_ok()
                                {
                                    let txt = to_wide("STOP");
                                    SetWindowTextW(ctx.btn_rec, txt.as_ptr());
                                }
                            }
                        }
                        ID_BTN_ZONE => {
                            if ctx.recorder.get_region().is_some() {
                                ctx.recorder.set_region(None);
                                let txt = to_wide("ZONA");
                                SetWindowTextW(ctx.btn_zone, txt.as_ptr());
                            } else if let Some(r) = crate::region_picker::pick_region_interactive() {
                                ctx.recorder.set_region(Some(r));
                                let txt = to_wide("ZONA*");
                                SetWindowTextW(ctx.btn_zone, txt.as_ptr());
                            }
                        }
                        ID_BTN_CAM => {
                            let next = !ctx.cam_enabled.load(std::sync::atomic::Ordering::Relaxed);
                            ctx.cam_enabled.store(next, std::sync::atomic::Ordering::Relaxed);
                            let txt = to_wide(if next { "CAM*" } else { "CAM" });
                            SetWindowTextW(ctx.btn_cam, txt.as_ptr());
                        }
                        ID_BTN_VOZ => {
                            let kidnoez_exe = ctx.paths.base_dir.join("voz").join("KidNoez.exe");
                            if kidnoez_exe.is_file() {
                                let _ = std::process::Command::new(&kidnoez_exe)
                                    .current_dir(ctx.paths.base_dir.join("voz"))
                                    .spawn();
                            } else {
                                let next = !ctx.voz_enabled.load(std::sync::atomic::Ordering::Relaxed);
                                ctx.voz_enabled.store(next, std::sync::atomic::Ordering::Relaxed);
                                let mut cfg = crate::kidnoez::KidNoezConfig::load_from(&ctx.paths.kidnoez_ini)
                                    .unwrap_or_default();
                                cfg.on = next;
                                let _ = cfg.save_to(&ctx.paths.kidnoez_ini);
                                let txt = to_wide(if next { "VOZ*" } else { "VOZ" });
                                SetWindowTextW(ctx.btn_voz, txt.as_ptr());
                            }
                        }
                        ID_BTN_SHOT => {
                            let _ = ctx.recorder.take_screenshot(&ctx.ffmpeg);
                        }
                        ID_BTN_FOLDER => {
                            let _ = crate::launcher::reveal_in_explorer(
                                ctx.recorder.recordings_dir(),
                                &ctx.paths.exports_dir,
                            );
                        }
                        ID_BTN_EDITOR => {
                            crate::launcher::open_in_browser(&ctx.editor_url);
                        }
                        ID_BTN_HIDE => {
                            ShowWindow(hwnd, SW_HIDE);
                        }
                        ID_TRAY_SHOW => {
                            ShowWindow(hwnd, SW_SHOW);
                            SetForegroundWindow(hwnd);
                        }
                        ID_TRAY_EXIT => {
                            DestroyWindow(hwnd);
                        }
                        _ => {}
                    }
                }
                0
            }
            WM_TRAYICON => {
                let mouse_msg = (lparam & 0xFFFF) as u32;
                if mouse_msg == WM_LBUTTONUP {
                    if IsWindowVisible(hwnd) != 0 {
                        ShowWindow(hwnd, SW_HIDE);
                    } else {
                        ShowWindow(hwnd, SW_SHOW);
                        SetForegroundWindow(hwnd);
                    }
                } else if mouse_msg == WM_RBUTTONUP {
                    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayContext;
                    let is_rec = if !ptr.is_null() {
                        (*ptr).recorder.status().0
                    } else {
                        false
                    };
                    show_tray_menu(hwnd, is_rec);
                }
                0
            }
            WM_DESTROY => {
                remove_tray_icon(hwnd);
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayContext;
                if !ptr.is_null() {
                    drop(Box::from_raw(ptr));
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                }
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    unsafe {
        let hinstance = GetModuleHandleW(std::ptr::null());
        let cls_name = to_wide("KidCutRecorderOverlay");
        let bg_brush = CreateSolidBrush(0x001A0A0D); // #0d0a1a BGR

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbrBackground: bg_brush,
            lpszMenuName: std::ptr::null(),
            lpszClassName: cls_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let bar_w = 530;
        let bar_h = 42;
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let pos_x = (screen_w - bar_w) / 2;
        let pos_y = 14;
        let title = to_wide("KidCut Grabador");

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_APPWINDOW,
            cls_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP | WS_VISIBLE,
            pos_x,
            pos_y,
            bar_w,
            bar_h,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinstance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }

        // Hide this bar from its own screen recordings
        SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);

        let btn_cls = to_wide("BUTTON");
        let font = GetStockObject(DEFAULT_GUI_FONT);

        let make_btn = |label: &str, x: i32, w: i32, id: usize| -> HWND {
            let text = to_wide(label);
            let h = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                text.as_ptr(),
                WS_CHILD | WS_VISIBLE | (BS_PUSHBUTTON as u32),
                x,
                7,
                w,
                28,
                hwnd,
                id as _,
                hinstance,
                std::ptr::null(),
            );
            let _ = font;
            h
        };

        let voz_initial_on = crate::kidnoez::KidNoezConfig::load_from(&paths.kidnoez_ini)
            .map(|c| c.on)
            .unwrap_or(false);

        let btn_rec = make_btn("REC", 8, 56, ID_BTN_REC);
        let btn_zone = make_btn("ZONA", 70, 58, ID_BTN_ZONE);
        let btn_cam = make_btn("CAM", 134, 52, ID_BTN_CAM);
        let btn_voz = make_btn(if voz_initial_on { "VOZ*" } else { "VOZ" }, 192, 56, ID_BTN_VOZ);
        let _ = make_btn("CAPTURA", 254, 68, ID_BTN_SHOT);
        let _ = make_btn("CARPETA", 328, 68, ID_BTN_FOLDER);
        let _ = make_btn("EDITOR", 402, 62, ID_BTN_EDITOR);
        let _ = make_btn("X", 470, 42, ID_BTN_HIDE);

        let ctx = Box::new(OverlayContext {
            paths,
            ffmpeg,
            recorder,
            editor_url,
            btn_rec,
            btn_zone,
            btn_cam,
            btn_voz,
            cam_enabled: std::sync::atomic::AtomicBool::new(false),
            voz_enabled: std::sync::atomic::AtomicBool::new(voz_initial_on),
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(ctx) as isize);

        // Register system tray icon (falls back to standard app icon if resource 1 is unavailable)
        let tray_icon = {
            let custom = LoadIconW(hinstance, 1usize as *const u16);
            if custom.is_null() {
                LoadIconW(std::ptr::null_mut(), IDI_APPLICATION)
            } else {
                custom
            }
        };
        add_tray_icon(hwnd, tray_icon);

        ShowWindow(hwnd, SW_SHOW);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
