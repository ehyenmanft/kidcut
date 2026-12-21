use std::sync::Arc;
use std::thread;

use crate::config::AppPaths;
use crate::ffmpeg::FfmpegEngine;
use crate::recorder::ScreenRecorder;

#[cfg(windows)]
pub static REQUEST_OPEN_BUBBLE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
#[cfg(windows)]
pub static REQUEST_OPEN_STUDIO: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
#[cfg(windows)]
pub static REQUEST_CLOSE_BUBBLE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
#[cfg(windows)]
pub static HANDLE_BUBBLE_EXTERNALLY: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Launches (or brings to front) the native Windows always-on-top floating recorder bar.
/// Excluded from screen captures via `WDA_EXCLUDEFROMCAPTURE` so it never appears in recordings.
/// Uses `WS_EX_APPWINDOW` so it stays visible on the Windows taskbar alongside the tray icon.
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
    status_label: windows_sys::Win32::Foundation::HWND,
    cam_enabled: std::sync::atomic::AtomicBool,
    voz_enabled: std::sync::atomic::AtomicBool,
    rec_start: std::sync::Mutex<Option<std::time::Instant>>,
}

#[cfg(windows)]
fn format_elapsed(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{:02}:{:02}:{:02}", h, m, s)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}

#[cfg(windows)]
const ID_TIMER_REC: usize = 3001;
#[cfg(windows)]
const WM_TIMER: u32 = 0x0113;

#[cfg(windows)]
const ID_BTN_REC: usize = 1001;
#[cfg(windows)]
const ID_BTN_ZONE: usize = 1002;
#[cfg(windows)]
const ID_BTN_CAM: usize = 1003;
#[cfg(windows)]
const ID_BTN_BG: usize = 1010;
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
const ID_LBL_STATUS: usize = 1009;
#[cfg(windows)]
const ID_TRAY_SHOW: usize = 2001;
#[cfg(windows)]
const ID_TRAY_EXIT: usize = 2002;
#[cfg(windows)]
const WM_TRAYICON: u32 = 0x8000 + 101;
#[cfg(windows)]
const WM_DRAWITEM: u32 = 0x002B;
#[cfg(windows)]
const WDA_EXCLUDEFROMCAPTURE: u32 = 0x00000011;
#[cfg(windows)]
const BS_OWNERDRAW: u32 = 0x0000000B;

// BGR COLORREFs for dark retro palette + clear green/red state indicators
#[cfg(windows)]
const COL_BAR_BG: u32 = 0x001A0A0D;      // #0d0a1a
#[cfg(windows)]
const COL_ON_BG: u32 = 0x00225514;       // deep green
#[cfg(windows)]
const COL_ON_BORDER: u32 = 0x0014FF39;   // #39ff14 neon green
#[cfg(windows)]
const COL_OFF_BG: u32 = 0x00241A55;      // deep red
#[cfg(windows)]
const COL_OFF_BORDER: u32 = 0x004433FF;  // #ff3344 vivid red
#[cfg(windows)]
const COL_ACT_BG: u32 = 0x004A1E24;      // #241e4a retro panel
#[cfg(windows)]
const COL_ACT_BORDER: u32 = 0x00FFF000;  // #00f0ff cyan
#[cfg(windows)]
const COL_TEXT: u32 = 0x00FFE6F0;        // #f0e6ff light text

#[cfg(windows)]
#[repr(C)]
struct DrawItemStruct {
    ctl_type: u32,
    ctl_id: u32,
    item_id: u32,
    item_action: u32,
    item_state: u32,
    hwnd_item: windows_sys::Win32::Foundation::HWND,
    hdc: windows_sys::Win32::Graphics::Gdi::HDC,
    rc_item: windows_sys::Win32::Foundation::RECT,
    item_data: usize,
}

#[cfg(windows)]
fn is_kidnoez_running() -> bool {
    let mut cmd = std::process::Command::new("tasklist");
    cmd.args(["/FI", "IMAGENAME eq KidNoez.exe", "/NH"]);
    crate::ffmpeg::hide_window(&mut cmd);
    cmd.output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_ascii_lowercase().contains("kidnoez.exe"))
        .unwrap_or(false)
}

