//! Native Windows desktop primitives for ai-tool.
//! MVP: enumerate visible top-level windows. No sidecar, no screenshot yet.

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub title: String,
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

#[cfg(windows)]
pub fn list_windows(limit: usize) -> Vec<WindowInfo> {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, IsIconic, IsWindowVisible,
    };

    unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let out = &mut *(lparam as *mut Vec<WindowInfo>);
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return 1;
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return 1;
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if n <= 0 {
            return 1;
        }
        let title = String::from_utf16_lossy(&buf[..n as usize])
            .trim()
            .to_string();
        if title.is_empty() {
            return 1;
        }
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return 1;
        }
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        if width <= 0 || height <= 0 {
            return 1;
        }
        out.push(WindowInfo {
            title,
            left: rect.left,
            top: rect.top,
            width,
            height,
        });
        1
    }

    let mut out: Vec<WindowInfo> = Vec::new();
    unsafe {
        EnumWindows(Some(callback), &mut out as *mut _ as LPARAM);
    }
    out.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    out.truncate(limit.clamp(1, 1000));
    out
}

#[cfg(not(windows))]
pub fn list_windows(_limit: usize) -> Vec<WindowInfo> {
    Vec::new()
}

#[cfg(windows)]
pub fn click_at(x: i32, y: i32, execute: bool) -> Result<(), String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        mouse_event, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SetCursorPos, SM_CXSCREEN, SM_CYSCREEN, SM_XVIRTUALSCREEN,
        SM_YVIRTUALSCREEN,
    };

    let (left, top, width, height) = unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXSCREEN),
            GetSystemMetrics(SM_CYSCREEN),
        )
    };
    if x < left || y < top || x >= left + width || y >= top + height {
        return Err(format!(
            "point ({x},{y}) is outside virtual screen ({left},{top},{width},{height})"
        ));
    }
    if !execute {
        return Ok(());
    }
    unsafe {
        if SetCursorPos(x, y) == 0 {
            return Err("SetCursorPos failed".into());
        }
        mouse_event(MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0);
        mouse_event(MOUSEEVENTF_LEFTUP, 0, 0, 0, 0);
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn click_at(_x: i32, _y: i32, _execute: bool) -> Result<(), String> {
    Err("desktop click is only implemented on Windows".into())
}

#[derive(Debug, Clone)]
pub struct ScreenshotInfo {
    pub path: String,
    pub width: u32,
    pub height: u32,
}

#[cfg(windows)]
pub fn screenshot_window(title: &str, out: &std::path::Path) -> Result<ScreenshotInfo, String> {
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits,
        GetWindowDC, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS,
        HGDIOBJ, SRCCOPY,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, IsIconic, IsWindowVisible,
    };

    struct Search<'a> {
        needle: &'a str,
        found: Option<HWND>,
    }

    unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let search = &mut *(lparam as *mut Search<'_>);
        if search.found.is_some() {
            return 0;
        }
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return 1;
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return 1;
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if n <= 0 {
            return 1;
        }
        let text = String::from_utf16_lossy(&buf[..n as usize]);
        if text.to_lowercase().contains(search.needle) {
            search.found = Some(hwnd);
            return 0;
        }
        1
    }

    if title.trim().is_empty() {
        return Err("window title must not be empty".into());
    }
    let mut search = Search {
        needle: &title.to_lowercase(),
        found: None,
    };
    unsafe {
        EnumWindows(Some(callback), &mut search as *mut _ as LPARAM);
    }
    let hwnd = search
        .found
        .ok_or_else(|| format!("window not found: {title}"))?;

    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe {
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return Err("GetWindowRect failed".into());
        }
    }
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    if width <= 0 || height <= 0 {
        return Err(format!("invalid window size: {width}x{height}"));
    }

    let window_dc = unsafe { GetWindowDC(hwnd) };
    if window_dc.is_null() {
        return Err("GetWindowDC failed".into());
    }
    let mem_dc = unsafe { CreateCompatibleDC(window_dc) };
    if mem_dc.is_null() {
        unsafe { ReleaseDC(hwnd, window_dc) };
        return Err("CreateCompatibleDC failed".into());
    }
    let bitmap = unsafe { CreateCompatibleBitmap(window_dc, width, height) };
    if bitmap.is_null() {
        unsafe {
            DeleteDC(mem_dc);
            ReleaseDC(hwnd, window_dc);
        }
        return Err("CreateCompatibleBitmap failed".into());
    }
    let old: HGDIOBJ = unsafe { SelectObject(mem_dc, bitmap) };

    let copied = unsafe { BitBlt(mem_dc, 0, 0, width, height, window_dc, 0, 0, SRCCOPY) };
    if copied == 0 {
        unsafe {
            SelectObject(mem_dc, old);
            DeleteObject(bitmap);
            DeleteDC(mem_dc);
            ReleaseDC(hwnd, window_dc);
        }
        return Err("BitBlt failed".into());
    }

    let mut bmi: BITMAPINFO = unsafe { std::mem::zeroed() };
    bmi.bmiHeader = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: width,
        biHeight: -height,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: 0,
        biSizeImage: (width * height * 4) as u32,
        biXPelsPerMeter: 0,
        biYPelsPerMeter: 0,
        biClrUsed: 0,
        biClrImportant: 0,
    };
    let mut bgra = vec![0u8; (width * height * 4) as usize];
    let lines = unsafe {
        GetDIBits(
            mem_dc,
            bitmap,
            0,
            height as u32,
            bgra.as_mut_ptr() as *mut c_void,
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };
    unsafe {
        SelectObject(mem_dc, old);
        DeleteObject(bitmap);
        DeleteDC(mem_dc);
        ReleaseDC(hwnd, window_dc);
    }
    if lines == 0 {
        return Err("GetDIBits failed".into());
    }

    let mut rgba = vec![0u8; bgra.len()];
    for (i, px) in bgra.chunks_exact(4).enumerate() {
        rgba[i * 4] = px[2];
        rgba[i * 4 + 1] = px[1];
        rgba[i * 4 + 2] = px[0];
        rgba[i * 4 + 3] = 255;
    }
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create dir: {e}"))?;
        }
    }
    let file = std::fs::File::create(out).map_err(|e| format!("create png: {e}"))?;
    let writer = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("png header: {e}"))?;
    writer
        .write_image_data(&rgba)
        .map_err(|e| format!("png write: {e}"))?;

    Ok(ScreenshotInfo {
        path: out.to_string_lossy().replace('\\', "/"),
        width: width as u32,
        height: height as u32,
    })
}

