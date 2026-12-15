// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use nekodrop_win_shell::chrome::{self, PixelRect};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::time::Duration;

pub fn target(width: f32, height: f32, main: bool) -> (PixelRect, f32, u32) {
    let pt = chrome::cursor_position();
    let area = chrome::dock_area_at(pt);
    let scale = chrome::dpi_scale_at(pt, Default::default()) as f32;
    let (screen, work) = chrome::monitor_rects_at(pt);
    let edge = chrome::taskbar_edge(screen, work);
    (layout(area, scale, edge, width, height, main), scale, edge)
}

fn layout(
    area: PixelRect,
    scale: f32,
    edge: u32,
    width: f32,
    height: f32,
    main: bool,
) -> PixelRect {
    let gap = if main {
        (12. * scale).round() as i32
    } else {
        0
    };
    let w = ((width * scale).round() as i32).min((area.width() - gap * 2).max(1));
    let h = ((height * scale).round() as i32).min((area.height() - gap * 2).max(1));
    let left = if !main {
        area.left + (area.width() - w) / 2
    } else if edge == 0 {
        area.left + gap
    } else {
        area.right - gap - w
    };
    let top = if !main {
        area.top + (area.height() - h) / 2
    } else if edge == 1 {
        area.top + gap
    } else {
        area.bottom - gap - h
    };
    PixelRect {
        left,
        top,
        right: left + w,
        bottom: top + h,
    }
}
pub fn handle(win: &Window) -> isize {
    if let Ok(h) = HasWindowHandle::window_handle(win) {
        if let RawWindowHandle::Win32(h) = h.as_raw() {
            return h.hwnd.get();
        }
    }
    0
}
pub fn place(win: &Window, rect: PixelRect) {
    if let Ok(handle) = HasWindowHandle::window_handle(win) {
        if let RawWindowHandle::Win32(h) = handle.as_raw() {
            chrome::place_client_window(h.hwnd.get(), rect);
        }
    }
}

