//! Shared vector renderer for FiNotch's horned smoked-glass mascot (`Pip`).
//! Used across the idle top notch, Settings sidebar badge, and Ask FiNotch chat.

use windows::Foundation::Numerics::Vector2;

use crate::config::{Rgba, Theme};
use crate::layout::RectF;
use crate::ui::painter::Painter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PipMood {
    Idle,
    Blink,
    Happy,
    Listening,
    Thinking(u8),
    Alert,
    Sleepy,
}

/// Draws the horned smoked-glass `Pip` silhouette at `(x, y)` (base 18×15 DIP × `s`).
pub fn draw_pip(p: &mut Painter, x: f32, y: f32, s: f32, mood: PipMood, theme: &Theme, accent_eyes: bool) {
    let pts = [
        Vector2 { x: x + 2.8 * s, y: y + 5.2 * s },
        Vector2 { x: x + 4.8 * s, y: y + 0.9 * s },
        Vector2 { x: x + 7.6 * s, y: y + 4.2 * s },
        Vector2 { x: x + 10.4 * s, y: y + 4.2 * s },
        Vector2 { x: x + 13.2 * s, y: y + 0.9 * s },
        Vector2 { x: x + 15.2 * s, y: y + 5.2 * s },
        Vector2 { x: x + 17.2 * s, y: y + 9.2 * s },
        Vector2 { x: x + 15.8 * s, y: y + 13.8 * s },
        Vector2 { x: x + 9.0 * s, y: y + 14.8 * s },
        Vector2 { x: x + 2.2 * s, y: y + 13.8 * s },
        Vector2 { x: x + 0.8 * s, y: y + 9.2 * s },
    ];
    let fill = match mood {
        PipMood::Happy | PipMood::Thinking(_) if accent_eyes => Rgba(theme.accent.0, theme.accent.1, theme.accent.2, 0x22),
        PipMood::Alert => Rgba(0xFF, 0x7A, 0x7A, 0x1E),
        _ => Rgba(theme.text.0, theme.text.1, theme.text.2, 0x22),
    };
    let rim = match mood {
        PipMood::Alert => Rgba(0xFF, 0x8A, 0x8A, 0x90),
        PipMood::Thinking(_) => Rgba(theme.accent.0, theme.accent.1, theme.accent.2, 0x92),
        _ => Rgba(theme.text.0, theme.text.1, theme.text.2, 0x7A),
    };
    p.fill_polygon(&pts, fill);
    let mut loop_pts = pts.to_vec();
    loop_pts.push(pts[0]);
    p.stroke(&loop_pts, 0.95 * s, rim);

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
        PipMood::Blink => {
            let eye_h = 1.15 * s;
            let eye_y = y + 8.4 * s;
            p.round_rect(RectF { x: x + 5.0 * s, y: eye_y, w: 2.5 * s, h: eye_h }, eye_h / 2.0, eye_c);
            p.round_rect(RectF { x: x + 10.5 * s, y: eye_y, w: 2.5 * s, h: eye_h }, eye_h / 2.0, eye_c);
        }
        PipMood::Sleepy => {
            let eye_h = 1.1 * s;
            let eye_y = y + 9.1 * s;
            p.round_rect(RectF { x: x + 4.9 * s, y: eye_y, w: 2.8 * s, h: eye_h }, eye_h / 2.0, Rgba(theme.text.0, theme.text.1, theme.text.2, 0xB0));
            p.round_rect(RectF { x: x + 10.3 * s, y: eye_y, w: 2.8 * s, h: eye_h }, eye_h / 2.0, Rgba(theme.text.0, theme.text.1, theme.text.2, 0xB0));
        }
        PipMood::Listening => {
            let eye_w = 2.25 * s;
            let eye_h = 4.6 * s;
            let eye_y = y + 7.1 * s;
            p.round_rect(RectF { x: x + 5.1 * s, y: eye_y, w: eye_w, h: eye_h }, eye_w / 2.0, eye_c);
            p.round_rect(RectF { x: x + 10.65 * s, y: eye_y, w: eye_w, h: eye_h }, eye_w / 2.0, eye_c);
        }
        PipMood::Thinking(phase) => {
            let shift = match phase % 4 {
                0 => -0.7,
                1 => 0.0,
                2 => 0.7,
                _ => 0.0,
            } * s;
            let pulse = if phase % 2 == 0 { 1.0 } else { 0.78 };
            let r = 1.25 * s * pulse;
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
            let eye_y = y + 6.8 * s;
            p.round_rect(RectF { x: x + 5.2 * s, y: eye_y, w: eye_w, h: eye_h }, eye_w / 2.0, eye_c);
            p.round_rect(RectF { x: x + 10.7 * s, y: eye_y, w: eye_w, h: eye_h }, eye_w / 2.0, eye_c);
        }
    }

    // Mouth / status indicator pill.
    let bar_c = match mood {
        PipMood::Alert => Rgba(0xFF, 0x86, 0x86, 0xE0),
        PipMood::Happy | PipMood::Thinking(_) | PipMood::Listening => theme.accent,
        _ if accent_eyes => theme.accent,
        _ => Rgba(theme.text.0, theme.text.1, theme.text.2, 0x90),
    };
    match mood {
        PipMood::Alert => p.circle(x + 9.0 * s, y + 12.2 * s, 1.1 * s, bar_c),
        PipMood::Happy => p.round_rect(RectF { x: x + 6.7 * s, y: y + 11.9 * s, w: 4.6 * s, h: 1.2 * s }, 0.6 * s, bar_c),
        _ => p.round_rect(RectF { x: x + 7.1 * s, y: y + 12.1 * s, w: 3.8 * s, h: 1.1 * s }, 0.55 * s, bar_c),
    }
}

/// Draws the smoked-glass rounded square badge with horned `Pip` inside (Settings sidebar).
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
        crate::ui::painter::shot::take("pip_moods", 220, 48, |p| {
            let moods = [
                PipMood::Idle,
                PipMood::Blink,
                PipMood::Happy,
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
}
