// FIXED VERSION OF xcap/src/windows/capture.rs (Updated for newer Windows crate)
// Copy this content to replace your xcap/src/windows/capture.rs file

use std::ffi::c_void;
use std::mem;

use image::{ImageBuffer, Rgba, RgbaImage};
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{HWND, LPARAM, POINT, RECT},
        Graphics::Gdi::{
            BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
            GetDIBits, GetObjectW, SelectObject, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
            DIB_RGB_COLORS, HDC, HGDIOBJ, SRCCOPY, HBITMAP,
        },
        System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
        UI::WindowsAndMessaging::{
            EnumWindows, GetAncestor, GetCursorInfo, GetCursorPos, GetWindowLongW, GetWindowRect,
            GetWindowTextW, IsWindow, IsWindowVisible, CURSORINFO, GA_ROOT, GWL_EXSTYLE,
            GWL_STYLE, WS_DISABLED, WS_EX_TOOLWINDOW, WS_VISIBLE, CURSORINFO_FLAGS,
            HCURSOR,
        },
    },
};

use crate::{error::XCapResult, platform::utils::string_from_wide_ptr};

pub fn capture_window(hwnd: HWND, crop_area: Option<RECT>) -> XCapResult<RgbaImage> {
    unsafe {
        let hdc_screen = windows::Win32::Graphics::Gdi::GetDC(None);
        let hdc_window = windows::Win32::Graphics::Gdi::GetDC(Some(hwnd));
        let hdc_mem = CreateCompatibleDC(Some(hdc_window));

        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect)?;

        let (width, height) = if let Some(crop_area) = crop_area {
            (
                crop_area.right - crop_area.left,
                crop_area.bottom - crop_area.top,
            )
        } else {
            (rect.right - rect.left, rect.bottom - rect.top)
        };

        let hbm_window = CreateCompatibleBitmap(hdc_window, width, height);
        let hbm_old = SelectObject(hdc_mem, hbm_window);

        if let Some(crop_area) = crop_area {
            BitBlt(
                hdc_mem,
                0,
                0,
                width,
                height,
                Some(hdc_window),
                crop_area.left,
                crop_area.top,
                SRCCOPY,
            ).ok()?;
        } else {
            BitBlt(hdc_mem, 0, 0, width, height, Some(hdc_window), 0, 0, SRCCOPY).ok()?;
        }

        let mut bitmap = BITMAP::default();
        GetObjectW(hbm_window, mem::size_of::<BITMAP>() as i32, Some(&mut bitmap as *mut _ as *mut c_void));

        let mut bitmap_info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: bitmap.bmWidth,
                biHeight: -bitmap.bmHeight,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [windows::Win32::Graphics::Gdi::RGBQUAD::default(); 1],
        };

        let buffer_size = (width * height * 4) as usize;
        let mut buffer: Vec<u8> = vec![0; buffer_size];

        GetDIBits(
            hdc_window,
            hbm_window,
            0,
            height as u32,
            Some(buffer.as_mut_ptr() as *mut c_void),
            &mut bitmap_info,
            DIB_RGB_COLORS,
        );

        SelectObject(hdc_mem, hbm_old);
        DeleteObject(hbm_window).ok();
        DeleteDC(hdc_mem).ok();
        windows::Win32::Graphics::Gdi::ReleaseDC(Some(hwnd), hdc_window);
        windows::Win32::Graphics::Gdi::ReleaseDC(None, hdc_screen);

        let mut rgba_buffer = Vec::with_capacity(buffer_size);
        for chunk in buffer.chunks_exact(4) {
            rgba_buffer.push(chunk[2]); // R
            rgba_buffer.push(chunk[1]); // G  
            rgba_buffer.push(chunk[0]); // B
            rgba_buffer.push(chunk[3]); // A
        }

        Ok(ImageBuffer::from_raw(width as u32, height as u32, rgba_buffer).unwrap())
    }
}

pub fn capture_monitor(x: i32, y: i32, width: i32, height: i32) -> XCapResult<RgbaImage> {
    unsafe {
        let hdc_screen = windows::Win32::Graphics::Gdi::GetDC(None);
        let hdc_mem = CreateCompatibleDC(Some(hdc_screen));
        let hbm_screen = CreateCompatibleBitmap(hdc_screen, width, height);
        let hbm_old = SelectObject(hdc_mem, hbm_screen);

        BitBlt(hdc_mem, 0, 0, width, height, Some(hdc_screen), x, y, SRCCOPY).ok()?;

        let mut bitmap = BITMAP::default();
        GetObjectW(hbm_screen, mem::size_of::<BITMAP>() as i32, Some(&mut bitmap as *mut _ as *mut c_void));

        let mut bitmap_info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: bitmap.bmWidth,
                biHeight: -bitmap.bmHeight,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [windows::Win32::Graphics::Gdi::RGBQUAD::default(); 1],
        };

        let buffer_size = (width * height * 4) as usize;
        let mut buffer: Vec<u8> = vec![0; buffer_size];

        GetDIBits(
            hdc_screen,
            hbm_screen,
            0,
            height as u32,
            Some(buffer.as_mut_ptr() as *mut c_void),
            &mut bitmap_info,
            DIB_RGB_COLORS,
        );

        SelectObject(hdc_mem, hbm_old);
        DeleteObject(hbm_screen).ok();
        DeleteDC(hdc_mem).ok();
        windows::Win32::Graphics::Gdi::ReleaseDC(None, hdc_screen);

        let mut rgba_buffer = Vec::with_capacity(buffer_size);
        for chunk in buffer.chunks_exact(4) {
            rgba_buffer.push(chunk[2]); // R
            rgba_buffer.push(chunk[1]); // G
            rgba_buffer.push(chunk[0]); // B
            rgba_buffer.push(chunk[3]); // A
        }

        Ok(ImageBuffer::from_raw(width as u32, height as u32, rgba_buffer).unwrap())
    }
}

