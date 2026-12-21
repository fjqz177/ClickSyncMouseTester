//! Window placement against the monitor work area, in logical pixels.
//!
//! The window must never exceed the work area: on small or scaled displays a
//! fixed design size otherwise hides the caption and the bottom actions.
use gpui::{App, Bounds, Pixels, Size, Window, point, px, size};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
    MonitorFromPoint, MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::{
    GetDpiForMonitor, GetDpiForSystem, GetDpiForWindow, MDT_EFFECTIVE_DPI,
};
use windows::Win32::UI::WindowsAndMessaging::USER_DEFAULT_SCREEN_DPI;

pub(super) const DEFAULT_WIDTH: u32 = 1300;
pub(super) const DEFAULT_HEIGHT: u32 = 800;
pub(super) const MIN_WIDTH: u32 = 960;
pub(super) const MIN_HEIGHT: u32 = 600;
/// Conservative allowance for the non-client frame and rounding.
const FRAME_ALLOWANCE: f32 = 2.0;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct WindowPlan {
    pub bounds: Bounds<Pixels>,
    pub min_size: Size<Pixels>,
}

/// Fit a design size into a work area and keep the window minimally resizable
/// without ever forcing it outside that work area.
pub(super) fn fit(work: Bounds<Pixels>, design: Size<Pixels>, min: Size<Pixels>) -> WindowPlan {
    let usable = size(
        (f32::from(work.size.width) - FRAME_ALLOWANCE).max(1.0),
        (f32::from(work.size.height) - FRAME_ALLOWANCE).max(1.0),
    );
    let width = f32::from(design.width).min(usable.width);
    let height = f32::from(design.height).min(usable.height);
    let min_width = f32::from(min.width).min(usable.width);
    let min_height = f32::from(min.height).min(usable.height);
    WindowPlan {
        bounds: Bounds {
            origin: point(
                px((f32::from(work.origin.x) + (f32::from(work.size.width) - width) / 2.0).floor()),
                px(
                    (f32::from(work.origin.y) + (f32::from(work.size.height) - height) / 2.0)
                        .floor(),
                ),
            ),
            size: size(px(width.floor()), px(height.floor())),
        },
        min_size: size(px(min_width.floor()), px(min_height.floor())),
    }
}

pub(super) fn startup_plan(cx: &App) -> WindowPlan {
    match primary_work_area().or_else(|| fallback_work_area(cx)) {
        Some(work) => fit(work, design(), design_min()),
        None => legacy_plan(cx),
    }
}

/// A plan for a probe window: centered at the design size, but free enough to
/// resize below the production minimum.
#[cfg(feature = "ui-restoration-probe")]
pub(super) fn probe_plan(cx: &App) -> WindowPlan {
    centered_plan(cx, DEFAULT_WIDTH, DEFAULT_HEIGHT, probe_min())
}

#[cfg(feature = "ui-restoration-probe")]
pub(super) fn centered_plan(
    cx: &App,
    width: u32,
    height: u32,
    min_size: Size<Pixels>,
) -> WindowPlan {
    WindowPlan {
        bounds: Bounds::centered(None, size(px(width as f32), px(height as f32)), cx),
        min_size,
    }
}

#[cfg(feature = "ui-restoration-probe")]
pub(super) fn probe_min() -> Size<Pixels> {
    size(px(320.0), px(240.0))
}

/// Plan for a secondary window that must respect the display it opens on.
pub(super) fn plan_for_window(window: &Window) -> WindowPlan {
    match window_work_area(window) {
        Some(work) => fit(work, design(), design_min()),
        None => WindowPlan {
            bounds: window.bounds(),
            min_size: design_min(),
        },
    }
}

pub(super) fn design() -> Size<Pixels> {
    size(px(DEFAULT_WIDTH as f32), px(DEFAULT_HEIGHT as f32))
}

pub(super) fn design_min() -> Size<Pixels> {
    size(px(MIN_WIDTH as f32), px(MIN_HEIGHT as f32))
}

fn legacy_plan(cx: &App) -> WindowPlan {
    // Last resort keeps the historical centered design size. It may overflow a
    // tiny display, but the app still starts and the OS lets the user move it.
    WindowPlan {
        bounds: Bounds::centered(None, design(), cx),
        min_size: design_min(),
    }
}

fn primary_work_area() -> Option<Bounds<Pixels>> {
    let monitor = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    work_area_for(monitor, None)
}

fn window_work_area(window: &Window) -> Option<Bounds<Pixels>> {
    let hwnd = super::shell::hwnd(window);
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    work_area_for(monitor, Some(hwnd))
}

fn work_area_for(monitor: HMONITOR, hwnd: Option<HWND>) -> Option<Bounds<Pixels>> {
    if monitor.is_invalid() {
        return None;
    }
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        return None;
    }
    let dpi = monitor_dpi(monitor, hwnd)?;
    Some(logical_work_area(info.rcWork, dpi))
}

fn monitor_dpi(monitor: HMONITOR, hwnd: Option<HWND>) -> Option<u32> {
    let (mut x, mut y) = (0u32, 0u32);
    if unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) }.is_ok() && x != 0 {
        return Some(x);
    }
    if let Some(hwnd) = hwnd {
        let dpi = unsafe { GetDpiForWindow(hwnd) };
        if dpi != 0 {
            return Some(dpi);
        }
    }
    let dpi = unsafe { GetDpiForSystem() };
    (dpi != 0).then_some(dpi)
}

