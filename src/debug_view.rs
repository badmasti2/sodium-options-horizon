use horizon_client::hud_layout::{GuiDraw, PoseOp};
use sodium_options::features::{enabled, number};

// Apply the theme after Horizon has chosen visible debug entries. This leaves
// reduced-debug rules, server line selection and the overlay's paint cache intact.
pub fn style(draws: &mut [GuiDraw], width: i32) {
    if !enabled("better_f3") {
        return;
    }
    let (heading, key, value, line) = match number("debug_colors") {
        1 => (0xffdaaaff, 0xffffaccc, 0xffa6e3ff, 0xffe4e1ff),
        2 => (0xffffd258, 0xffff9158, 0xffffefbf, 0xffffd094),
        3 => (0xff8dffa8, 0xff5fe3b5, 0xffbdffbe, 0xffacf8ce),
        4 => (0xffffffff, 0xffdadada, 0xffffffff, 0xffcccccc),
        _ => (0xff5bffff, 0xffffdf69, 0xffa0ff85, 0xffeeeeff),
    };
    let opacity = (number("debug_opacity") as u32 * 255 / 100) << 24;
    let gap = number("debug_gap") - 9;
    let inset = number("debug_margin");
    let swap = !enabled("debug_sides");
    let mut counts = [0, 0];
    let mut header = false;
    let mut dx = 0;
    let mut dy = 0;
    let mut nested = 0;
    for draw in draws.iter_mut().skip(1) {
        match draw {
            GuiDraw::Push(ops) => {
                if nested == 0 {
                    ops.insert(0, PoseOp::Translate(dx as f32, dy as f32));
                }
                nested += 1;
            }
            GuiDraw::Pop if nested == 0 => break, // The remaining commands paint charts.
            GuiDraw::Pop => nested -= 1,
            _ if nested > 0 => (),
            GuiDraw::Fill {
                x0,
                x1,
                y0,
                y1,
                color,
            } => {
                if matches!(*color, 0x90303030 | 0x90505050) {
                    let title = *color == 0x90303030;
                    if title || !header {
                        let right = *x0 > 2;
                        let side = usize::from(right);
                        let goal = if right ^ swap {
                            width - 2 - inset - (*x1 - *x0)
                        } else {
                            2 + inset
                        };
                        dx = goal.max(0) - *x0;
                        dy = (gap * counts[side]).max(1 - *y0);
                        counts[side] += 1;
                    }
                    header = title;
                    *color = opacity | if title { 0x172841 } else { 0x090d15 };
                    *x0 += dx;
                    *x1 += dx;
                } else if *x1 - *x0 == 1 {
                    let side = (*x0 > 1) ^ swap;
                    *x0 = if side { width - 1 - inset } else { inset };
                    *x1 = *x0 + 1;
                }
                *y0 += dy;
                *y1 += dy;
            }
            GuiDraw::Text {
                text,
                x,
                y,
                color,
                shadow,
            } => {
                *x += dx;
                *y += dy;
                *color = if header {
                    heading
                } else if *color == 0xffd0d0d0 {
                    // Keep the built-in X/Y/Z and status colors.
                    value
                } else if text.plain().ends_with(':') {
                    key
                } else {
                    line
                };
                *shadow = enabled("debug_shadow");
            }
            _ => {}
        }
    }
}
