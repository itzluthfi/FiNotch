//! Shared vector renderer for FiNotch's glass-cat mascot (`Pip`).
//! Sleek cat ears (not horns), inner-ear tint, optional whiskers at larger sizes,
//! and expressive moods used across the idle top notch, Settings sidebar, and Tanya AI.

use windows::Foundation::Numerics::Vector2;

use crate::config::{Rgba, Theme};
use crate::layout::RectF;
use crate::ui::painter::Painter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PipMood {
    Idle,
    Blink,
    Wink,
    Happy,
    LookLeft,
    LookRight,
    Listening,
    Thinking(u8),
    Alert,
    Sleepy,
}

/// Draws the smoked-glass cat `Pip` silhouette at `(x, y)` (base 18×15 DIP × `s`).
pub fn draw_pip(p: &mut Painter, x: f32, y: f32, s: f32, mood: PipMood, theme: &Theme, accent_eyes: bool) {
    draw_pip_gaze(p, x, y, s, mood, 0.0, 0.0, theme, accent_eyes);
}

/// Draws `Pip` with smooth 2D cursor-gaze eye offsets (`gx: -1.4..=1.4`, `gy: -0.9..=0.9`).
pub fn draw_pip_gaze(p: &mut Painter, x: f32, y: f32, s: f32, mood: PipMood, gx: f32, gy: f32, theme: &Theme, accent_eyes: bool) {
    // Sleek glass cat head with pointed-rounded cat ears (not horns).
    let pts = [
        Vector2 { x: x + 2.6 * s, y: y + 5.6 * s },
        Vector2 { x: x + 3.9 * s, y: y + 1.0 * s },
        Vector2 { x: x + 7.2 * s, y: y + 4.3 * s },
        Vector2 { x: x + 10.8 * s, y: y + 4.3 * s },
        Vector2 { x: x + 14.1 * s, y: y + 1.0 * s },
        Vector2 { x: x + 15.4 * s, y: y + 5.6 * s },
        Vector2 { x: x + 17.3 * s, y: y + 9.4 * s },
        Vector2 { x: x + 15.7 * s, y: y + 13.8 * s },
        Vector2 { x: x + 9.0 * s, y: y + 14.9 * s },
        Vector2 { x: x + 2.3 * s, y: y + 13.8 * s },
        Vector2 { x: x + 0.7 * s, y: y + 9.4 * s },
    ];
    let fill = match mood {
        PipMood::Happy | PipMood::Wink | PipMood::Thinking(_) if accent_eyes => Rgba(theme.accent.0, theme.accent.1, theme.accent.2, 0x24),
        PipMood::Alert => Rgba(0xFF, 0x7A, 0x7A, 0x1E),
        _ => Rgba(theme.text.0, theme.text.1, theme.text.2, 0x24),
    };
    let rim = match mood {
        PipMood::Alert => Rgba(0xFF, 0x8A, 0x8A, 0x94),
        PipMood::Thinking(_) | PipMood::Wink => Rgba(theme.accent.0, theme.accent.1, theme.accent.2, 0x94),
        _ => Rgba(theme.text.0, theme.text.1, theme.text.2, 0x82),
    };
    p.fill_polygon(&pts, fill);

    // Subtle soft inner cat ears.
    let inner_c = Rgba(theme.accent.0, theme.accent.1, theme.accent.2, 0x2C);
    let left_ear = [
        Vector2 { x: x + 3.6 * s, y: y + 4.9 * s },
        Vector2 { x: x + 4.3 * s, y: y + 2.3 * s },
        Vector2 { x: x + 6.1 * s, y: y + 4.4 * s },
    ];
    let right_ear = [
        Vector2 { x: x + 14.4 * s, y: y + 4.9 * s },
        Vector2 { x: x + 13.7 * s, y: y + 2.3 * s },
        Vector2 { x: x + 11.9 * s, y: y + 4.4 * s },
    ];
    p.fill_polygon(&left_ear, inner_c);
    p.fill_polygon(&right_ear, inner_c);

    let loop_pts = [
        pts[0], pts[1], pts[2], pts[3], pts[4], pts[5], pts[6], pts[7], pts[8], pts[9], pts[10], pts[0],
    ];
    p.stroke(&loop_pts, 0.95 * s, rim);

    // Delicate cat whiskers when rendered medium/large (Settings badge, Tanya AI).
    if s >= 1.25 {
        let wc = Rgba(theme.text.0, theme.text.1, theme.text.2, 0x48);
        let ws = 0.55 * s;
        p.stroke(&[Vector2 { x: x + 2.1 * s, y: y + 10.2 * s }, Vector2 { x: x + 0.1 * s, y: y + 9.7 * s }], ws, wc);
        p.stroke(&[Vector2 { x: x + 2.2 * s, y: y + 11.6 * s }, Vector2 { x: x + 0.2 * s, y: y + 12.1 * s }], ws, wc);
        p.stroke(&[Vector2 { x: x + 15.9 * s, y: y + 10.2 * s }, Vector2 { x: x + 17.9 * s, y: y + 9.7 * s }], ws, wc);
        p.stroke(&[Vector2 { x: x + 15.8 * s, y: y + 11.6 * s }, Vector2 { x: x + 17.8 * s, y: y + 12.1 * s }], ws, wc);
    }

    let eye_c = match mood {
        PipMood::Alert => Rgba(0xFF, 0x96, 0x96, 0xFF),
        PipMood::Thinking(_) | PipMood::Listening => theme.accent,
        _ if accent_eyes => theme.accent,
        _ => theme.text,
    };

    match mood {
        PipMood::Happy => {
            let left_arc = [
                Vector2 { x: x + 4.7 * s, y: y + 9.9 * s },
                Vector2 { x: x + 6.4 * s, y: y + 7.1 * s },
                Vector2 { x: x + 8.1 * s, y: y + 9.9 * s },
            ];
            let right_arc = [
                Vector2 { x: x + 9.9 * s, y: y + 9.9 * s },
                Vector2 { x: x + 11.6 * s, y: y + 7.1 * s },
                Vector2 { x: x + 13.3 * s, y: y + 9.9 * s },
            ];
            p.stroke(&left_arc, 1.35 * s, eye_c);
            p.stroke(&right_arc, 1.35 * s, eye_c);
        }
        PipMood::Wink => {
            let left_arc = [
                Vector2 { x: x + 4.7 * s, y: y + 9.6 * s },
                Vector2 { x: x + 6.3 * s, y: y + 7.2 * s },
                Vector2 { x: x + 7.9 * s, y: y + 9.6 * s },
            ];
            p.stroke(&left_arc, 1.3 * s, eye_c);
            p.round_rect(RectF { x: x + 10.6 * s, y: y + 6.9 * s, w: 2.15 * s, h: 4.2 * s }, 1.08 * s, eye_c);
        }
        PipMood::Blink => {
            let eye_h = 1.15 * s;
            let eye_y = y + 8.4 * s;
            p.round_rect(RectF { x: x + 5.0 * s, y: eye_y, w: 2.5 * s, h: eye_h }, eye_h / 2.0, eye_c);
            p.round_rect(RectF { x: x + 10.5 * s, y: eye_y, w: 2.5 * s, h: eye_h }, eye_h / 2.0, eye_c);
        }
        PipMood::Sleepy => {
            let eye_h = 1.1 * s;
            let eye_y = y + 9.2 * s;
            p.round_rect(RectF { x: x + 4.9 * s, y: eye_y, w: 2.8 * s, h: eye_h }, eye_h / 2.0, Rgba(theme.text.0, theme.text.1, theme.text.2, 0xB5));
            p.round_rect(RectF { x: x + 10.3 * s, y: eye_y, w: 2.8 * s, h: eye_h }, eye_h / 2.0, Rgba(theme.text.0, theme.text.1, theme.text.2, 0xB5));
        }
        PipMood::LookLeft | PipMood::LookRight => {
            let shift = if mood == PipMood::LookLeft { -1.25 * s } else { 1.25 * s };
            let eye_w = 2.15 * s;
            let eye_h = 4.2 * s;
            let eye_y = y + 6.9 * s;
            p.round_rect(RectF { x: x + 5.2 * s + shift, y: eye_y, w: eye_w, h: eye_h }, eye_w / 2.0, eye_c);
            p.round_rect(RectF { x: x + 10.7 * s + shift, y: eye_y, w: eye_w, h: eye_h }, eye_w / 2.0, eye_c);
        }
        PipMood::Listening => {
            let eye_w = 2.3 * s;
            let eye_h = 4.7 * s;
            let eye_y = y + 6.8 * s;
            p.round_rect(RectF { x: x + 5.0 * s, y: eye_y, w: eye_w, h: eye_h }, eye_w / 2.0, eye_c);
            p.round_rect(RectF { x: x + 10.7 * s, y: eye_y, w: eye_w, h: eye_h }, eye_w / 2.0, eye_c);
        }
        PipMood::Thinking(phase) => {
            let shift = match phase % 4 {
                0 => -0.8,
                1 => 0.0,
                2 => 0.8,
                _ => 0.0,
            } * s;
            let pulse = if phase % 2 == 0 { 1.0 } else { 0.78 };
            let r = 1.3 * s * pulse;
            p.circle(x + 6.3 * s + shift, y + 8.7 * s, r, eye_c);
            p.circle(x + 11.7 * s + shift, y + 8.7 * s, r, eye_c);
        }
        PipMood::Alert => {
            p.circle(x + 6.3 * s, y + 8.4 * s, 1.45 * s, eye_c);
            p.circle(x + 11.7 * s, y + 8.4 * s, 1.45 * s, eye_c);
        }
        PipMood::Idle => {
            let eye_w = 2.1 * s;
            let eye_h = 4.3 * s;
            let ox = gx.clamp(-1.4, 1.4) * s;
            let oy = gy.clamp(-0.9, 0.9) * s;
            let eye_y = y + 6.8 * s + oy;
            p.round_rect(RectF { x: x + 5.2 * s + ox, y: eye_y, w: eye_w, h: eye_h }, eye_w / 2.0, eye_c);
            p.round_rect(RectF { x: x + 10.7 * s + ox, y: eye_y, w: eye_w, h: eye_h }, eye_w / 2.0, eye_c);
        }
    }

    // Tiny cat nose/smile mark.
    let bar_c = match mood {
        PipMood::Alert => Rgba(0xFF, 0x86, 0x86, 0xE0),
        PipMood::Happy | PipMood::Wink | PipMood::Thinking(_) | PipMood::Listening => theme.accent,
        _ if accent_eyes => theme.accent,
        _ => Rgba(theme.text.0, theme.text.1, theme.text.2, 0x90),
    };
    match mood {
        PipMood::Alert => p.circle(x + 9.0 * s, y + 12.2 * s, 1.05 * s, bar_c),
        PipMood::Happy | PipMood::Wink => {
            let w_smile = [
                Vector2 { x: x + 7.2 * s, y: y + 11.9 * s },
                Vector2 { x: x + 8.2 * s, y: y + 12.9 * s },
                Vector2 { x: x + 9.0 * s, y: y + 12.0 * s },
                Vector2 { x: x + 9.8 * s, y: y + 12.9 * s },
                Vector2 { x: x + 10.8 * s, y: y + 11.9 * s },
            ];
            p.stroke(&w_smile, 0.9 * s, bar_c);
        }
        _ => p.round_rect(RectF { x: x + 7.6 * s, y: y + 12.0 * s, w: 2.8 * s, h: 1.05 * s }, 0.52 * s, bar_c),
    }
}