/// Convert a physical work-area rectangle to logical pixels. Kept pure so the
/// rounding rules are testable without a display.
fn logical_work_area(rc: RECT, dpi: u32) -> Bounds<Pixels> {
    let scale = dpi as f32 / USER_DEFAULT_SCREEN_DPI as f32;
    Bounds {
        origin: point(px(rc.left as f32 / scale), px(rc.top as f32 / scale)),
        size: size(
            px((rc.right - rc.left) as f32 / scale),
            px((rc.bottom - rc.top) as f32 / scale),
        ),
    }
}

fn fallback_work_area(cx: &App) -> Option<Bounds<Pixels>> {
    let display = cx.primary_display()?;
    let bounds = display.bounds();
    // 56 is deliberately larger than the common 48 px taskbar; this path only
    // runs when the Win32 work area is unavailable.
    Some(Bounds {
        origin: bounds.origin,
        size: size(
            px((f32::from(bounds.size.width) - 56.0).max(320.0)),
            px((f32::from(bounds.size.height) - 56.0).max(240.0)),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work(width: f32, height: f32) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(0.0), px(0.0)),
            size: size(px(width), px(height)),
        }
    }

    fn size_of(size: Size<Pixels>) -> (f32, f32) {
        (f32::from(size.width), f32::from(size.height))
    }

    fn bounds_size(bounds: Bounds<Pixels>) -> (f32, f32) {
        size_of(bounds.size)
    }

    fn close(actual: f32, expected: f32) -> bool {
        (actual - expected).abs() < 0.001
    }

    #[test]
    fn fit_keeps_the_design_size_on_large_work_areas() {
        let plan = fit(work(1920.0, 1032.0), design(), design_min());
        assert_eq!(bounds_size(plan.bounds), (1300.0, 800.0));
        assert_eq!(size_of(plan.min_size), (960.0, 600.0));
    }

    #[test]
    fn fit_shrinks_to_the_work_area_and_centers() {
        let plan = fit(work(1280.0, 672.0), design(), design_min());
        assert_eq!(bounds_size(plan.bounds), (1278.0, 670.0));
        assert_eq!(size_of(plan.min_size), (960.0, 600.0));
        assert_eq!(
            (
                f32::from(plan.bounds.origin.x),
                f32::from(plan.bounds.origin.y)
            ),
            (1.0, 1.0)
        );
    }

    #[test]
    fn fit_clamps_the_minimum_to_the_work_area() {
        let plan = fit(work(1092.0, 566.0), design(), design_min());
        assert_eq!(bounds_size(plan.bounds), (1090.0, 564.0));
        assert_eq!(size_of(plan.min_size), (960.0, 564.0));
    }

    #[test]
    fn fit_handles_work_areas_below_the_design_minimum() {
        let plan = fit(work(900.0, 500.0), design(), design_min());
        assert_eq!(bounds_size(plan.bounds), (898.0, 498.0));
        assert_eq!(size_of(plan.min_size), (898.0, 498.0));
        assert_eq!(bounds_size(plan.bounds), size_of(plan.min_size));
    }

    #[test]
    fn fit_covers_1366_and_5k_work_areas() {
        let plan = fit(work(1366.0, 720.0), design(), design_min());
        assert_eq!(bounds_size(plan.bounds), (1300.0, 718.0));
        let plan = fit(work(2560.0, 1392.0), design(), design_min());
        assert_eq!(bounds_size(plan.bounds), (1300.0, 800.0));
    }

    #[test]
    fn fit_centers_inside_a_shifted_work_area() {
        let shifted = Bounds {
            origin: point(px(100.0), px(50.0)),
            size: size(px(1920.0), px(1032.0)),
        };
        let plan = fit(shifted, design(), design_min());
        assert_eq!(
            (
                f32::from(plan.bounds.origin.x),
                f32::from(plan.bounds.origin.y)
            ),
            (410.0, 166.0)
        );
    }

    #[test]
    fn min_size_never_exceeds_the_fitted_size() {
        for (width, height) in [
            (1920.0, 1032.0),
            (1366.0, 720.0),
            (1280.0, 672.0),
            (1092.0, 566.0),
            (900.0, 500.0),
            (320.0, 240.0),
        ] {
            let plan = fit(work(width, height), design(), design_min());
            let (window_width, window_height) = bounds_size(plan.bounds);
            let (min_width, min_height) = size_of(plan.min_size);
            assert!(min_width <= window_width);
            assert!(min_height <= window_height);
            assert!(window_width <= width);
            assert!(window_height <= height);
        }
    }

    #[test]
    fn physical_work_area_converts_with_the_monitor_dpi() {
        let rc = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        assert_eq!(bounds_size(logical_work_area(rc, 96)), (1920.0, 1040.0));
        assert_eq!(bounds_size(logical_work_area(rc, 120)), (1536.0, 832.0));
        let (width, height) = bounds_size(logical_work_area(rc, 144));
        assert!(close(width, 1280.0) && close(height, 693.3333));
        let (width, height) = bounds_size(logical_work_area(rc, 168));
        assert!(close(width, 1_097.143) && close(height, 594.2857));
        assert_eq!(bounds_size(logical_work_area(rc, 192)), (960.0, 520.0));
        let (width, height) = bounds_size(logical_work_area(rc, 240));
        assert!(close(width, 768.0) && close(height, 416.0));
        let (width, height) = bounds_size(logical_work_area(rc, 288));
        assert!(close(width, 640.0) && close(height, 346.6667));
    }

    #[test]
    fn physical_origin_converts_with_the_monitor_dpi() {
        let rc = RECT {
            left: -1920,
            top: 240,
            right: 0,
            bottom: 1320,
        };
        let area = logical_work_area(rc, 192);
        assert_eq!(
            (f32::from(area.origin.x), f32::from(area.origin.y)),
            (-960.0, 120.0)
        );
        assert_eq!(bounds_size(area), (960.0, 540.0));
    }
}
