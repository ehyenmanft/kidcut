use crate::recorder::RegionRect;

/// Opens a translucent fullscreen Win32 overlay where the user drags a rectangle to pick
/// the recording region. Returns `None` if cancelled (ESC / right-click / too small).
#[cfg(windows)]
pub fn pick_region_interactive() -> Option<RegionRect> {
    use std::sync::{Arc, Mutex};
    use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        CreatePen, CreateSolidBrush, DeleteObject, FillRect, GetStockObject, Rectangle,
        SelectObject, NULL_BRUSH, PS_SOLID,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
        GetSystemMetrics, GetWindowLongPtrW, LoadCursorW, PostQuitMessage, RegisterClassW,
        SetLayeredWindowAttributes, SetWindowLongPtrW, ShowWindow, TranslateMessage,
        CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, IDC_CROSS, LWA_ALPHA, MSG, SM_CXSCREEN, SM_CYSCREEN,
        SW_SHOW, WM_DESTROY, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
        WM_PAINT, WM_RBUTTONDOWN, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
        WS_POPUP, WS_VISIBLE,
    };
    const VK_ESCAPE: usize = 0x1B;

    struct PickerState {
        dragging: bool,
        start_x: i32,
        start_y: i32,
        curr_x: i32,
        curr_y: i32,
        result: Arc<Mutex<Option<RegionRect>>>,
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PickerState;
        match msg {
            WM_LBUTTONDOWN => {
                if !ptr.is_null() {
                    let st = &mut *ptr;
                    let x = (lparam & 0xFFFF) as i16 as i32;
                    let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                    st.dragging = true;
                    st.start_x = x;
                    st.start_y = y;
                    st.curr_x = x;
                    st.curr_y = y;
                }
                0
            }
            WM_MOUSEMOVE => {
                if !ptr.is_null() {
                    let st = &mut *ptr;
                    if st.dragging {
                        st.curr_x = (lparam & 0xFFFF) as i16 as i32;
                        st.curr_y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                        windows_sys::Win32::Graphics::Gdi::InvalidateRect(hwnd, std::ptr::null(), 1);
                    }
                }
                0
            }
            WM_LBUTTONUP => {
                if !ptr.is_null() {
                    let st = &mut *ptr;
                    if st.dragging {
                        st.dragging = false;
                        let end_x = (lparam & 0xFFFF) as i16 as i32;
                        let end_y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                        let x = st.start_x.min(end_x);
                        let y = st.start_y.min(end_y);
                        let w = (st.start_x - end_x).abs();
                        let h = (st.start_y - end_y).abs();
                        if let Ok(mut res) = st.result.lock() {
                            *res = RegionRect { x, y, width: w, height: h }.normalized();
                        }
                    }
                }
                DestroyWindow(hwnd);
                0
            }
            WM_RBUTTONDOWN => {
                DestroyWindow(hwnd);
                0
            }
            WM_KEYDOWN => {
                if wparam == VK_ESCAPE {
                    DestroyWindow(hwnd);
                }
                0
            }
            WM_PAINT => {
                let mut ps = std::mem::zeroed();
                let hdc = windows_sys::Win32::Graphics::Gdi::BeginPaint(hwnd, &mut ps);
                let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
                let bg = CreateSolidBrush(0x00101010 as COLORREF);
                FillRect(hdc, &rc, bg);
                DeleteObject(bg as _);

                if !ptr.is_null() {
                    let st = &*ptr;
                    if st.dragging {
                        let pen = CreatePen(PS_SOLID, 3, 0x0000D2FF as COLORREF); // gold BGR
                        let old_pen = SelectObject(hdc, pen as _);
                        let old_brush = SelectObject(hdc, GetStockObject(NULL_BRUSH));
                        Rectangle(
                            hdc,
                            st.start_x.min(st.curr_x),
                            st.start_y.min(st.curr_y),
                            st.start_x.max(st.curr_x),
                            st.start_y.max(st.curr_y),
                        );
                        SelectObject(hdc, old_brush);
                        SelectObject(hdc, old_pen);
                        DeleteObject(pen as _);
                    }
                }
                windows_sys::Win32::Graphics::Gdi::EndPaint(hwnd, &ps);
                0
            }
            WM_DESTROY => {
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

    let result = Arc::new(Mutex::new(None));
    let cls: Vec<u16> = "KidCutRegionPicker\0".encode_utf16().collect();
    let title: Vec<u16> = "Seleccionar Zona\0".encode_utf16().collect();

    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_CROSS),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: cls.as_ptr(),
        };
        RegisterClassW(&wc);

        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
            cls.as_ptr(),
            title.as_ptr(),
            WS_POPUP | WS_VISIBLE,
            0,
            0,
            w,
            h,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return None;
        }
        SetLayeredWindowAttributes(hwnd, 0, 95, LWA_ALPHA);

        let state = Box::new(PickerState {
            dragging: false,
            start_x: 0,
            start_y: 0,
            curr_x: 0,
            curr_y: 0,
            result: Arc::clone(&result),
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
        ShowWindow(hwnd, SW_SHOW);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    result.lock().ok().and_then(|r| *r)
}

#[cfg(not(windows))]
pub fn pick_region_interactive() -> Option<RegionRect> {
    None
}