/// Draws the smoked-glass rounded square badge with cat `Pip` inside (Settings sidebar).
pub fn draw_pip_badge(p: &mut Painter, badge: RectF, theme: &Theme) {
    p.round_rect(badge, badge.w * 0.27, Rgba(0x1D, 0x20, 0x26, 0xF2));
    p.round_rect_stroke(badge, badge.w * 0.27, 1.0, Rgba(0xFF, 0xFF, 0xFF, 0x3A));
    let s = (badge.w * 0.72) / 18.0;
    let pw = 18.0 * s;
    let ph = 15.0 * s;
    let px = badge.x + (badge.w - pw) / 2.0;
    let py = badge.y + (badge.h - ph) / 2.0;
    draw_pip(p, px, py, s, PipMood::Idle, theme, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pip_moods_render_cleanly() {
        let theme = Theme::default();
        crate::ui::painter::shot::take("pip_moods", 290, 48, |p| {
            let moods = [
                PipMood::Idle,
                PipMood::Blink,
                PipMood::Wink,
                PipMood::Happy,
                PipMood::LookLeft,
                PipMood::LookRight,
                PipMood::Listening,
                PipMood::Thinking(1),
                PipMood::Alert,
                PipMood::Sleepy,
            ];
            for (i, m) in moods.iter().enumerate() {
                draw_pip(p, 8.0 + i as f32 * 28.0, 14.0, 1.25, *m, &theme, i % 2 == 1);
            }
        });
    }

    #[test]
    fn gaze_offset_renders_all_directions() {
        let theme = Theme::default();
        crate::ui::painter::shot::take("pip_gaze", 120, 32, |p| {
            for (i, (gx, gy)) in [(-1.4, -0.8), (0.0, 0.0), (1.4, 0.8), (0.8, -0.7)].into_iter().enumerate() {
                draw_pip_gaze(p, 6.0 + i as f32 * 26.0, 8.0, 1.1, PipMood::Idle, gx, gy, &theme, false);
            }
        });
    }
}