// ===== CURSOR CAPTURE FUNCTIONS (SINGLE DEFINITION) =====

pub fn capture_monitor_with_cursor(x: i32, y: i32, width: i32, height: i32) -> XCapResult<RgbaImage> {
    // First capture the monitor normally
    let mut image = capture_monitor(x, y, width, height)?;
    
    // Get cursor information and position
    let cursor_info = get_cursor_info()?;
    let cursor_pos = get_cursor_position()?;
    
    // Check if cursor is visible and within monitor bounds
    if cursor_info.flags.0 != 0 {
        let cursor_x = cursor_pos.x - x;
        let cursor_y = cursor_pos.y - y;
        
        if cursor_x >= 0 && cursor_x < width && cursor_y >= 0 && cursor_y < height {
            draw_cursor_on_image(&mut image, cursor_x, cursor_y)?;
        }
    }
    
    Ok(image)
}

fn get_cursor_info() -> XCapResult<CursorInfoData> {
    unsafe {
        let mut cursor_info = CURSORINFO {
            cbSize: mem::size_of::<CURSORINFO>() as u32,
            flags: CURSORINFO_FLAGS(0),
            hCursor: HCURSOR(std::ptr::null_mut()),
            ptScreenPos: POINT { x: 0, y: 0 },
        };
        
        if GetCursorInfo(&mut cursor_info).is_ok() {
            Ok(CursorInfoData {
                flags: cursor_info.flags,
                pos: cursor_info.ptScreenPos,
            })
        } else {
            Err(crate::XCapError::new("Failed to get cursor info"))
        }
    }
}

pub fn get_cursor_position() -> XCapResult<POINT> {
    unsafe {
        let mut point = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut point).is_ok() {
            Ok(point)
        } else {
            Err(crate::XCapError::new("Failed to get cursor position"))
        }
    }
}

pub fn is_cursor_on_monitor(monitor_x: i32, monitor_y: i32, monitor_width: u32, monitor_height: u32) -> XCapResult<bool> {
    let cursor_pos = get_cursor_position()?;
    let in_bounds = cursor_pos.x >= monitor_x 
        && cursor_pos.x < monitor_x + monitor_width as i32
        && cursor_pos.y >= monitor_y 
        && cursor_pos.y < monitor_y + monitor_height as i32;
    Ok(in_bounds)
}

fn draw_cursor_on_image(image: &mut RgbaImage, x: i32, y: i32) -> XCapResult<()> {
    // Draw a simple red square cursor (5x5 pixels)
    let cursor_size = 5;
    let red_pixel = Rgba([255, 0, 0, 255]); // Red RGBA
    
    let start_x = (x - cursor_size / 2).max(0) as u32;
    let start_y = (y - cursor_size / 2).max(0) as u32;
    let end_x = (x + cursor_size / 2).min(image.width() as i32) as u32;
    let end_y = (y + cursor_size / 2).min(image.height() as i32) as u32;
    
    for px in start_x..end_x {
        for py in start_y..end_y {
            if px < image.width() && py < image.height() {
                image.put_pixel(px, py, red_pixel);
            }
        }
    }
    
    Ok(())
}

struct CursorInfoData {
    flags: CURSORINFO_FLAGS,
    pos: POINT,
}

// ===== END CURSOR FUNCTIONS =====

#[derive(Clone)]
pub struct ImplWindow {
    pub hwnd: HWND,
    pub title: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub is_minimized: bool,
}

impl ImplWindow {
    pub fn capture(&self, scale_factor: f32) -> XCapResult<RgbaImage> {
        capture_window(self.hwnd, None)
    }

    pub fn all() -> XCapResult<Vec<ImplWindow>> {
        let mut windows = Vec::new();

        unsafe {
            EnumWindows(
                Some(enum_windows_proc),
                LPARAM(&mut windows as *mut Vec<ImplWindow> as isize),
            )?;
        }

        Ok(windows)
    }
}

unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> windows::Win32::Foundation::BOOL {
    let windows = &mut *(lparam.0 as *mut Vec<ImplWindow>);

    if !IsWindow(Some(hwnd)).as_bool() || !IsWindowVisible(hwnd).as_bool() {
        return windows::Win32::Foundation::BOOL(1);
    }

    let style = GetWindowLongW(hwnd, GWL_STYLE);
    if style & WS_DISABLED.0 as i32 != 0 {
        return windows::Win32::Foundation::BOOL(1);
    }

    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
    if ex_style & WS_EX_TOOLWINDOW.0 as i32 != 0 {
        return windows::Win32::Foundation::BOOL(1);
    }

    if GetAncestor(hwnd, GA_ROOT) != hwnd {
        return windows::Win32::Foundation::BOOL(1);
    }

    let mut rect = RECT::default();
    if GetWindowRect(hwnd, &mut rect).is_err() {
        return windows::Win32::Foundation::BOOL(1);
    }

    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;

    if width <= 0 || height <= 0 {
        return windows::Win32::Foundation::BOOL(1);
    }

    let mut window_text: [u16; 512] = [0; 512];
    let len = GetWindowTextW(hwnd, &mut window_text);
    let title = string_from_wide_ptr(window_text.as_ptr(), len as usize);

    let window = ImplWindow {
        hwnd,
        title,
        x: rect.left,
        y: rect.top,
        width: width as u32,
        height: height as u32,
        is_minimized: false,
    };

    windows.push(window);

    windows::Win32::Foundation::BOOL(1)
}