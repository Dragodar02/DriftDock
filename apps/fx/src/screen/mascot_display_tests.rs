use super::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::{
    BitBlt, CAPTUREBLT, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetPixel, ReleaseDC, SRCCOPY, SelectObject,
};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};

#[test]
fn logical_quads_use_the_local_display_origin_and_scale() {
    for (x, y) in [(0, 0), (2560, 551), (-1920, -180)] {
        for dpi in [96, 120, 144] {
            let bounds = RECT { left: x, top: y, right: x + 1920, bottom: y + 1080 };
            let rect = RECT { bottom: bounds.bottom - 47, ..bounds };
            let monitor = Monitor { name: String::new(), rect, bounds, dpi, refresh: 60 };
            assert_eq!(monitor.is_primary(), (x, y) == (0, 0));
            let quad = RECT { left: x, top: y, right: x + dpi as i32, bottom: y + dpi as i32 };
            assert_eq!(dip_rect(&monitor, &quad), [0.0, 0.0, 96.0, 96.0]);
            let (w, h) = dip_size(&monitor);
            let local = dip_rect(&monitor, &rect);
            for (size, edge) in [(w, local[2]), (h, local[3])] {
                assert!((0.0..1.0).contains(&(size as f32 - edge)));
            }
        }
    }
}

// Sample only the blue channel of the test strip's centre row. No desktop images are retained.
fn blue_row(rect: RECT) -> Result<Vec<u8>> {
    let width = rect.right - rect.left;
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, width, 1);
        let old = SelectObject(dc, bitmap.into());
        let y = (rect.top + rect.bottom) / 2;
        let result = BitBlt(dc, 0, 0, width, 1, Some(screen), rect.left, y, SRCCOPY | CAPTUREBLT)
            .map(|_| (0..width).map(|x| (GetPixel(dc, x, 0).0 >> 16) as u8).collect());
        SelectObject(dc, old);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        result
    }
}

#[test]
#[ignore = "briefly displays a click-through D3D11 test strip on each monitor of an unlocked Windows desktop"]
fn live_mascot_composition() -> Result<()> {
    // Rust runs each test on its own thread. Only this test thread needs physical coordinates.
    unsafe {
        let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let gpu = Gpu::new()?;
    let displays = monitors(false, &HashSet::new());
    assert!(!displays.is_empty());
    println!("adapter: {}", gpu.adapter);
    for mut monitor in displays {
        let (x, y) = (monitor.rect.left + 60, monitor.rect.top + 80);
        println!("display {:?}, actual DPI {}", monitor.bounds, monitor.dpi);
        for side in [96, 120, 144] {
            // Exercise the real swap chain transform without changing Windows settings.
            monitor.dpi = side;
            monitor.rect = RECT { left: x, top: y, right: x + 2 * side as i32, bottom: y + side as i32 };
            let (_overlay, surface) = Screen::overlay(&gpu, &monitor, dip_size(&monitor), true, None)?;
            surface.draw_mascot_probe(&gpu)?;
            unsafe { DwmFlush()? };
            let row = blue_row(monitor.rect)?;
            let side = side as usize;
            let (halo, ball) = row.split_at(side);
            let diameter = ball.iter().filter(|&&b| b > 110).count();
            let soft = ball[..side / 2].iter().filter(|&&b| (20..200).contains(&b)).count();
            let edges = [halo[0], halo[side - 1], ball[0], ball[side - 1]];
            println!("{side}px quads, edges {edges:?}, centers {:?}, ball {diameter}px, soft edge {soft}px", [halo[side / 2], ball[side / 2]]);
            assert!(edges.iter().all(|&b| b <= 2));
            assert!(halo[side / 2] > 8 && ball[side / 2] > 190);
            assert!((side * 62 / 96..=side * 72 / 96).contains(&diameter));
            assert!((1..=4).contains(&soft));
        }
    }
    Ok(())
}