#[cfg(windows)]
fn run_overlay_loop(
    paths: Arc<AppPaths>,
    ffmpeg: FfmpegEngine,
    recorder: ScreenRecorder,
    editor_url: String,
) {
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW, Ellipse, FillRect,
        InvalidateRect, RoundRect, SelectObject, SetBkMode, SetTextColor, DT_CENTER, DT_SINGLELINE,
        DT_VCENTER, FW_BOLD, PS_SOLID, TRANSPARENT,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, GetCursorPos, GetMessageW, GetSystemMetrics, GetWindowLongPtrW,
        IsWindowVisible, LoadCursorW, LoadIconW, LoadImageW, PostQuitMessage, RegisterClassW,
        SendMessageW, SetForegroundWindow, SetTimer, SetWindowDisplayAffinity, SetWindowLongPtrW,
        SetWindowTextW, ShowWindow, KillTimer, TrackPopupMenu, TranslateMessage, CS_HREDRAW,
        CS_VREDRAW, GWLP_USERDATA, HTCAPTION, IDC_ARROW, IDI_APPLICATION, IMAGE_ICON,
        LR_DEFAULTSIZE, LR_LOADFROMFILE, MF_SEPARATOR, MF_STRING, MSG, SM_CXSCREEN, SW_HIDE,
        SW_SHOW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_COMMAND, WM_DESTROY, WM_LBUTTONUP,
        WM_NCHITTEST, WM_RBUTTONUP, WM_SETICON, WNDCLASSW, WS_CHILD, WS_EX_APPWINDOW,
        WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
    };
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    const WM_CTLCOLORSTATIC: u32 = 0x0138;
    const SS_CENTER: u32 = 0x0001;
    const SS_CENTERIMAGE: u32 = 0x0200;

    unsafe fn set_status(ctx: &OverlayContext, msg: &str) {
        let wide = to_wide(msg);
        SetWindowTextW(ctx.status_label, wide.as_ptr());
        InvalidateRect(ctx.status_label, std::ptr::null(), 1);
    }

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
        let cam_bg_txt = to_wide("Camara y Fondos IA");
        let voz_txt = to_wide("Abrir KidNoez (VOZ)");
        let shot_txt = to_wide("Captura PNG");
        let folder_txt = to_wide("Abrir Carpeta Grabaciones");
        let editor_txt = to_wide("Abrir Editor KidCut");
        let exit_txt = to_wide("Cerrar Barra");

        AppendMenuW(hmenu, MF_STRING, ID_TRAY_SHOW, show_txt.as_ptr());
        AppendMenuW(hmenu, MF_STRING, ID_BTN_REC, rec_txt.as_ptr());
        AppendMenuW(hmenu, MF_STRING, ID_BTN_BG, cam_bg_txt.as_ptr());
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

    unsafe fn draw_button(dis: &DrawItemStruct, ctx: &OverlayContext) {
        use std::sync::atomic::Ordering;
        let id = dis.ctl_id as usize;
        let is_pressed = (dis.item_state & 0x0001) != 0;

        let (icon, label, state_opt): (&str, &str, Option<bool>) = match id {
            ID_BTN_REC => {
                let on = ctx.recorder.status().0;
                (if on { "■" } else { "●" }, if on { "STOP" } else { "REC" }, Some(on))
            }
            ID_BTN_ZONE => {
                let on = ctx.recorder.get_region().is_some();
                ("⊞", "ZONA", Some(on))
            }
            ID_BTN_CAM => {
                let on = ctx.cam_enabled.load(Ordering::Relaxed);
                ("📷", "CAM", Some(on))
            }
            ID_BTN_BG => ("🎨", "FOND", None),
            ID_BTN_VOZ => {
                let on = ctx.voz_enabled.load(Ordering::Relaxed);
                ("🎙", "VOZ", Some(on))
            }
            ID_BTN_SHOT => ("📸", "FOTO", None),
            ID_BTN_FOLDER => ("📁", "VER", None),
            ID_BTN_EDITOR => ("✂", "EDIT", None),
            ID_BTN_HIDE => ("✖", "OCUL", None),
            _ => ("?", "?", None),
        };

        let (bg_col, border_col, dot_col) = match state_opt {
            Some(true) => (COL_ON_BG, COL_ON_BORDER, Some(COL_ON_BORDER)),
            Some(false) => (COL_OFF_BG, COL_OFF_BORDER, Some(COL_OFF_BORDER)),
            None => (COL_ACT_BG, COL_ACT_BORDER, None),
        };

        let hdc = dis.hdc;
        let rc = dis.rc_item;

        // Clear outer frame to bar background so rounded corners stay crisp
        let outer_brush = CreateSolidBrush(COL_BAR_BG);
        FillRect(hdc, &rc, outer_brush);
        DeleteObject(outer_brush as _);

        let bg_brush = CreateSolidBrush(if is_pressed { 0x00332244 } else { bg_col });
        let pen = CreatePen(PS_SOLID, 2, border_col);
        let old_brush = SelectObject(hdc, bg_brush as _);
        let old_pen = SelectObject(hdc, pen as _);

        RoundRect(hdc, rc.left + 1, rc.top + 1, rc.right - 1, rc.bottom - 1, 8, 8);

        SelectObject(hdc, old_brush);
        SelectObject(hdc, old_pen);
        DeleteObject(bg_brush as _);
        DeleteObject(pen as _);

        // Small bright green/red LED dot in top-right corner for toggle buttons
        if let Some(dot) = dot_col {
            let dot_brush = CreateSolidBrush(dot);
            let dot_pen = CreatePen(PS_SOLID, 1, dot);
            let ob = SelectObject(hdc, dot_brush as _);
            let op = SelectObject(hdc, dot_pen as _);
            Ellipse(hdc, rc.right - 11, rc.top + 4, rc.right - 4, rc.top + 11);
            SelectObject(hdc, ob);
            SelectObject(hdc, op);
            DeleteObject(dot_brush as _);
            DeleteObject(dot_pen as _);
        }

        // Draw crisp centered icon (top) + short label (bottom)
        let icon_face = to_wide("Segoe UI Emoji");
        let icon_font = CreateFontW(
            18, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 1, 0, 0, 0, 0, icon_face.as_ptr(),
        );
        let old_font = SelectObject(hdc, icon_font as _);
        SetBkMode(hdc, TRANSPARENT as i32);
        SetTextColor(hdc, COL_TEXT);

        let press_off = if is_pressed { 1 } else { 0 };
        let mut icon_text = to_wide(icon);
        let mut icon_rc = RECT {
            left: rc.left,
            top: rc.top + 3 + press_off,
            right: rc.right - if dot_col.is_some() { 4 } else { 0 },
            bottom: rc.bottom - 16 + press_off,
        };
        DrawTextW(
            hdc,
            icon_text.as_mut_ptr(),
            -1,
            &mut icon_rc,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(hdc, old_font);
        DeleteObject(icon_font as _);

        let lbl_face = to_wide("Segoe UI");
        let lbl_font = CreateFontW(
            11, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 1, 0, 0, 0, 0, lbl_face.as_ptr(),
        );
        let old_lbl_font = SelectObject(hdc, lbl_font as _);
        let mut lbl_text = to_wide(label);
        let mut lbl_rc = RECT {
            left: rc.left,
            top: rc.bottom - 17 + press_off,
            right: rc.right,
            bottom: rc.bottom - 3 + press_off,
        };
        DrawTextW(
            hdc,
            lbl_text.as_mut_ptr(),
            -1,
            &mut lbl_rc,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(hdc, old_lbl_font);
        DeleteObject(lbl_font as _);
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_NCHITTEST => {
                let hit = DefWindowProcW(hwnd, msg, wparam, lparam);
                if hit == 1 {
                    HTCAPTION as LRESULT
                } else {
                    hit
                }
            }
            WM_DRAWITEM => {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayContext;
                if !ptr.is_null() && lparam != 0 {
                    let dis = &*(lparam as *const DrawItemStruct);
                    draw_button(dis, &*ptr);
                    return 1;
                }
                0
            }
            WM_CTLCOLORSTATIC => {
                let hdc = wparam as windows_sys::Win32::Graphics::Gdi::HDC;
                SetBkMode(hdc, TRANSPARENT as i32);
                SetTextColor(hdc, 0x0000D2FF); // arcade gold BGR
                CreateSolidBrush(COL_BAR_BG) as LRESULT
            }
            WM_TIMER => {
                if wparam == ID_TIMER_REC {
                    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayContext;
                    if !ptr.is_null() {
                        let ctx = &*ptr;
                        if ctx.recorder.status().0 {
                            let elapsed = ctx
                                .rec_start
                                .lock()
                                .ok()
                                .and_then(|g| g.map(|t| t.elapsed().as_secs()))
                                .unwrap_or(0);
                            let cam_txt = if ctx.cam_enabled.load(std::sync::atomic::Ordering::Relaxed) {
                                " + camara"
                            } else {
                                ""
                            };
                            set_status(
                                ctx,
                                &format!(
                                    "● REC {} — Grabando (30 FPS + audio + voz{})",
                                    format_elapsed(elapsed),
                                    cam_txt
                                ),
                            );
                        } else {
                            KillTimer(hwnd, ID_TIMER_REC);
                            if let Ok(mut g) = ctx.rec_start.lock() {
                                *g = None;
                            }
                            InvalidateRect(ctx.btn_rec, std::ptr::null(), 1);
                        }
                    }
                }
                0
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
                                let elapsed = ctx
                                    .rec_start
                                    .lock()
                                    .ok()
                                    .and_then(|mut g| g.take().map(|t| t.elapsed().as_secs()))
                                    .unwrap_or(0);
                                KillTimer(hwnd, ID_TIMER_REC);
                                ctx.recorder.stop();
                                set_status(
                                    ctx,
                                    &format!(
                                        "■ Detenido ({}) — guardando y mezclando MP4...",
                                        format_elapsed(elapsed)
                                    ),
                                );
                            } else {
                                let use_cam = ctx.cam_enabled.load(std::sync::atomic::Ordering::Relaxed);
                                match ctx
                                    .recorder
                                    .start_with_options(&ctx.ffmpeg, 30, true, true, use_cam, true)
                                {
                                    Ok(()) => {
                                        if let Ok(mut g) = ctx.rec_start.lock() {
                                            *g = Some(std::time::Instant::now());
                                        }
                                        SetTimer(hwnd, ID_TIMER_REC, 500, None);
                                        let cam_txt = if use_cam { " + camara" } else { "" };
                                        set_status(
                                            ctx,
                                            &format!("● REC 00:00 — Grabando (30 FPS + audio + voz{})", cam_txt),
                                        );
                                    }
                                    Err(e) => {
                                        set_status(ctx, &format!("Error al grabar: {}", e));
                                    }
                                }
                            }
                            InvalidateRect(ctx.btn_rec, std::ptr::null(), 1);
                        }
                        ID_BTN_ZONE => {
                            if ctx.recorder.get_region().is_some() {
                                ctx.recorder.set_region(None);
                                set_status(ctx, "Zona quitada: grabando pantalla completa");
                            } else {
                                set_status(ctx, "Arrastra en pantalla para elegir zona (ESC cancela)...");
                                if let Some(r) = crate::region_picker::pick_region_interactive() {
                                    ctx.recorder.set_region(Some(r));
                                    set_status(ctx, &format!("Zona activa: {}x{} en ({}, {})", r.width, r.height, r.x, r.y));
                                } else {
                                    set_status(ctx, "Seleccion de zona cancelada");
                                }
                            }
                            InvalidateRect(ctx.btn_zone, std::ptr::null(), 1);
                        }
                        ID_BTN_CAM => {
                            let next = !ctx.cam_enabled.load(std::sync::atomic::Ordering::Relaxed);
                            ctx.cam_enabled.store(next, std::sync::atomic::Ordering::Relaxed);
                            set_status(ctx, if next {
                                "Camara PiP ACTIVADA (se incluira al grabar)"
                            } else {
                                "Camara PiP DESACTIVADA"
                            });
                            InvalidateRect(ctx.btn_cam, std::ptr::null(), 1);
                        }
                        ID_BTN_BG => {
                            set_status(ctx, "Abriendo burbuja de camara (hover ⚙ para configurar)...");
                            if HANDLE_BUBBLE_EXTERNALLY.load(std::sync::atomic::Ordering::Relaxed) {
                                REQUEST_OPEN_BUBBLE.store(true, std::sync::atomic::Ordering::Relaxed);
                            } else {
                                let bubble_url = format!("{}?open=bubble", ctx.editor_url);
                                crate::launcher::open_in_browser_sized(&bubble_url, 320, 320);
                            }
                        }
                        ID_BTN_VOZ => {
                            let kidnoez_exe = ctx.paths.base_dir.join("voz").join("KidNoez.exe");
                            if kidnoez_exe.is_file() {
                                let _ = std::process::Command::new(&kidnoez_exe)
                                    .current_dir(ctx.paths.base_dir.join("voz"))
                                    .spawn();
                                ctx.voz_enabled.store(true, std::sync::atomic::Ordering::Relaxed);
                                set_status(ctx, "Abriendo KidNoez (mejora de voz en vivo)...");
                            } else {
                                let next = !ctx.voz_enabled.load(std::sync::atomic::Ordering::Relaxed);
                                ctx.voz_enabled.store(next, std::sync::atomic::Ordering::Relaxed);
                                let mut cfg = crate::kidnoez::KidNoezConfig::load_from(&ctx.paths.kidnoez_ini)
                                    .unwrap_or_default();
                                cfg.on = next;
                                let _ = cfg.save_to(&ctx.paths.kidnoez_ini);
                                set_status(ctx, if next {
                                    "KidNoez (VOZ) ACTIVADO"
                                } else {
                                    "KidNoez (VOZ) DESACTIVADO"
                                });
                            }
                            InvalidateRect(ctx.btn_voz, std::ptr::null(), 1);
                        }
                        ID_BTN_SHOT => {
                            set_status(ctx, "Tomando captura PNG de pantalla...");
                            match ctx.recorder.take_screenshot(&ctx.ffmpeg) {
                                Ok(_) => set_status(ctx, "Captura PNG guardada en KidCut_Grabaciones"),
                                Err(e) => set_status(ctx, &format!("Error captura: {}", e)),
                            }
                        }
                        ID_BTN_FOLDER => {
                            set_status(ctx, "Abriendo carpeta de grabaciones...");
                            let _ = crate::launcher::reveal_in_explorer(
                                ctx.recorder.recordings_dir(),
                                &ctx.paths.exports_dir,
                            );
                        }
                        ID_BTN_EDITOR => {
                            set_status(ctx, "Abriendo editor KidCut...");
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
        let bg_brush = CreateSolidBrush(COL_BAR_BG);

        // Load KidCut icon: prefer icon.ico next to the executable, then embedded resource, then default
        let ico_path = paths.base_dir.join("icon.ico");
        let app_icon = {
            let from_file = if ico_path.is_file() {
                let wide_ico = to_wide(&ico_path.display().to_string());
                LoadImageW(
                    std::ptr::null_mut(),
                    wide_ico.as_ptr(),
                    IMAGE_ICON,
                    0,
                    0,
                    LR_LOADFROMFILE | LR_DEFAULTSIZE,
                )
            } else {
                std::ptr::null_mut()
            };
            if !from_file.is_null() {
                from_file
            } else {
                let custom = LoadIconW(hinstance, 1usize as *const u16);
                if !custom.is_null() {
                    custom
                } else {
                    LoadIconW(std::ptr::null_mut(), IDI_APPLICATION)
                }
            }
        };

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: app_icon,
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbrBackground: bg_brush,
            lpszMenuName: std::ptr::null(),
            lpszClassName: cls_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let bar_w = 500;
        let bar_h = 80;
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
        let make_btn = |x: i32, id: usize| -> HWND {
            let empty = to_wide("");
            CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                empty.as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_OWNERDRAW,
                x,
                6,
                48,
                46,
                hwnd,
                id as _,
                hinstance,
                std::ptr::null(),
            )
        };

        let voz_initial_on = is_kidnoez_running()
            || crate::kidnoez::KidNoezConfig::load_from(&paths.kidnoez_ini)
                .map(|c| c.on)
                .unwrap_or(false);

        let btn_rec = make_btn(8, ID_BTN_REC);
        let btn_zone = make_btn(62, ID_BTN_ZONE);
        let btn_cam = make_btn(116, ID_BTN_CAM);
        let _ = make_btn(170, ID_BTN_BG);
        let btn_voz = make_btn(224, ID_BTN_VOZ);
        let _ = make_btn(284, ID_BTN_SHOT);
        let _ = make_btn(338, ID_BTN_FOLDER);
        let _ = make_btn(392, ID_BTN_EDITOR);
        let _ = make_btn(446, ID_BTN_HIDE);

        let static_cls = to_wide("STATIC");
        let init_status = to_wide("Listo — pulsa un boton para iniciar");
        let status_label = CreateWindowExW(
            0,
            static_cls.as_ptr(),
            init_status.as_ptr(),
            WS_CHILD | WS_VISIBLE | SS_CENTER | SS_CENTERIMAGE,
            8,
            56,
            bar_w - 16,
            20,
            hwnd,
            ID_LBL_STATUS as _,
            hinstance,
            std::ptr::null(),
        );
        let st_face = to_wide("Segoe UI");
        let st_font = CreateFontW(
            13, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 1, 0, 0, 0, 0, st_face.as_ptr(),
        );
        SendMessageW(status_label, 0x0030 /* WM_SETFONT */, st_font as usize, 1);

        let ctx = Box::new(OverlayContext {
            paths,
            ffmpeg,
            recorder,
            editor_url,
            btn_rec,
            btn_zone,
            btn_cam,
            btn_voz,
            status_label,
            cam_enabled: std::sync::atomic::AtomicBool::new(false),
            voz_enabled: std::sync::atomic::AtomicBool::new(voz_initial_on),
            rec_start: std::sync::Mutex::new(None),
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(ctx) as isize);

        // Apply KidCut icon to both taskbar (ICON_BIG/ICON_SMALL) and system tray
        SendMessageW(hwnd, WM_SETICON, ICON_BIG, app_icon as isize);
        SendMessageW(hwnd, WM_SETICON, ICON_SMALL, app_icon as isize);
        add_tray_icon(hwnd, app_icon);

        ShowWindow(hwnd, SW_SHOW);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