// GPUI 0.2.2 consults the previous mouse-move position during WM_NCHITTEST.
// Resolve the *current* screen point instead, including the first touch/press.
#[cfg(windows)]
pub fn install_caption(win: &Window, main: bool, settings: bool) {
    type Proc = unsafe extern "system" fn(isize, u32, usize, isize, usize, usize) -> isize;
    #[link(name = "comctl32")]
    unsafe extern "system" {
        fn SetWindowSubclass(hwnd: isize, callback: Proc, id: usize, data: usize) -> i32;
        fn DefSubclassProc(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetDpiForWindow(hwnd: isize) -> u32;
    }
    unsafe extern "system" fn caption(
        hwnd: isize,
        msg: u32,
        wp: usize,
        lp: isize,
        _: usize,
        kind: usize,
    ) -> isize {
        if msg == 0x84 {
            if let Some(rect) = chrome::client_rect(hwnd) {
                let scale = unsafe { GetDpiForWindow(hwnd) }.max(96) as f32 / 96.;
                let x = (lp as i16 as i32 - rect.left) as f32 / scale;
                let y = ((lp >> 16) as i16 as i32 - rect.top) as f32 / scale;
                let width = rect.width() as f32 / scale;
                if x >= 0. && x < width && (0.0..40.).contains(&y) {
                    let mac = kind != 0 && skin::mac();
                    let drag = if kind == 1 {
                        if mac {
                            (94.0..160.).contains(&x) || (286.0..290.).contains(&x)
                        } else {
                            (36.0..102.).contains(&x) || (228.0..252.).contains(&x)
                        }
                    } else if mac {
                        x >= 64.
                    } else {
                        x < width - 40.
                    };
                    return if drag { 2 } else { 1 };
                }
                if x >= 0. && x < width && y >= 40. && y < rect.height() as f32 / scale {
                    return 1;
                }
            }
        }
        unsafe { DefSubclassProc(hwnd, msg, wp, lp) }
    }
    let hwnd = handle(win);
    if hwnd != 0 {
        unsafe {
            SetWindowSubclass(
                hwnd,
                caption,
                0x4e44,
                if main {
                    1
                } else if settings {
                    2
                } else {
                    0
                },
            );
        }
    }
}
#[cfg(not(windows))]
pub fn install_caption(_: &Window, _: bool, _: bool) {}

#[derive(Clone)]
pub struct Panel {
    pub shown: Instant,
    pub closing: Option<Instant>,
    sign: f32,
}
impl Default for Panel {
    fn default() -> Self {
        Self::new(3)
    }
}
impl Panel {
    pub fn new(edge: u32) -> Self {
        Self {
            shown: Instant::now(),
            closing: None,
            sign: if edge == 1 { -1. } else { 1. },
        }
    }
}

pub(crate) fn fluent(x: f32, out: bool) -> f32 {
    bezier(
        x,
        if out {
            (0.1, 0.9, 0.2, 1.)
        } else {
            (0.7, 0., 1., 0.5)
        },
    )
}
pub(crate) fn bezier(x: f32, (a, b, c, d): (f32, f32, f32, f32)) -> f32 {
    if x <= 0. || x >= 1. {
        return x.clamp(0., 1.);
    }
    fn bez(t: f32, a: f32, b: f32) -> f32 {
        3. * a * (1. - t) * (1. - t) * t + 3. * b * (1. - t) * t * t + t * t * t
    }
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..18 {
        let m = (lo + hi) * 0.5;
        if bez(m, a, c) < x {
            lo = m
        } else {
            hi = m
        }
    }
    bez((lo + hi) * 0.5, b, d)
}
impl Ui {
    pub fn close_panel(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.page != Main || self.still {
            if self.page == Settings {
                self.flush_fields(cx);
            }
            w.remove_window();
            return;
        }
        self.panel.closing.get_or_insert_with(Instant::now);
        cx.notify();
    }
    pub fn watch_focus(&self, win: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(win, async move |weak, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(80))
                .await;
            if weak
                .update_in(cx, |ui, w, cx| {
                    if ui.panel.shown.elapsed() < Duration::from_millis(600)
                        || chrome::client_is_foreground()
                        || chrome::left_button_down()
                    {
                        return true;
                    }
                    ui.close_panel(w, cx);
                    false
                })
                .ok()
                != Some(true)
            {
                break;
            }
        })
        .detach();
    }
    pub fn panel_frame(&self, content: Div, w: &mut Window) -> Div {
        if self.page != Main || self.still {
            return content;
        }
        let (opacity, y) = if let Some(t) = self.panel.closing {
            let progress = fluent(t.elapsed().as_secs_f32() / 0.14, false);
            if progress >= 1. {
                w.remove_window();
            }
            (1. - progress, progress * 14.)
        } else {
            let progress = fluent(self.panel.shown.elapsed().as_secs_f32() / 0.26, true);
            if progress >= 1. {
                return content;
            }
            (progress, (1. - progress) * 18.)
        };
        w.request_animation_frame();
        div().size_full().overflow_hidden().bg(rgb(BG)).child(
            content
                .absolute()
                .top(px(self.panel.sign * y))
                .opacity(opacity),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::{fluent, layout, PixelRect};
    #[test]
    fn dock_all_edges_negative_monitor_and_short_displays() {
        let a = PixelRect {
            left: -1920,
            top: -80,
            right: 0,
            bottom: 850,
        };
        for factor in [1., 1.25, 1.5, 2.] {
            for e in 0..4 {
                let r = layout(a, factor, e, 420., 700., true);
                let gap = (12. * factor).round() as i32;
                assert_eq!(
                    if e == 0 {
                        r.left - a.left
                    } else {
                        a.right - r.right
                    },
                    gap
                );
                assert_eq!(
                    if e == 1 {
                        r.top - a.top
                    } else {
                        a.bottom - r.bottom
                    },
                    gap
                );
                assert_eq!(r.height(), ((700. * factor) as i32).min(930 - gap * 2));
            }
        }
    }
    #[test]
    fn original_fluent_curves() {
        for out in [true, false] {
            assert_eq!(fluent(0., out), 0.);
            assert_eq!(fluent(1., out), 1.);
            assert!((1..=100)
                .all(|n| fluent(n as f32 / 100., out) > fluent((n - 1) as f32 / 100., out)));
        }
        assert!(fluent(0.5, true) > 0.95 && fluent(0.5, false) < 0.2);
    }
}
