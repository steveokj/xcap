// FIXED VERSION OF xcap/src/windows/capture.rs (Updated for newer Windows crate)
// Copy this content to replace your xcap/src/windows/capture.rs file

use std::ffi::c_void;
use std::mem;

use image::{ImageBuffer, Rgba, RgbaImage};
use windows::{
    Win32::{
        Foundation::{HWND, POINT, RECT},
        Graphics::Gdi::{
            BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
            GetDIBits, GetObjectW, SelectObject, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
            DIB_RGB_COLORS, SRCCOPY,
        },
        UI::WindowsAndMessaging::{
            GetCursorInfo, GetCursorPos, GetIconInfo, DrawIconEx, CURSORINFO, CURSORINFO_FLAGS,
            HCURSOR, HICON, ICONINFO, DI_NORMAL,
        },
    },
};

use crate::{error::XCapResult, XCapError};

/// Capture a window with optional crop area
pub fn capture_window(hwnd: HWND, crop_area: Option<RECT>) -> XCapResult<RgbaImage> {
    unsafe {
        let hdc_screen = windows::Win32::Graphics::Gdi::GetDC(None);
        let hdc_window = windows::Win32::Graphics::Gdi::GetDC(Some(hwnd));
        let hdc_mem = CreateCompatibleDC(Some(hdc_window));

        let mut rect = RECT::default();
        windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut rect)?;

        let (width, height) = if let Some(crop_area) = crop_area {
            (
                crop_area.right - crop_area.left,
                crop_area.bottom - crop_area.top,
            )
        } else {
            (rect.right - rect.left, rect.bottom - rect.top)
        };

        let hbm_window = CreateCompatibleBitmap(hdc_window, width, height);
        let hbm_old = SelectObject(hdc_mem, hbm_window.into());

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
            ).ok().ok_or_else(|| XCapError::new("BitBlt failed"))?;
        } else {
            BitBlt(hdc_mem, 0, 0, width, height, Some(hdc_window), 0, 0, SRCCOPY)
                .ok().ok_or_else(|| XCapError::new("BitBlt failed"))?;
        }

        let mut bitmap = BITMAP::default();
        GetObjectW(hbm_window.into(), mem::size_of::<BITMAP>() as i32, Some(&mut bitmap as *mut _ as *mut c_void));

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
        let _ = DeleteObject(hbm_window.into()).ok();
        let _ = DeleteDC(hdc_mem).ok();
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

/// Capture a monitor region
pub fn capture_monitor(x: i32, y: i32, width: i32, height: i32) -> XCapResult<RgbaImage> {
    unsafe {
        let hdc_screen = windows::Win32::Graphics::Gdi::GetDC(None);
        let hdc_mem = CreateCompatibleDC(Some(hdc_screen));
        let hbm_screen = CreateCompatibleBitmap(hdc_screen, width, height);
        let hbm_old = SelectObject(hdc_mem, hbm_screen.into());

        BitBlt(hdc_mem, 0, 0, width, height, Some(hdc_screen), x, y, SRCCOPY)
            .ok().ok_or_else(|| XCapError::new("BitBlt failed"))?;

        let mut bitmap = BITMAP::default();
        GetObjectW(hbm_screen.into(), mem::size_of::<BITMAP>() as i32, Some(&mut bitmap as *mut _ as *mut c_void));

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
        let _ = DeleteObject(hbm_screen.into()).ok();
        let _ = DeleteDC(hdc_mem).ok();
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

// ===== CURSOR CAPTURE FUNCTIONS =====

/// Capture monitor with real cursor overlay using DrawIconEx
pub fn capture_monitor_with_cursor(x: i32, y: i32, width: i32, height: i32) -> XCapResult<RgbaImage> {
    unsafe {
        // Prepare DCs and bitmap like in capture_monitor
        let hdc_screen = windows::Win32::Graphics::Gdi::GetDC(None);
        let hdc_mem = CreateCompatibleDC(Some(hdc_screen));
        let hbm_screen = CreateCompatibleBitmap(hdc_screen, width, height);
        let hbm_old = SelectObject(hdc_mem, hbm_screen.into());

        // Copy screen region to memory DC
        BitBlt(hdc_mem, 0, 0, width, height, Some(hdc_screen), x, y, SRCCOPY)
            .ok().ok_or_else(|| XCapError::new("BitBlt failed"))?;

        // Get cursor info and draw it if visible and within bounds
        let mut cursor_info = CURSORINFO {
            cbSize: mem::size_of::<CURSORINFO>() as u32,
            flags: CURSORINFO_FLAGS(0),
            hCursor: HCURSOR(std::ptr::null_mut()),
            ptScreenPos: POINT { x: 0, y: 0 },
        };

        if GetCursorInfo(&mut cursor_info).is_ok() && cursor_info.flags.0 != 0 {
            let cursor_x = cursor_info.ptScreenPos.x - x;
            let cursor_y = cursor_info.ptScreenPos.y - y;

            if cursor_x >= 0 && cursor_x < width && cursor_y >= 0 && cursor_y < height {
                // Get hotspot so the icon is positioned correctly
                let mut icon_info = ICONINFO::default();
                if GetIconInfo(HICON(cursor_info.hCursor.0), &mut icon_info).as_bool() {
                    let draw_x = cursor_x - icon_info.xHotspot as i32;
                    let draw_y = cursor_y - icon_info.yHotspot as i32;

                    // Draw the cursor icon onto the memory DC
                    let _ = DrawIconEx(
                        hdc_mem,
                        draw_x,
                        draw_y,
                        HICON(cursor_info.hCursor.0),
                        0,
                        0,
                        0,
                        None,
                        DI_NORMAL,
                    );

                    // Clean up icon bitmaps
                    let _ = DeleteObject(icon_info.hbmMask.into()).ok();
                    let _ = DeleteObject(icon_info.hbmColor.into()).ok();
                }
            }
        }

        // Read pixels to buffer
        let mut bitmap = BITMAP::default();
        GetObjectW(hbm_screen.into(), mem::size_of::<BITMAP>() as i32, Some(&mut bitmap as *mut _ as *mut c_void));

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
        let _ = DeleteObject(hbm_screen.into()).ok();
        let _ = DeleteDC(hdc_mem).ok();
        windows::Win32::Graphics::Gdi::ReleaseDC(None, hdc_screen);

        // Convert BGRA -> RGBA
        let mut rgba_buffer = Vec::with_capacity(buffer_size);
        for chunk in buffer.chunks_exact(4) {
            rgba_buffer.push(chunk[2]);
            rgba_buffer.push(chunk[1]);
            rgba_buffer.push(chunk[0]);
            rgba_buffer.push(chunk[3]);
        }

        Ok(ImageBuffer::from_raw(width as u32, height as u32, rgba_buffer).unwrap())
    }
}

/// Get current cursor position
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

/// Check if cursor is within monitor bounds
pub fn is_cursor_on_monitor(monitor_x: i32, monitor_y: i32, monitor_width: u32, monitor_height: u32) -> XCapResult<bool> {
    let cursor_pos = get_cursor_position()?;
    let in_bounds = cursor_pos.x >= monitor_x 
        && cursor_pos.x < monitor_x + monitor_width as i32
        && cursor_pos.y >= monitor_y 
        && cursor_pos.y < monitor_y + monitor_height as i32;
    Ok(in_bounds)
}