#[cfg(not(windows))]
pub fn screenshot_window(_title: &str, _out: &std::path::Path) -> Result<ScreenshotInfo, String> {
    Err("desktop screenshot is only implemented on Windows".into())
}

#[cfg(windows)]
pub fn focus_window(title: &str) -> Result<(), String> {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowTextW, IsWindowVisible, SetForegroundWindow,
        ShowWindow, SW_RESTORE,
    };

    struct Search<'a> {
        needle: &'a str,
        found: Option<HWND>,
    }

    unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let search = &mut *(lparam as *mut Search<'_>);
        if search.found.is_some() {
            return 0;
        }
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return 1;
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if n <= 0 {
            return 1;
        }
        let text = String::from_utf16_lossy(&buf[..n as usize]);
        if text.to_lowercase().contains(search.needle) {
            search.found = Some(hwnd);
            return 0;
        }
        1
    }

    if title.trim().is_empty() {
        return Err("window title must not be empty".into());
    }
    let mut search = Search {
        needle: &title.to_lowercase(),
        found: None,
    };
    unsafe {
        EnumWindows(Some(callback), &mut search as *mut _ as LPARAM);
    }
    let hwnd = search
        .found
        .ok_or_else(|| format!("window not found: {title}"))?;
    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        if SetForegroundWindow(hwnd) == 0 {
            return Err("SetForegroundWindow rejected by Windows".into());
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn focus_window(_title: &str) -> Result<(), String> {
    Err("desktop focus is only implemented on Windows".into())
}

#[derive(Debug, Clone)]
pub struct UiaItem {
    pub name: String,
    pub classname: String,
    pub control_type: String,
    pub automation_id: String,
    pub enabled: bool,
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub depth: usize,
}

#[cfg(windows)]
pub fn uia_window(title: &str, limit: usize) -> Result<Vec<UiaItem>, String> {
    use uiautomation::UIAutomation;

    let automation = UIAutomation::new().map_err(|e| format!("UIAutomation::new: {e}"))?;
    let root = automation
        .get_root_element()
        .map_err(|e| format!("get_root_element: {e}"))?;
    let window = automation
        .create_matcher()
        .from(root)
        .timeout(5_000)
        .contains_name(title)
        .find_first()
        .map_err(|e| format!("window not found or UIA timeout: {e}"))?;
    let walker = automation
        .get_control_view_walker()
        .map_err(|e| format!("get_control_view_walker: {e}"))?;

    let mut out = Vec::new();
    let mut stack = vec![(window, 0usize)];
    while let Some((element, depth)) = stack.pop() {
        if out.len() >= limit {
            break;
        }
        if depth > 8 {
            continue;
        }
        let name = element.get_name().unwrap_or_default();
        let classname = element.get_classname().unwrap_or_default();
        let control_type = element
            .get_control_type()
            .map(|v| format!("{v:?}"))
            .unwrap_or_default();
        let automation_id = element.get_automation_id().unwrap_or_default();
        let enabled = element.is_enabled().unwrap_or(false);
        let rect = element.get_bounding_rectangle().ok();
        let (left, top, width, height) = match rect {
            Some(r) => (
                r.get_left(),
                r.get_top(),
                r.get_right() - r.get_left(),
                r.get_bottom() - r.get_top(),
            ),
            None => (0, 0, 0, 0),
        };
        if !name.is_empty() || !classname.is_empty() || !automation_id.is_empty() {
            out.push(UiaItem {
                name,
                classname,
                control_type,
                automation_id,
                enabled,
                left,
                top,
                width,
                height,
                depth,
            });
        }
        if let Ok(child) = walker.get_first_child(&element) {
            let mut children = Vec::new();
            let mut current = child;
            loop {
                children.push(current.clone());
                match walker.get_next_sibling(&current) {
                    Ok(next) => current = next,
                    Err(_) => break,
                }
            }
            for child in children.into_iter().rev() {
                stack.push((child, depth + 1));
            }
        }
    }
    Ok(out)
}

#[cfg(not(windows))]
pub fn uia_window(_title: &str, _limit: usize) -> Result<Vec<UiaItem>, String> {
    Err("desktop uia is only implemented on Windows".into())
}

#[cfg(windows)]
pub fn uia_click(title: &str, name: &str, execute: bool) -> Result<UiaItem, String> {
    use uiautomation::UIAutomation;

    let automation = UIAutomation::new().map_err(|e| format!("UIAutomation::new: {e}"))?;
    let root = automation
        .get_root_element()
        .map_err(|e| format!("get_root_element: {e}"))?;
    let window = automation
        .create_matcher()
        .from(root)
        .timeout(5_000)
        .contains_name(title)
        .find_first()
        .map_err(|e| format!("window not found or UIA timeout: {e}"))?;
    let element = automation
        .create_matcher()
        .from(window)
        .timeout(5_000)
        .contains_name(name)
        .find_first()
        .map_err(|e| format!("element not found: {e}"))?;
    let rect = element.get_bounding_rectangle().ok();
    let (left, top, width, height) = match rect {
        Some(r) => (
            r.get_left(),
            r.get_top(),
            r.get_right() - r.get_left(),
            r.get_bottom() - r.get_top(),
        ),
        None => (0, 0, 0, 0),
    };
    let item = UiaItem {
        name: element.get_name().unwrap_or_default(),
        classname: element.get_classname().unwrap_or_default(),
        control_type: element
            .get_control_type()
            .map(|v| format!("{v:?}"))
            .unwrap_or_default(),
        automation_id: element.get_automation_id().unwrap_or_default(),
        enabled: element.is_enabled().unwrap_or(false),
        left,
        top,
        width,
        height,
        depth: 0,
    };
    if execute {
        element.click().map_err(|e| format!("UIA click: {e}"))?;
    }
    Ok(item)
}

#[cfg(not(windows))]
pub fn uia_click(_title: &str, _name: &str, _execute: bool) -> Result<UiaItem, String> {
    Err("desktop uia-click is only implemented on Windows".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limit_is_bounded() {
        // On non-Windows this returns empty; on Windows just ensure no panic.
        let _ = list_windows(5);
        let _ = list_windows(0);
    }

    #[test]
    fn dry_run_click_does_not_execute() {
        assert!(click_at(0, 0, false).is_ok());
    }
}
