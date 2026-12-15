// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use serde_json::json;
fn change(mode: usize) -> serde_json::Value {
    match mode {
        0 => json!({"Discoverable":false}),
        1 => json!({"Discoverable":true,"Receive":"contacts"}),
        _ => json!({"Discoverable":true,"Receive":"everyone"}),
    }
}
impl Ui {
    pub(super) fn receive_menu(&self, root: Div, w: &Window, cx: &mut Context<Self>) -> Div {
        let enabled = self.options.get(10) == Some(&true);
        let signed = self.state.apple_present;
        let mode = if self.options.first() == Some(&false) {
            0
        } else if enabled && signed && self.contacts {
            1
        } else {
            2
        };
        let mut root = root.child(click(
            at(if skin::mac(){66.}else{8.}, 5.5, 28., 28.).child(radar::mark(
                14.,
                14.,
                if mode == 0 { 0x888888 } else { TEAL },
            )),
            71001,
            cx,
            |s, _, _| {
                s.quick_popup = None;
                if s.recv_popup.take().is_none() {
                    s.recv_popup = Some(Instant::now())
                }
            },
        ));
        let Some(start) = self.recv_popup else {
            return root;
        };
        let fade = if self.still {
            1.
        } else {
            (start.elapsed().as_secs_f32() / 0.15).min(1.)
        };
        if fade < 1. {
            w.request_animation_frame()
        }
        let hint = if !enabled {
            "「仅限联系人」是实验性功能：在 设置 → Apple ID 里开启"
        } else if !signed {
            "「仅限联系人」需要先在 设置 → Apple ID 里登录或导入证书"
        } else {
            ""
        };
        let mut y = 34.;
        let mut menu = div().child(strong(txt(12., 20., 224., "接收", 12., INK)));
        for (i, title) in ["接收关闭", "仅限联系人", "所有人"].into_iter().enumerate() {
            if i == 1 && !enabled {
                continue;
            }
            let on = i == mode;
            let mut row = at(12., y, 238., 32.)
                .child(
                    at(8., 10., 12., 12.)
                        .rounded_full()
                        .border(px(1.5))
                        .border_color(rgb(if on { TEAL } else { SUB })),
                )
                .child(txt(28., 16., 200., title, 13., INK));
            if on {
                row = row.child(radar::disc(14., 16., 3., TEAL))
            }
            menu = menu.child(click(row, 71010 + i, cx, move |s, _, cx| {
                s.recv_popup = None;
                if i == 1 && !s.state.apple_present {
                    s.open_tab(Settings, Some(2), cx);
                    return;
                }
                if s.demo {
                    s.options[0] = i != 0;
                    if i != 0 {
                        s.contacts = i == 1;
                    }
                } else {
                    s.dispatch(live::Action::Settings(change(i)))
                }
            }));
            y += 32.;
        }
        if !hint.is_empty() {
            menu = menu.child(
                at(12., y + 6., 238., 34.)
                    .text_size(px(11.))
                    .line_height(px(16.))
                    .text_color(rgb(SUB))
                    .child(hint),
            );
            y += 38.;
        }
        root = root.child(div().absolute().size_full().occlude().on_mouse_down(
            MouseButton::Left,
            cx.listener(|s, _, _, cx| {
                s.recv_popup = None;
                cx.notify()
            }),
        ));
        root.child(
            panel(16., 47., 264., y + 12., 12., BG)
                .occlude()
                .shadow_lg()
                .opacity(fade)
                .child(menu),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::{change, json};
    #[test]
    fn off_preserves_last_policy() {
        assert_eq!(change(0), json!({"Discoverable":false}));
        assert_eq!(change(1)["Receive"], "contacts");
        assert_eq!(change(2)["Receive"], "everyone");
    }
}
