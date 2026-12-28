//! A tile for every assistant the user keeps (#27), with drag-to-reorder.

use std::collections::HashMap;
use std::time::Instant;

use super::chat::{self, ChatMessage};
use super::commands::{self, AiTaskKind, LocalCommand};
use super::{Face, Tile, reordered, tiles};
use crate::config::{Rgba, Theme};
use crate::controls::system;
use crate::events::AppEvent;
use crate::i18n::tr;
use crate::layout::RectF;
use crate::mcp::McpCommand;
use crate::panels::{Ctx, Panel, PanelId};
use crate::ui::brand::Brands;
use crate::ui::field::Field;
use crate::ui::hit::{Action, HitRegion};
use crate::ui::painter::{Align, Painter, TextStyle};
use crate::ui::pip::{PipMood, draw_pip};
use crate::window::tray::TrayCommand;

const HEADER_H: f32 = 24.0;
const HEADER_GAP: f32 = 6.0;
const INPUT_H: f32 = 32.0;
const CTRL_V: char = '\u{16}';
const MAX_PROMPT: usize = 600;

const COLUMNS: usize = 7;
const GAP: f32 = 6.0;
const RADIUS: f32 = 16.0;
const TILE_ALPHA: u8 = 0x12;
const LOGO: f32 = 30.0;
const LABEL_H: f32 = 16.0;
/// Between a logo and its name.
const SPACE: f32 = 10.0;

/// A website's tile and an app's until its icon is read.
const GLYPH_SITE: char = '\u{E774}';
const GLYPH_APP: char = '\u{E71D}';

/// Pointer travel (DIP) before a press turns into a reorder drag.
const DRAG_START_DIP: f32 = 6.0;
const SLOT_INSET: f32 = 2.0;
const OVERFLOW_DIP: f32 = 6.0;
const LIFT_GROW: f32 = 2.5;

/// Critically damped spring rates (1/s): framerate-independent.
const OMEGA_SLOT: f32 = 22.0;
const OMEGA_FOLLOW: f32 = 55.0;
const OMEGA_DROP: f32 = 24.0;
const OMEGA_LIFT: f32 = 26.0;
const MAX_DT: f32 = 0.05;
const REST_POS: f32 = 0.15;
const REST_VEL: f32 = 3.0;
const REST_LIFT: f32 = 0.005;
const REST_LIFT_VEL: f32 = 0.05;
const FRAME_MS: u32 = 16;

#[derive(Clone, Copy, Debug, Default)]
struct Spring {
    pos: f32,
    vel: f32,
}

impl Spring {
    fn at(pos: f32) -> Self {
        Self { pos, vel: 0.0 }
    }

    fn snap(&mut self, target: f32) {
        self.pos = target;
        self.vel = 0.0;
    }

    fn step(&mut self, target: f32, omega: f32, dt: f32, rest_dist: f32, rest_vel: f32) -> bool {
        let dt = dt.clamp(0.0, MAX_DT);
        let decay = (-omega * dt).exp();
        let from = self.pos - target;
        let carry = (self.vel + omega * from) * dt;
        self.pos = target + (from + carry) * decay;
        self.vel = (self.vel - omega * carry) * decay;
        let moving = (self.pos - target).abs() > rest_dist || self.vel.abs() > rest_vel;
        if !moving {
            self.snap(target);
        }
        moving
    }
}

#[derive(Clone, Copy, Debug)]
struct Motion {
    x: Spring,
    y: Spring,
    lift: Spring,
}

impl Motion {
    fn at(x: f32, y: f32) -> Self {
        Self { x: Spring::at(x), y: Spring::at(y), lift: Spring::at(0.0) }
    }
}

struct Drag {
    key: String,
    index: usize,
    before: Vec<String>,
    origin: (f32, f32),
    grab: (f32, f32),
    pointer: (f32, f32),
    active: bool,
}

pub struct AiPanel {
    brands: Brands,
    tiles: Vec<Tile>,
    area: Option<RectF>,
    drag: Option<Drag>,
    floating: Option<String>,
    motion: HashMap<String, Motion>,
    last_step: Option<Instant>,
    animating: bool,
    /// Interactive Ask FiNotch chat mode (`false` = AI apps grid, `true` = Chat & local commands).
    chat_mode: bool,
    field: Field,
    history: Vec<ChatMessage>,
    busy: bool,
    busy_since: Option<Instant>,
    copied_until: Option<Instant>,
    seq: u64,
    pip_mood: PipMood,
    pip_mood_until: Option<Instant>,
    pip_phase_at: Instant,
    pip_phase: u8,
    provider_label: String,
    needs_key: bool,
    has_key: bool,
    mcp_on: bool,
}

impl Default for AiPanel {
    fn default() -> Self {
        Self {
            brands: Brands::default(),
            tiles: tiles(&Default::default()),
            area: None,
            drag: None,
            floating: None,
            motion: HashMap::new(),
            last_step: None,
            animating: false,
            chat_mode: false,
            field: Field::with_room(MAX_PROMPT),
            history: Vec::new(),
            busy: false,
            busy_since: None,
            copied_until: None,
            seq: 0,
            pip_mood: PipMood::Idle,
            pip_mood_until: None,
            pip_phase_at: Instant::now(),
            pip_phase: 0,
            provider_label: "Gemini".into(),
            needs_key: true,
            has_key: false,
            mcp_on: false,
        }
    }
}

/// Tile number `i` of `n`: up to seven a row, fewer share the width.
fn tile(i: usize, n: usize, area: RectF) -> RectF {
    let cols = n.clamp(1, COLUMNS);
    let rows = n.div_ceil(cols).max(1);
    let w = (area.w - GAP * (cols - 1) as f32) / cols as f32;
    let h = (area.h - GAP * (rows - 1) as f32) / rows as f32;
    RectF { x: area.x + (i % cols) as f32 * (w + GAP), y: area.y + (i / cols) as f32 * (h + GAP), w, h }
}

fn drag_top_left(pointer: (f32, f32), grab: (f32, f32), size: (f32, f32), area: RectF) -> (f32, f32) {
    let min_x = area.x - OVERFLOW_DIP;
    let max_x = (area.x + area.w - size.0 + OVERFLOW_DIP).max(min_x);
    let min_y = area.y - OVERFLOW_DIP;
    let max_y = (area.y + area.h - size.1 + OVERFLOW_DIP).max(min_y);
    ((pointer.0 - grab.0).clamp(min_x, max_x), (pointer.1 - grab.1).clamp(min_y, max_y))
}

fn target_slot(cx: f32, cy: f32, current: usize, count: usize, area: RectF) -> usize {
    if count <= 1 {
        return 0;
    }
    if let Some(idx) = (0..count).find(|&idx| tile(idx, count, area).inset(SLOT_INSET).contains(cx, cy)) {
        return idx;
    }
    let last = tile(count - 1, count, area);
    if cy >= last.y && cx >= last.x + last.w {
        return count - 1;
    }
    if !area.contains(cx, cy) {
        return (0..count)
            .min_by(|&a, &b| {
                let dist = |idx| {
                    let rect = tile(idx, count, area);
                    (rect.x + rect.w / 2.0 - cx).powi(2) + (rect.y + rect.h / 2.0 - cy).powi(2)
                };
                dist(a).total_cmp(&dist(b))
            })
            .unwrap_or(current);
    }
    current
}

fn same_area(a: RectF, b: RectF) -> bool {
    (a.x - b.x).abs() < 0.5 && (a.y - b.y).abs() < 0.5 && (a.w - b.w).abs() < 0.5 && (a.h - b.h).abs() < 0.5
}

impl AiPanel {
    fn open_tile(&self, index: usize, ctx: &mut Ctx) {
        if let Some(item) = self.tiles.get(index) {
            if super::is_site(&item.target) {
                system::open(&item.target);
            } else if super::opens(&item.target) && !crate::taskbar::pins::invoke_item(&item.target) {
                crate::log::debug("ai: the app did not start");
            }
            ctx.tx.send(AppEvent::CloseIsland);
        }
    }

    fn reset_motion(&mut self) {
        self.floating = None;
        self.motion.clear();
        self.last_step = None;
        self.animating = false;
    }

    fn restore_order(&mut self, before: &[String]) {
        self.tiles.sort_by_key(|item| before.iter().position(|key| key == &item.key).unwrap_or(usize::MAX));
    }

    fn cancel_drag(&mut self) {
        if let Some(drag) = self.drag.take()
            && drag.active
        {
            self.restore_order(&drag.before);
        }
    }

    fn update_drag_order(&mut self, area: RectF) {
        let count = self.tiles.len();
        let Some(drag) = self.drag.as_mut().filter(|drag| drag.active) else { return };
        let sample = tile(0, count, area);
        let (tx, ty) = drag_top_left(drag.pointer, drag.grab, (sample.w, sample.h), area);
        let next = target_slot(tx + sample.w / 2.0, ty + sample.h / 2.0, drag.index, count, area);
        if next != drag.index && drag.index < count && next < count {
            let moved = self.tiles.remove(drag.index);
            self.tiles.insert(next, moved);
            drag.index = next;
        }
    }

    fn step_motion(&mut self, area: RectF, dt: f32, animate: bool) {
        let count = self.tiles.len();
        let dragging_key = self.drag.as_ref().filter(|drag| drag.active).map(|drag| drag.key.as_str());
        if count == 0 || (dragging_key.is_none() && self.motion.is_empty()) {
            self.reset_motion();
            return;
        }
        let sample = tile(0, count, area);
        let drag_target = self.drag.as_ref().filter(|drag| drag.active).map(|drag| {
            drag_top_left(drag.pointer, drag.grab, (sample.w, sample.h), area)
        });
        let mut any_moving = dragging_key.is_some();

        for (idx, item) in self.tiles.iter().enumerate() {
            let slot = tile(idx, count, area);
            let is_dragged = dragging_key == Some(item.key.as_str());
            let (tx, ty, target_lift, omega) = if is_dragged {
                let (dx, dy) = drag_target.unwrap_or((slot.x, slot.y));
                (dx, dy, 1.0, OMEGA_FOLLOW)
            } else if self.floating.as_deref() == Some(item.key.as_str()) {
                (slot.x, slot.y, 0.0, OMEGA_DROP)
            } else {
                (slot.x, slot.y, 0.0, OMEGA_SLOT)
            };
            let state = self.motion.entry(item.key.clone()).or_insert_with(|| Motion::at(slot.x, slot.y));
            if !animate {
                state.x.snap(tx);
                state.y.snap(ty);
                state.lift.snap(target_lift);
            } else {
                any_moving |= state.x.step(tx, omega, dt, REST_POS, REST_VEL);
                any_moving |= state.y.step(ty, omega, dt, REST_POS, REST_VEL);
                any_moving |= state.lift.step(target_lift, OMEGA_LIFT, dt, REST_LIFT, REST_LIFT_VEL);
            }
        }

        self.motion.retain(|key, _| self.tiles.iter().any(|item| &item.key == key));
        self.animating = animate && any_moving;
        if !any_moving {
            self.reset_motion();
        }
    }

    fn draw_tile(&mut self, p: &mut Painter, theme: &Theme, item: &Tile, base: RectF, lift: f32) {
        let lift = lift.clamp(0.0, 1.0);
        let (rect, radius) = if lift > 0.01 {
            let grow = LIFT_GROW * lift;
            (RectF { x: base.x - grow, y: base.y - grow, w: base.w + 2.0 * grow, h: base.h + 2.0 * grow }, RADIUS + lift)
        } else {
            (base, RADIUS)
        };
        if lift > 0.01 {
            let ambient = RectF { x: rect.x - 1.5 * lift, y: rect.y + 5.0 * lift, w: rect.w + 3.0 * lift, h: rect.h + 2.0 * lift };
            p.round_rect(ambient, radius + 1.0, Rgba(0, 0, 0, (24.0 * lift).round() as u8));
            p.round_rect(RectF { y: rect.y + 2.5 * lift, ..rect }, radius, Rgba(0, 0, 0, (42.0 * lift).round() as u8));
            p.round_rect(rect, radius, Rgba(theme.tint.0, theme.tint.1, theme.tint.2, (220.0 * lift).round() as u8));
            let alpha = (TILE_ALPHA as f32 + 22.0 * lift).round() as u8;
            p.round_rect(rect, radius, Rgba(theme.text.0, theme.text.1, theme.text.2, alpha));
            p.sheen(rect, radius, theme.text, (24.0 * lift).round() as u8);
            p.round_rect_stroke(rect, radius, 1.0, Rgba(theme.accent.0, theme.accent.1, theme.accent.2, (130.0 * lift).round() as u8));
        } else {
            p.round_rect(rect, radius, Rgba(theme.text.0, theme.text.1, theme.text.2, TILE_ALPHA));
        }

        let logo_size = LOGO + 2.0 * lift;
        let y = rect.y + (rect.h - logo_size - SPACE - LABEL_H) / 2.0;
        let logo = RectF { x: rect.x + (rect.w - logo_size) / 2.0, y, w: logo_size, h: logo_size };
        match &item.face {
            Face::Brand(brand) => self.brands.draw(p, *brand, logo),
            Face::App(source) => match crate::ui::app_icons::get(source) {
                Some(bmp) => p.scaled_image(&bmp, logo),
                None => p.icon(GLYPH_APP, logo, 22.0 + lift, theme.subtext),
            },
            Face::Site => p.icon(GLYPH_SITE, logo, 22.0 + lift, theme.text),
        }
        let name = TextStyle { size: 11.0, weight: 600, color: theme.text, align: Align::Center, ..TextStyle::default() };
        p.text(&item.name, RectF { y: y + logo_size + SPACE, h: LABEL_H, ..rect }, &name);
    }

    fn sync_status(&mut self, cfg: &crate::config::Config) {
        let preset = chat::PRESETS.iter().find(|p| p.id == cfg.ai.chat.preset);
        self.provider_label = match preset {
            Some(p) if p.id == "custom" => "9Router".into(),
            Some(p) => p.name.into(),
            None => "Custom".into(),
        };
        self.needs_key = preset.is_none_or(|p| p.needs_key);
        self.has_key = chat::load_key().is_some();
        self.mcp_on = cfg.mcp.enabled;
    }

    fn set_mood(&mut self, mood: PipMood, ms: u64) {
        self.pip_mood = mood;
        self.pip_mood_until = Some(Instant::now() + std::time::Duration::from_millis(ms));
        self.pip_phase_at = Instant::now();
    }

    fn current_mood(&mut self) -> PipMood {
        if self.busy {
            let ms = self.busy_since.map_or(0, |t| t.elapsed().as_millis());
            self.pip_phase = ((ms / 220) % 4) as u8;
            return PipMood::Thinking(self.pip_phase);
        }
        if let Some(until) = self.pip_mood_until {
            if Instant::now() < until {
                return self.pip_mood;
            }
            self.pip_mood_until = None;
            self.pip_mood = PipMood::Idle;
        }
        if !self.field.text.trim().is_empty() && self.field.active() {
            return PipMood::Listening;
        }
        // Subtle periodic idle blink using wall-clock slice (zero extra timers when quiet).
        let elapsed_ms = self.pip_phase_at.elapsed().as_millis();
        if (elapsed_ms % 4200) > 4040 {
            PipMood::Blink
        } else {
            PipMood::Idle
        }
    }

    fn draw_mode_bar(&self, p: &mut Painter, area: RectF, hits: &mut Vec<HitRegion>) -> RectF {
        let theme = p.theme.clone();
        let faint = |c: Rgba, a: u8| Rgba(c.0, c.1, c.2, a);
        let top = RectF { h: HEADER_H, ..area };
        let pill_w = 58.0;
        let gap = 4.0;
        for (i, (is_chat, label)) in [(false, tr("Apps")), (true, tr("Ask"))].into_iter().enumerate() {
            let r = RectF { x: top.x + i as f32 * (pill_w + gap), y: top.y, w: pill_w, h: HEADER_H };
            let active = self.chat_mode == is_chat;
            p.round_rect(r, 8.0, if active { faint(theme.accent, 0x38) } else { faint(theme.text, 0x10) });
            p.text(
                label,
                r,
                &TextStyle {
                    size: 11.5,
                    weight: if active { 700 } else { 500 },
                    color: if active { theme.accent } else { theme.subtext },
                    align: Align::Center,
                    ..TextStyle::default()
                },
            );
            hits.push(HitRegion { rect: r, action: Action::AiTab(is_chat), drag: false });
        }

        // Right-aligned live connection status pill with green/amber dot (opens Settings → AI directly).
        let mut rx = top.x + top.w;
        let missing_key = self.needs_key && !self.has_key;
        let green = Rgba(0x22, 0xC5, 0x5E, 0xFF);
        let amber = Rgba(0xF5, 0x9E, 0x0B, 0xFF);
        let ai_ready = !missing_key;
        let dot_c = if ai_ready || self.mcp_on { green } else { amber };
        let setup_label = match (ai_ready, self.mcp_on) {
            (true, true) => format!("{} + MCP", self.provider_label),
            (true, false) => self.provider_label.clone(),
            (false, true) => format!("MCP · {}", tr("Set key")),
            (false, false) => format!("{} · {}", self.provider_label, tr("Set key")),
        };
        let setup_st = TextStyle { size: 10.5, weight: 600, color: if ai_ready || self.mcp_on { theme.text } else { theme.accent }, ..TextStyle::default() };
        let setup_w = (p.text_width(&setup_label, &setup_st).ceil() + 30.0).min(176.0);
        rx -= setup_w;
        let setup_r = RectF { x: rx, y: top.y, w: setup_w, h: HEADER_H };
        p.round_rect(setup_r, 8.0, Rgba(dot_c.0, dot_c.1, dot_c.2, 0x1E));
        p.round_rect_stroke(setup_r, 8.0, 1.0, Rgba(dot_c.0, dot_c.1, dot_c.2, 0x42));
        p.circle(setup_r.x + 11.0, setup_r.y + setup_r.h / 2.0, 3.2, dot_c);
        p.text(
            &setup_label,
            RectF { x: setup_r.x + 20.0, y: setup_r.y, w: setup_r.w - 26.0, h: setup_r.h },
            &TextStyle { ellipsis: true, ..setup_st },
        );
        hits.push(HitRegion { rect: setup_r, action: Action::AiSetup, drag: false });

        if self.chat_mode && !self.history.is_empty() {
            let clr_w = 48.0;
            let clr = RectF { x: rx - clr_w - 6.0, y: top.y, w: clr_w, h: HEADER_H };
            p.round_rect(clr, 8.0, faint(theme.text, 0x10));
            p.text(tr("Clear"), clr, &TextStyle { size: 11.0, weight: 500, color: theme.subtext, align: Align::Center, ..TextStyle::default() });
            hits.push(HitRegion { rect: clr, action: Action::AiClear, drag: false });
        }
        RectF { x: area.x, y: area.y + HEADER_H + HEADER_GAP, w: area.w, h: (area.h - HEADER_H - HEADER_GAP).max(0.0) }
    }

    fn draw_chat(&mut self, p: &mut Painter, area: RectF, hits: &mut Vec<HitRegion>) {
        let theme = p.theme.clone();
        let faint = |c: Rgba, a: u8| Rgba(c.0, c.1, c.2, a);
        let mood = self.current_mood();
        let input_r = RectF { x: area.x, y: area.y + area.h - INPUT_H, w: area.w, h: INPUT_H };
        let feed_h = (area.h - INPUT_H - 8.0).max(0.0);
        let feed = RectF { x: area.x, y: area.y, w: area.w, h: feed_h };

        if self.history.is_empty() && !self.busy {
            let st = TextStyle { size: 11.5, color: theme.subtext, align: Align::Center, ..TextStyle::default() };
            let missing_key = self.needs_key && !self.has_key;
            let pip_s = 1.85;
            let bob = match mood {
                PipMood::Happy => -2.5,
                PipMood::Listening => -1.0,
                _ => 0.0,
            };
            let block_h = 30.0 + 18.0 + 26.0 + if missing_key { 24.0 } else { 0.0 };
            let top_y = feed.y + ((feed.h - block_h) / 2.0).max(0.0);
            let px = feed.x + (feed.w - 18.0 * pip_s) / 2.0;
            draw_pip(p, px, top_y + bob, pip_s, mood, &theme, matches!(mood, PipMood::Happy | PipMood::Listening));
            let text_y = top_y + 32.0;
            p.text(tr("Ask FiNotch anything, or run a quick command"), RectF { y: text_y, h: 17.0, ..feed }, &st);

            // Clickable Quick-Action AI & Local chips.
            let chips: [(u8, &str); 7] = [
                (0, "Ringkas"),
                (1, "Perbaiki"),
                (2, "Translate EN"),
                (3, "Cek PC"),
                (6, "Health"),
                (4, "Sholat"),
                (5, "25m"),
            ];
            let chip_st = TextStyle { size: 10.5, weight: 600, color: theme.text, align: Align::Center, ..TextStyle::default() };
            let chip_gap = 6.0;
            let total_w: f32 = chips.iter().map(|(_, lbl)| p.text_width(lbl, &chip_st).ceil() + 18.0).sum::<f32>()
                + chip_gap * (chips.len() as f32 - 1.0);
            let mut cx = feed.x + ((feed.w - total_w) / 2.0).max(0.0);
            let cy = text_y + 22.0;
            for (id, lbl) in chips {
                let cw = p.text_width(lbl, &chip_st).ceil() + 18.0;
                if cx + cw > feed.x + feed.w {
                    break;
                }
                let cr = RectF { x: cx, y: cy, w: cw, h: 22.0 };
                let is_local = id >= 3;
                p.round_rect(cr, 11.0, if is_local { faint(theme.text, 0x12) } else { faint(theme.accent, 0x1E) });
                p.round_rect_stroke(cr, 11.0, 1.0, if is_local { faint(theme.text, 0x20) } else { faint(theme.accent, 0x3A) });
                p.text(lbl, cr, &TextStyle { color: if is_local { theme.text } else { theme.accent }, ..chip_st });
                hits.push(HitRegion { rect: cr, action: Action::AiQuick(id), drag: false });
                cx += cw + chip_gap;
            }

            if missing_key {
                let cta = tr("Setup Gemini / 9Router / API key");
                let cta_st = TextStyle { size: 10.0, weight: 600, color: theme.accent, align: Align::Center, ..TextStyle::default() };
                let cw = (p.text_width(cta, &cta_st).ceil() + 24.0).min(feed.w - 20.0);
                let cr = RectF { x: feed.x + (feed.w - cw) / 2.0, y: cy + 28.0, w: cw, h: 20.0 };
                p.round_rect(cr, 10.0, faint(theme.accent, 0x20));
                p.round_rect_stroke(cr, 10.0, 1.0, faint(theme.accent, 0x45));
                p.text(cta, cr, &cta_st);
                hits.push(HitRegion { rect: cr, action: Action::AiSetup, drag: false });
            }
        } else {
            p.push_clip(feed);
            let mut y = feed.y + feed.h;
            let max_w = feed.w - 28.0;

            // Live smooth animated Thinking bubble (NO duplicate Pip — only the bottom Pip stays calm!).
            if self.busy {
                let secs = self.busy_since.map_or(0.0, |t| t.elapsed().as_secs_f32());
                let status = format!("{} sedang berpikir… {secs:.1}s", self.provider_label);
                let st = TextStyle { size: 11.5, weight: 600, color: theme.accent, ellipsis: true, ..TextStyle::default() };
                let bw = (p.text_width(&status, &st).ceil() + 54.0).clamp(168.0, max_w);
                let bh = 30.0;
                y -= bh;
                let bubble = RectF { x: feed.x, y, w: bw, h: bh };
                let breathe = ((secs * 2.8).sin() * 0.5 + 0.5) as f32;
                let border_a = (0x24 as f32 + breathe * 0x2A as f32).round() as u8;
                p.round_rect(bubble, 11.0, faint(theme.accent, 0x16));
                p.round_rect_stroke(bubble, 11.0, 1.0, faint(theme.accent, border_a));
                // Continuous smooth 30 FPS sine-wave dots (zero choppy stepping!).
                let dots_x = bubble.x + 14.0;
                for di in 0..3 {
                    let wave = ((secs * 5.2 - di as f32 * 0.85).sin() * 0.5 + 0.5) as f32;
                    let dy = -wave * 3.0;
                    let r = 1.9 + wave * 0.9;
                    let da = (0x55 as f32 + wave * 0xAA as f32).round() as u8;
                    p.circle(dots_x + di as f32 * 8.5, bubble.y + bh / 2.0 + 0.5 + dy, r, faint(theme.accent, da));
                }
                p.text(
                    &status,
                    RectF { x: dots_x + 28.0, y: bubble.y, w: bw - (dots_x - bubble.x) - 38.0, h: bh },
                    &st,
                );
                y -= 6.0;
            }

            let line_st = TextStyle { size: 11.5, color: theme.text, ellipsis: true, ..TextStyle::default() };
            let copied_active = self.copied_until.is_some_and(|u| Instant::now() < u);
            let mut showed_copy = false;
            for msg in self.history.iter().rev().take(6) {
                let is_user = msg.role == "user";
                let is_err = !is_user && (msg.content.starts_with("AI error:") || msg.content == "Dibatalkan.");
                let show_copy = !is_user && !is_err && !showed_copy;
                if !is_user && !showed_copy {
                    showed_copy = true;
                }
                let wrapped = wrap_lines(&msg.content, 66, 6);
                let copy_pad = if show_copy { 48.0 } else { 0.0 };
                let widest = wrapped
                    .iter()
                    .map(|l| p.text_width(l, &line_st))
                    .fold(44.0_f32, f32::max);
                let bw = (widest + 22.0 + copy_pad).clamp(72.0, max_w);
                let h = wrapped.len() as f32 * 15.5 + 12.0;
                y -= h;
                if y + h < feed.y {
                    break;
                }
                let bx = if is_user { feed.x + feed.w - bw } else { feed.x };
                let bubble = RectF { x: bx, y, w: bw, h };
                let coral = Rgba(0xFF, 0x7A, 0x7A, 0xFF);
                let bg = if is_user {
                    faint(theme.accent, 0x2E)
                } else if is_err {
                    Rgba(coral.0, coral.1, coral.2, 0x1A)
                } else {
                    faint(theme.text, 0x14)
                };
                p.round_rect(bubble, 10.0, bg);
                if is_err {
                    p.round_rect_stroke(bubble, 10.0, 1.0, Rgba(coral.0, coral.1, coral.2, 0x42));
                }
                let text_w = bubble.w - 20.0 - copy_pad;
                let msg_st = if is_err { TextStyle { color: coral, ..line_st } } else { line_st };
                for (li, line) in wrapped.iter().enumerate() {
                    let lr = RectF { x: bubble.x + 10.0, y: bubble.y + 6.0 + li as f32 * 15.5, w: text_w.max(20.0), h: 15.5 };
                    p.text(line, lr, &msg_st);
                }
                if show_copy {
                    let lbl = if copied_active { "✓" } else { "Salin" };
                    let cw = 40.0;
                    let cr = RectF { x: bubble.x + bubble.w - cw - 6.0, y: bubble.y + 5.0, w: cw, h: 18.0 };
                    let green = Rgba(0x22, 0xC5, 0x5E, 0xFF);
                    p.round_rect(cr, 7.0, if copied_active { Rgba(green.0, green.1, green.2, 0x2E) } else { faint(theme.text, 0x16) });
                    p.text(
                        lbl,
                        cr,
                        &TextStyle {
                            size: 9.8,
                            weight: 600,
                            color: if copied_active { green } else { theme.subtext },
                            align: Align::Center,
                            ..TextStyle::default()
                        },
                    );
                    hits.push(HitRegion { rect: cr, action: Action::AiCopy, drag: false });
                }
                y -= 6.0;
            }
            p.pop_clip();
        }

        // Single calm Pip beside the input box (stays still — no jumpy bobbing while thinking!).
        let send_w = 56.0;
        let left_pip = 26.0;
        let input_mood = if self.busy { PipMood::Listening } else { mood };
        draw_pip(
            p,
            input_r.x + 2.0,
            input_r.y + (input_r.h - 15.0 * 1.1) / 2.0,
            1.1,
            input_mood,
            &theme,
            self.busy || matches!(mood, PipMood::Happy | PipMood::Listening),
        );
        let field_r = RectF { x: input_r.x + left_pip, w: input_r.w - send_w - 6.0 - left_pip, ..input_r };
        p.round_rect(field_r, INPUT_H / 2.0, faint(theme.text, if self.field.active() { 0x20 } else { 0x14 }));
        self.field.draw(
            p,
            RectF { x: field_r.x + 14.0, w: field_r.w - 26.0, ..field_r },
            if self.busy { tr("Thinking…") } else { tr("Ask or type a command…") },
            12.0,
        );
        hits.push(HitRegion { rect: field_r, action: Action::AiFocus, drag: false });

        let send_r = RectF { x: field_r.x + field_r.w + 6.0, y: input_r.y, w: send_w, h: INPUT_H };
        if self.busy {
            let coral = Rgba(0xFF, 0x7A, 0x7A, 0xFF);
            p.round_rect(send_r, INPUT_H / 2.0, Rgba(coral.0, coral.1, coral.2, 0x28));
            p.round_rect_stroke(send_r, INPUT_H / 2.0, 1.0, Rgba(coral.0, coral.1, coral.2, 0x62));
            p.text("Stop", send_r, &TextStyle { size: 11.5, weight: 700, color: coral, align: Align::Center, ..TextStyle::default() });
            hits.push(HitRegion { rect: send_r, action: Action::AiStop, drag: false });
        } else {
            p.round_rect(send_r, INPUT_H / 2.0, faint(theme.accent, 0x3C));
            p.text(tr("Send"), send_r, &TextStyle { size: 11.5, weight: 700, color: theme.accent, align: Align::Center, ..TextStyle::default() });
            hits.push(HitRegion { rect: send_r, action: Action::AiSend, drag: false });
        }
    }

    fn run_local_command(&mut self, cmd: LocalCommand, ctx: &mut Ctx) -> Option<String> {
        Some(match cmd {
            LocalCommand::StartTimer { minutes } => {
                ctx.tx.send(AppEvent::Mcp(McpCommand::TimerStart { minutes }));
                format!("Timer dimulai {minutes} menit.")
            }
            LocalCommand::SetVolume { percent } => {
                let level = (percent as f32 / 100.0).clamp(0.0, 1.0);
                match crate::controls::audio::Audio::new().and_then(|a| a.set_volume(level)) {
                    Ok(()) => format!("Volume diatur ke {percent}%."),
                    Err(e) => format!("Gagal atur volume: {e}"),
                }
            }
            LocalCommand::SetMute { mute } => match crate::controls::audio::Audio::new().and_then(|a| a.set_speaker_mute(mute)) {
                Ok(()) => if mute { "Speaker dibisukan.".into() } else { "Suara speaker dinyalakan.".into() },
                Err(e) => format!("Gagal atur mute: {e}"),
            },
            LocalCommand::SetMicMute { mute } => match crate::controls::audio::Audio::new().and_then(|a| a.set_mic_mute(mute)) {
                Ok(()) => if mute { "Mikrofon dibisukan.".into() } else { "Mikrofon dinyalakan.".into() },
                Err(e) => format!("Gagal atur mic: {e}"),
            },
            LocalCommand::OpenApp { query } => {
                system::open(&query);
                format!("Membuka {query}…")
            }
            LocalCommand::AddTodo { text } => {
                let saved = persist_todo(&text);
                ctx.tx.send(AppEvent::Mcp(McpCommand::Notify { title: tr("Todo").into(), body: saved.clone() }));
                format!("Tersimpan ke To-Do: {saved}")
            }
            LocalCommand::ListTodos => list_todos_text(),
            LocalCommand::AppendNote { text } => {
                persist_note(&text);
                ctx.tx.send(AppEvent::Mcp(McpCommand::Notify { title: tr("Notes").into(), body: text.clone() }));
                format!("Tersimpan ke Catatan: {text}")
            }
            LocalCommand::ListNotes => list_notes_text(),
            LocalCommand::SystemStatus => {
                let cpu = crate::ui::idle_text::cpu_percent();
                let (ram_pct, ram_used, ram_total) = crate::ui::idle_text::ram_stats();
                let bat = crate::ui::idle_text::battery_percent().map(|p| format!("{p}%")).unwrap_or_else(|| "AC".into());
                let bh = crate::controls::health::cached_battery_pct().map(|p| format!(" (sehat {p}%)")).unwrap_or_default();
                let disks = crate::widgets::drives::read()
                    .into_iter()
                    .take(4)
                    .map(|d| format!("{}: {} / {} bebas", d.letter, d.free, d.total))
                    .collect::<Vec<_>>()
                    .join(" · ");
                if disks.is_empty() {
                    format!("CPU {cpu}% · RAM {ram_used:.1}/{ram_total:.0} GB ({ram_pct}%) · Baterai {bat}{bh}")
                } else {
                    format!("CPU {cpu}% · RAM {ram_used:.1}/{ram_total:.0} GB ({ram_pct}%) · Baterai {bat}{bh}\n{disks}")
                }
            }
            LocalCommand::Health => {
                self.seq += 1;
                let seq = self.seq;
                let tx = ctx.tx.clone();
                self.busy = true;
                self.busy_since = Some(Instant::now());
                crate::app::set_pip_thinking(true);
                std::thread::Builder::new()
                    .name("finotch-health".into())
                    .spawn(move || {
                        let snap = crate::controls::health::read_cached();
                        let reply = crate::controls::health::format_summary(&snap);
                        tx.send(AppEvent::AiReply { seq, answer: Ok(reply) });
                    })
                    .ok();
                return None;
            }
            LocalCommand::ScanJunk => {
                self.seq += 1;
                let seq = self.seq;
                let tx = ctx.tx.clone();
                self.busy = true;
                self.busy_since = Some(Instant::now());
                crate::app::set_pip_thinking(true);
                std::thread::Builder::new()
                    .name("finotch-junk".into())
                    .spawn(move || {
                        let report = crate::controls::junk::scan();
                        tx.send(AppEvent::AiReply { seq, answer: Ok(crate::controls::junk::format_report(&report)) });
                    })
                    .ok();
                return None;
            }
            LocalCommand::CleanTemp => {
                self.seq += 1;
                let seq = self.seq;
                let tx = ctx.tx.clone();
                self.busy = true;
                self.busy_since = Some(Instant::now());
                crate::app::set_pip_thinking(true);
                std::thread::Builder::new()
                    .name("finotch-clean".into())
                    .spawn(move || {
                        let res = crate::controls::junk::clean_user_temp();
                        let reply = format!(
                            "Selesai bersihkan %TEMP%!\n• Dibebaskan: {} ({} file dihapus, {} file aktif dilewati)",
                            crate::controls::junk::format_bytes(res.freed_bytes),
                            res.removed_files,
                            res.skipped_files
                        );
                        tx.send(AppEvent::AiReply { seq, answer: Ok(reply) });
                    })
                    .ok();
                return None;
            }
            LocalCommand::Calc { answer } => answer,
            LocalCommand::NextPrayer => {
                use chrono::Timelike;
                let now = chrono::Local::now();
                let mins = (now.hour() * 60 + now.minute()) as u16;
                let city = crate::prayer::find_city(&ctx.cfg.widgets.place).unwrap_or(crate::prayer::CITIES_ID[0]);
                let pt = crate::prayer::calculate(now.date_naive(), city.lat, city.lon, city.tz_hours, crate::prayer::Method::KemenagRi);
                let (p_name, p_at, _) = pt.next_after(mins);
                format!("{p_name} pukul {} ({})", crate::prayer::format_hhmm(p_at), city.name)
            }
            LocalCommand::OpenSettings => {
                ctx.tx.send(AppEvent::Run(TrayCommand::OpenSettings));
                "Membuka Pengaturan FiNotch…".into()
            }
            LocalCommand::Screenshot => {
                ctx.tx.send(AppEvent::Screenshot { whole: false });
                "Membuka pemilih screenshot…".into()
            }
            LocalCommand::LockPc => {
                let _ = std::process::Command::new("rundll32.exe").arg("user32.dll,LockWorkStation").spawn();
                "Mengunci layar PC…".into()
            }
            LocalCommand::Help => {
                "Lokal: timer 10m · pomodoro · vol 40 · mute · cek pc · health / ssd · sampah · bersihkan temp · 15*4800 · tugas ... · catat ... · sholat · ss · kunci\nAI (otomatis baca clipboard jika kosong): ringkas · perbaiki · jelaskan · tr:en / tr:id / tr:ja".into()
            }
            LocalCommand::AiTask { .. } => return None,
        })
    }

    fn run_ai_task(&mut self, kind: AiTaskKind, text: Option<String>, ctx: &mut Ctx) {
        let content = match text {
            Some(t) => t,
            None => match crate::clipboard::watch::read_text(ctx.hwnd).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
                Some(clip) => clip,
                None => {
                    self.history.push(ChatMessage::assistant("Clipboard kosong — salin teks dulu atau ketik setelah perintah."));
                    self.set_mood(PipMood::Alert, 2200);
                    return;
                }
            },
        };
        let snippet: String = content.chars().take(1200).collect();
        let prompt_for_llm = match kind {
            AiTaskKind::Summarize => format!("Ringkas teks berikut dalam maksimal 3 poin singkat:\n{snippet}"),
            AiTaskKind::Fix => format!("Perbaiki ejaan dan tata bahasa teks berikut agar rapi dan natural. Balas hanya teks hasil perbaikan:\n{snippet}"),
            AiTaskKind::Explain => format!("Jelaskan secara singkat dan mudah dipahami:\n{snippet}"),
            AiTaskKind::Translate(lang) => format!("Translate this concisely into {lang}. Reply with only the translation:\n{snippet}"),
        };
        self.dispatch_llm(prompt_for_llm, ctx);
    }

    fn dispatch_llm(&mut self, final_user_msg: String, ctx: &mut Ctx) {
        if !ctx.cfg.ai.chat.enabled {
            self.history.push(ChatMessage::assistant("Chat AI sedang dimatikan di Pengaturan → AI."));
            self.set_mood(PipMood::Alert, 2400);
            return;
        }
        self.seq += 1;
        let seq = self.seq;
        let endpoint = ctx.cfg.ai.chat.endpoint.clone();
        let model = ctx.cfg.ai.chat.model.clone();
        let mut history = self.history.clone();
        if let Some(last) = history.last_mut() {
            last.content = final_user_msg;
        }
        let tx = ctx.tx.clone();
        self.busy = true;
        self.busy_since = Some(Instant::now());
        crate::app::set_pip_thinking(true);
        std::thread::Builder::new()
            .name("finotch-ai".into())
            .spawn(move || {
                let system_prompt = super::tools::build_system_prompt();
                let answer = chat::send_with_rotation_system(&endpoint, &model, &history, &system_prompt)
                    .map(|(reply, _, _)| reply);
                tx.send(AppEvent::AiReply { seq, answer });
            })
            .ok();
    }

    fn cancel_busy(&mut self) {
        if self.busy {
            self.seq = self.seq.wrapping_add(1);
            self.busy = false;
            self.busy_since = None;
            crate::app::set_pip_thinking(false);
            self.set_mood(PipMood::Idle, 400);
            self.history.push(ChatMessage::assistant("Dibatalkan."));
        }
    }

    fn push_user(&mut self, prompt: String) {
        self.history.push(ChatMessage::user(prompt));
        if self.history.len() > 24 {
            let drop_n = self.history.len() - 24;
            self.history.drain(0..drop_n);
        }
    }

    fn submit_raw(&mut self, prompt: String, ctx: &mut Ctx) {
        let prompt = prompt.trim().to_string();
        if prompt.is_empty() || self.busy {
            return;
        }
        self.push_user(prompt.clone());

        if let Some(cmd) = commands::parse(&prompt) {
            if let LocalCommand::AiTask { kind, text } = cmd {
                self.run_ai_task(kind, text, ctx);
                return;
            }
            if let Some(reply) = self.run_local_command(cmd, ctx) {
                self.history.push(ChatMessage::assistant(reply));
                self.set_mood(PipMood::Happy, 2400);
                crate::app::trigger_pip_happy(2400);
                return;
            }
            if self.busy {
                return;
            }
        }

        let llm_prompt = if let Some((target_lang, body)) = chat::parse_translate(&prompt) {
            format!("Translate this concisely into {target_lang}. Reply with only the translation:\n{body}")
        } else {
            prompt
        };
        self.dispatch_llm(llm_prompt, ctx);
    }

    fn submit(&mut self, ctx: &mut Ctx) {
        let prompt = self.field.text.trim().to_string();
        if prompt.is_empty() || self.busy {
            return;
        }
        self.field.text.clear();
        self.submit_raw(prompt, ctx);
    }
}

fn complete_todo_matching(keyword: &str) -> Option<String> {
    let q = keyword.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    let path = crate::config::data_dir().join("todos.json");
    let mut items: Vec<crate::todo::Todo> = crate::kept::load(&path);
    let idx = items.iter().position(|t| !t.done && t.text.to_ascii_lowercase().contains(&q))?;
    items[idx].done = true;
    let label = items[idx].text.clone();
    let ordered = crate::todo::ordered(&items);
    let _ = crate::kept::save(&path, &ordered);
    Some(label)
}

fn execute_tool_actions(actions: &[super::tools::ToolAction], ctx: &mut Ctx) -> Vec<String> {
    use super::tools::ToolAction;
    let mut out = Vec::new();
    for a in actions {
        match a {
            ToolAction::NoteAdd(text) => {
                persist_note(text);
                out.push(format!("✓ Note disimpan: {text}"));
            }
            ToolAction::TodoAdd(text) => {
                let label = persist_todo(text);
                out.push(format!("✓ Tugas ditambahkan: {label}"));
            }
            ToolAction::TodoDone(kw) => match complete_todo_matching(kw) {
                Some(label) => out.push(format!("✓ Tugas selesai: {label}")),
                None => out.push(format!("• Tugas \"{kw}\" tidak ditemukan")),
            },
            ToolAction::Timer(minutes) => {
                ctx.tx.send(AppEvent::Mcp(McpCommand::TimerStart { minutes: *minutes }));
                out.push(format!("✓ Timer {minutes} menit dimulai"));
            }
            ToolAction::WaterAdd(ml) => {
                let mut w = crate::widgets::water::load();
                w.add(*ml);
                crate::widgets::water::save(&w);
                out.push(format!("✓ Minum +{ml} ml dicatat ({} gelas)", w.cups()));
            }
            ToolAction::Volume(pct) => {
                let _ = crate::controls::audio::Audio::new().and_then(|au| au.set_volume(*pct as f32 / 100.0));
                out.push(format!("✓ Volume diatur ke {pct}%"));
            }
            ToolAction::Mute(mute) => {
                let _ = crate::controls::audio::Audio::new().and_then(|au| au.set_speaker_mute(*mute));
                out.push(if *mute { "✓ Audio dibisukan".into() } else { "✓ Audio diaktifkan".into() });
            }
            ToolAction::CleanTemp => {
                let res = crate::controls::junk::clean_user_temp();
                out.push(format!("✓ %TEMP% dibersihkan: {} ({} file)", crate::controls::junk::format_bytes(res.freed_bytes), res.removed_files));
            }
            ToolAction::Health => {
                let h = crate::controls::health::read_cached();
                let bat = h.battery.as_ref().map_or("—".into(), |b| format!("{}%", b.health_pct));
                let ssd = if h.disks.is_empty() {
                    "—".into()
                } else {
                    h.disks.iter().map(|d| format!("{} {}", d.name.split_whitespace().next().unwrap_or("Disk"), d.status)).collect::<Vec<_>>().join(", ")
                };
                out.push(format!("✓ Baterai: {bat} · Disk: {ssd}"));
            }
            ToolAction::Junk => {
                let r = crate::controls::junk::scan();
                out.push(format!("✓ Sampah aman: {}", crate::controls::junk::format_bytes(r.total_bytes())));
            }
            ToolAction::SearchFile(query) => {
                let drives = crate::search::index::available_drives();
                let cancel = std::sync::atomic::AtomicBool::new(false);
                let scanned = std::sync::atomic::AtomicUsize::new(0);
                let found = crate::controls::analyzer::search_files(
                    query,
                    &drives,
                    crate::controls::analyzer::ExtFilter::All,
                    crate::controls::analyzer::SortMode::Newest,
                    &cancel,
                    &scanned,
                );
                if found.is_empty() {
                    out.push(format!("• Tidak ditemukan file untuk \"{query}\""));
                } else {
                    let preview = found.iter().take(3).map(|f| f.path.clone()).collect::<Vec<_>>().join("\n  ");
                    out.push(format!("✓ {} file ditemukan:\n  {preview}", found.len()));
                }
            }
            ToolAction::OpenSettings(page) => {
                let target = match page.trim().to_ascii_lowercase().as_str() {
                    "file & disk" | "file" | "disk" | "cleaner" => Some("File & Disk"),
                    "ai" => Some("AI"),
                    "taskbar" | "dock" => Some("Taskbar"),
                    "appearance" | "tampilan" => Some("Appearance"),
                    "general" | "umum" => Some("General"),
                    _ => None,
                };
                crate::settings::window::open_page(ctx.dev, target);
                out.push(format!("✓ Membuka Pengaturan{}", target.map_or(String::new(), |t| format!(" → {t}"))));
            }
            ToolAction::OpenFolder(name) => {
                let home = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from).unwrap_or_default();
                let path = match name.trim().to_ascii_lowercase().as_str() {
                    "downloads" | "download" | "unduhan" => home.join("Downloads"),
                    "desktop" => home.join("Desktop"),
                    "documents" | "document" | "dokumen" => home.join("Documents"),
                    "pictures" | "gambar" => home.join("Pictures"),
                    _ => home,
                };
                crate::controls::system::open(&path.to_string_lossy());
                out.push(format!("✓ Membuka {}", path.display()));
            }
            ToolAction::OpenApp(query) => {
                crate::controls::system::open(query);
                out.push(format!("✓ Membuka {query}"));
            }
        }
    }
    out
}

/// Appends a task directly into `data\todos.json` (used by both Ask FiNotch and MCP `todo_add`).
pub(crate) fn persist_todo(text: &str) -> String {
    let path = crate::config::data_dir().join("todos.json");
    let mut items: Vec<crate::todo::Todo> = crate::kept::load(&path);
    let now = crate::calendar::remind::now();
    let (label, due) = crate::todo::parse(text, now).unwrap_or_else(|| (text.trim().to_string(), None));
    if items.len() < crate::todo::MOST && !label.is_empty() {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        items.push(crate::todo::Todo { text: label.clone(), due, done: false, added_ms: ms });
        items = crate::todo::ordered(&items);
        let _ = crate::kept::save(&path, &items);
    }
    label
}

/// Appends a note directly into `data\notes.json` (used by both Ask FiNotch and MCP `note_append`).
pub(crate) fn persist_note(text: &str) {
    let path = crate::config::data_dir().join("notes.json");
    let mut notes: Vec<crate::notes::Note> = crate::kept::load(&path);
    let clean = text.trim();
    if !clean.is_empty() && notes.len() < crate::notes::MOST {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        notes.push(crate::notes::Note { text: clean.to_string(), at_ms: ms });
        notes = crate::notes::tidied(&notes);
        let _ = crate::kept::save(&path, &notes);
    }
}

/// Appends a file path directly into `data\shelf.json` (used by MCP `shelf_add`).
pub(crate) fn persist_shelf(raw_path: &str) {
    let clean = raw_path.trim();
    if clean.is_empty() {
        return;
    }
    let path = crate::config::data_dir().join("shelf.json");
    let items: Vec<crate::shelf::Item> = crate::kept::load(&path);
    let (next, changed) = crate::shelf::with(&items, &[clean.to_string()]);
    if changed {
        let _ = crate::kept::save(&path, &next);
    }
}

fn list_todos_text() -> String {
    let path = crate::config::data_dir().join("todos.json");
    let items: Vec<crate::todo::Todo> = crate::todo::ordered(&crate::kept::load::<Vec<crate::todo::Todo>>(&path));
    let open: Vec<&crate::todo::Todo> = items.iter().filter(|t| !t.done).take(5).collect();
    if open.is_empty() {
        return "Belum ada tugas aktif.".into();
    }
    let mut lines = vec![format!("Tugas aktif ({}):", open.len())];
    for t in open {
        lines.push(format!("• {}", t.text));
    }
    lines.join("\n")
}

fn list_notes_text() -> String {
    let path = crate::config::data_dir().join("notes.json");
    let notes: Vec<crate::notes::Note> = crate::notes::tidied(&crate::kept::load::<Vec<crate::notes::Note>>(&path));
    if notes.is_empty() {
        return "Belum ada catatan tersimpan.".into();
    }
    let mut lines = vec![format!("Catatan terbaru ({}):", notes.len().min(4))];
    for n in notes.iter().take(4) {
        lines.push(format!("• {}", n.title()));
    }
    lines.join("\n")
}

fn wrap_lines(text: &str, max_chars: usize, max_lines: usize) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.lines() {
        let mut cur = String::new();
        let mut words = para.split_whitespace().peekable();
        if words.peek().is_none() {
            continue;
        }
        while let Some(word) = words.next() {
            if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > max_chars {
                out.push(std::mem::take(&mut cur));
                if out.len() == max_lines {
                    if let Some(last) = out.last_mut()
                        && !last.ends_with('…')
                    {
                        last.push('…');
                    }
                    return out;
                }
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        if !cur.is_empty() {
            out.push(cur);
            if out.len() == max_lines {
                return out;
            }
        }
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

impl Panel for AiPanel {
    fn id(&self) -> PanelId {
        PanelId::Ai
    }

    fn on_open(&mut self, ctx: &mut Ctx) {
        self.tiles = tiles(&ctx.cfg.ai);
        self.sync_status(&ctx.cfg);
        self.drag = None;
        self.reset_motion();
        if self.tiles.iter().any(|item| matches!(item.face, Face::App(_))) {
            crate::ui::app_icons::start(ctx.tx.clone());
        }
    }

    fn on_close(&mut self, _ctx: &mut Ctx) {
        self.field.release();
        self.cancel_drag();
        self.reset_motion();
    }

    fn tick_ms(&self) -> Option<u32> {
        if self.animating {
            Some(FRAME_MS)
        } else if self.chat_mode && self.busy {
            Some(33) // Smooth 30 FPS sine-wave Thinking dots & breathing rim
        } else if self.chat_mode && (self.pip_mood_until.is_some() || self.copied_until.is_some_and(|u| Instant::now() < u)) {
            Some(220)
        } else {
            None
        }
    }

    fn holds_open(&self) -> bool {
        self.drag.as_ref().is_some_and(|drag| drag.active) || (self.chat_mode && self.field.has_keyboard())
    }

    fn on_press(&mut self, x: f32, y: f32, _ctx: &mut Ctx) -> bool {
        if self.chat_mode || self.tiles.len() <= 1 || crate::ui::touch::from_finger() {
            return false;
        }
        let Some(area) = self.area else { return false };
        let count = self.tiles.len();
        let Some(index) = (0..count).find(|&idx| tile(idx, count, area).contains(x, y)) else { return false };
        let key = self.tiles[index].key.clone();
        let slot = tile(index, count, area);
        let (rx, ry) = self.motion.get(&key).map_or((slot.x, slot.y), |state| (state.x.pos, state.y.pos));
        let before = self.tiles.iter().map(|item| item.key.clone()).collect();
        self.drag = Some(Drag { key, index, before, origin: (x, y), grab: (x - rx, y - ry), pointer: (x, y), active: false });
        true
    }

    fn on_press_move(&mut self, x: f32, y: f32) {
        if self.chat_mode {
            return;
        }
        let Some(area) = self.area else { return };
        let Some(drag) = self.drag.as_mut() else { return };
        drag.pointer = (x, y);
        if !drag.active && (x - drag.origin.0).hypot(y - drag.origin.1) >= DRAG_START_DIP {
            drag.active = true;
            let key = drag.key.clone();
            let count = self.tiles.len();
            for (idx, item) in self.tiles.iter().enumerate() {
                let slot = tile(idx, count, area);
                self.motion.entry(item.key.clone()).or_insert_with(|| Motion::at(slot.x, slot.y));
            }
            self.floating = Some(key);
            self.last_step = Some(Instant::now());
            self.animating = crate::ui::hover::animations_on();
        }
        self.update_drag_order(area);
    }

    fn on_press_end(&mut self, let_go: bool, ctx: &mut Ctx) -> bool {
        if self.chat_mode {
            self.drag = None;
            return false;
        }
        let Some(drag) = self.drag.take() else { return false };
        if !drag.active {
            if let_go
                && let Some(area) = self.area
                && tile(drag.index, self.tiles.len(), area).contains(drag.pointer.0, drag.pointer.1)
            {
                self.open_tile(drag.index, ctx);
            }
            return false;
        }
        let animate = crate::ui::hover::animations_on();
        self.floating = Some(drag.key);
        if animate {
            self.last_step.get_or_insert_with(Instant::now);
        } else {
            self.last_step = None;
        }
        self.animating = animate;
        if !let_go {
            self.restore_order(&drag.before);
            return true;
        }
        let shown: Vec<String> = self.tiles.iter().map(|item| item.key.clone()).collect();
        if shown != drag.before {
            let order = reordered(&ctx.cfg.ai.order, &shown);
            let toml = crate::settings::edit::toml_array(&order);
            match crate::settings::edit::save_key("ai", "order", &toml) {
                Ok(_) => {
                    crate::settings::window::reread();
                    ctx.tx.send(AppEvent::ConfigChanged);
                }
                Err(err) => crate::log::debug(&err.to_string()),
            }
        }
        true
    }

    fn draw(&mut self, p: &mut Painter, area: RectF, hits: &mut Vec<HitRegion>) {
        let body = self.draw_mode_bar(p, area, hits);
        if self.chat_mode {
            self.draw_chat(p, body, hits);
            return;
        }
        let area = body;
        if self.area.is_some_and(|prev| !same_area(prev, area)) {
            self.motion.clear();
            self.floating = self.drag.as_ref().filter(|drag| drag.active).map(|drag| drag.key.clone());
        }
        self.area = Some(area);

        let animate = crate::ui::hover::animations_on();
        let now = Instant::now();
        let dt = self.last_step.map_or(0.0, |prev| now.duration_since(prev).as_secs_f32());
        self.step_motion(area, dt, animate);
        self.last_step = self.animating.then_some(now);

        let theme = p.theme.clone();
        let count = self.tiles.len();
        let is_dragging = self.drag.as_ref().is_some_and(|drag| drag.active);
        let floating_key = self.floating.clone();

        if let Some(drag) = self.drag.as_ref().filter(|drag| drag.active) {
            let lift = self.motion.get(&drag.key).map_or(1.0, |state| state.lift.pos).clamp(0.0, 1.0);
            if lift > 0.01 && drag.index < count {
                let slot = tile(drag.index, count, area);
                p.round_rect(slot, RADIUS, Rgba(theme.accent.0, theme.accent.1, theme.accent.2, (16.0 * lift).round() as u8));
                p.round_rect_stroke(slot, RADIUS, 1.25, Rgba(theme.accent.0, theme.accent.1, theme.accent.2, (96.0 * lift).round() as u8));
            }
        }

        let mut floating_draw: Option<(usize, RectF, f32)> = None;
        for idx in 0..count {
            let slot = tile(idx, count, area);
            let key = &self.tiles[idx].key;
            let (rect, lift) = match self.motion.get(key) {
                Some(state) => (RectF { x: state.x.pos, y: state.y.pos, w: slot.w, h: slot.h }, state.lift.pos),
                None => (slot, 0.0),
            };
            if floating_key.as_deref() == Some(key.as_str()) {
                floating_draw = Some((idx, rect, lift));
            } else {
                let item = self.tiles[idx].clone();
                self.draw_tile(p, &theme, &item, rect, lift);
            }
            if !is_dragging {
                hits.push(HitRegion { rect: slot, action: Action::Ai(idx), drag: false });
            }
        }

        if let Some((idx, rect, lift)) = floating_draw {
            let item = self.tiles[idx].clone();
            self.draw_tile(p, &theme, &item, rect, lift);
        }
    }

    fn on_action(&mut self, action: &Action, ctx: &mut Ctx) -> bool {
        match action {
            Action::Ai(index) => {
                self.open_tile(*index, ctx);
                false
            }
            Action::AiTab(chat) => {
                self.chat_mode = *chat;
                self.sync_status(&ctx.cfg);
                self.drag = None;
                self.floating = None;
                if *chat {
                    self.field.focus(ctx.hwnd);
                } else {
                    self.field.release();
                }
                true
            }
            Action::AiFocus => {
                self.field.focus(ctx.hwnd);
                true
            }
            Action::AiSend => {
                self.submit(ctx);
                true
            }
            Action::AiStop => {
                self.cancel_busy();
                true
            }
            Action::AiCopy => {
                if let Some(last) = self.history.iter().rev().find(|m| m.role == "assistant") {
                    crate::tools::ocr::copy_to_clipboard(&last.content);
                    self.copied_until = Some(Instant::now() + std::time::Duration::from_millis(1600));
                }
                true
            }
            Action::AiQuick(id) => {
                let cmd = match id {
                    0 => "ringkas",
                    1 => "perbaiki",
                    2 => "tr:en",
                    3 => "cek pc",
                    4 => "sholat",
                    5 => "pomodoro",
                    6 => "health",
                    _ => return false,
                };
                self.submit_raw(cmd.into(), ctx);
                true
            }
            Action::AiClear => {
                self.history.clear();
                self.busy = false;
                self.busy_since = None;
                self.copied_until = None;
                crate::app::set_pip_thinking(false);
                true
            }
            _ => false,
        }
    }

    fn on_char(&mut self, c: char, ctx: &mut Ctx) -> bool {
        if !self.chat_mode {
            return false;
        }
        match c {
            '\r' | '\n' => self.submit(ctx),
            CTRL_V => {
                if !crate::clipboard::watch::read_text(ctx.hwnd).is_some_and(|t| self.field.paste(&t)) {
                    return false;
                }
            }
            '\u{1b}' if self.field.text.is_empty() => {
                self.field.release();
                ctx.tx.send(AppEvent::CloseIsland);
            }
            _ => self.field.type_char(c),
        }
        true
    }

    fn on_event(&mut self, event: &AppEvent, ctx: &mut Ctx) -> bool {
        let AppEvent::AiReply { seq, answer } = event else { return false };
        if *seq != self.seq {
            return false;
        }
        self.busy = false;
        self.busy_since = None;
        crate::app::set_pip_thinking(false);
        let text = match answer {
            Ok(reply) => {
                self.set_mood(PipMood::Happy, 3200);
                crate::app::trigger_pip_happy(3200);
                let (clean, actions) = super::tools::extract_actions(reply);
                if actions.is_empty() {
                    clean
                } else {
                    let results = execute_tool_actions(&actions, ctx);
                    if clean.is_empty() {
                        results.join("\n")
                    } else {
                        format!("{clean}\n{}", results.join("\n"))
                    }
                }
            }
            Err(err) => {
                self.set_mood(PipMood::Alert, 3200);
                crate::app::trigger_pip_alert(3200);
                format!("AI error: {err}")
            }
        };
        self.history.push(ChatMessage::assistant(text));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: RectF = RectF { x: 0.0, y: 0.0, w: 528.0, h: 202.0 };

    #[test]
    fn every_assistant_has_a_tile_of_its_own_with_room_for_its_name() {
        let mut hits = Vec::new();
        let grid = RectF { x: AREA.x, y: AREA.y + HEADER_H + HEADER_GAP, w: AREA.w, h: AREA.h - HEADER_H - HEADER_GAP };
        crate::ui::painter::shot::take("ai", 528, 202, |p| {
            AiPanel::default().draw(p, AREA, &mut hits);
            let st = TextStyle { size: 11.0, weight: 600, ..TextStyle::default() };
            for link in &super::super::LINKS {
                assert!(p.text_width(link.name, &st) <= tile(0, super::super::LINKS.len(), grid).w, "{}", link.name);
                assert!(link.url.starts_with("https://"));
            }
        });
        let tile_hits: Vec<&HitRegion> = hits.iter().filter(|h| matches!(h.action, Action::Ai(_))).collect();
        assert_eq!(tile_hits.len(), super::super::LINKS.len());
        let last = tile_hits.last().unwrap().rect;
        assert!(last.x + last.w <= AREA.w + 0.01 && last.y + last.h <= AREA.h + 0.01);
    }

    #[test]
    fn dragging_across_slots_reorders_tiles_and_keeps_gap_hysteresis() {
        let count = super::super::LINKS.len();
        let first = tile(0, count, AREA);
        let second = tile(1, count, AREA);
        let gap_x = first.x + first.w + GAP / 2.0;
        let mid_y = first.y + first.h / 2.0;
        assert_eq!(target_slot(gap_x, mid_y, 0, count, AREA), 0);
        assert_eq!(target_slot(second.x + second.w / 2.0, mid_y, 0, count, AREA), 1);

        let second_row = tile(COLUMNS + 2, count, AREA);
        assert_eq!(
            target_slot(second_row.x + second_row.w / 2.0, second_row.y + second_row.h / 2.0, 0, count, AREA),
            COLUMNS + 2
        );
        assert_eq!(target_slot(AREA.w + 40.0, AREA.h + 40.0, 0, count, AREA), count - 1);
        let last_partial = tile(14, 15, AREA);
        assert_eq!(target_slot(last_partial.x + last_partial.w + 50.0, last_partial.y + last_partial.h / 2.0, 0, 15, AREA), 14);
    }

    #[test]
    fn displaced_tiles_glide_smoothly_and_settle_to_rest() {
        let mut panel = AiPanel::default();
        panel.area = Some(AREA);
        let count = panel.tiles.len();
        let first = tile(0, count, AREA);
        let third = tile(2, count, AREA);
        let start = (first.x + first.w / 2.0, first.y + first.h / 2.0);
        let before: Vec<String> = panel.tiles.iter().map(|item| item.key.clone()).collect();

        panel.drag = Some(Drag {
            key: before[0].clone(),
            index: 0,
            before: before.clone(),
            origin: start,
            grab: (first.w / 2.0, first.h / 2.0),
            pointer: start,
            active: false,
        });

        panel.on_press_move(start.0 + 2.0, start.1 + 1.0);
        assert!(!panel.drag.as_ref().unwrap().active);
        assert_eq!(panel.tiles[0].key, before[0]);

        panel.on_press_move(third.x + third.w / 2.0, third.y + third.h / 2.0);
        assert!(panel.drag.as_ref().unwrap().active);
        assert_eq!(panel.tiles[2].key, before[0]);
        assert_eq!(panel.tiles[0].key, before[1]);

        panel.step_motion(AREA, 0.016, true);
        let shifted = panel.motion.get(&before[1]).expect("spring tracked");
        assert!(shifted.x.pos > first.x && shifted.x.pos < tile(1, count, AREA).x);
        let lifted = panel.motion.get(&before[0]).expect("dragged spring tracked");
        assert!(lifted.lift.pos > 0.0 && lifted.lift.pos < 1.0);
        assert!(panel.tick_ms().is_some());

        panel.drag = None;
        for _ in 0..80 {
            panel.step_motion(AREA, 0.016, true);
        }
        assert!(panel.tick_ms().is_none());
        assert!(panel.floating.is_none());
        assert!(panel.motion.is_empty());
    }

    #[test]
    fn cancelling_a_drag_restores_the_previous_order() {
        let mut panel = AiPanel::default();
        panel.area = Some(AREA);
        let count = panel.tiles.len();
        let first = tile(0, count, AREA);
        let second = tile(1, count, AREA);
        let before: Vec<String> = panel.tiles.iter().map(|item| item.key.clone()).collect();
        panel.drag = Some(Drag {
            key: before[0].clone(),
            index: 0,
            before: before.clone(),
            origin: (first.x + first.w / 2.0, first.y + first.h / 2.0),
            grab: (first.w / 2.0, first.h / 2.0),
            pointer: (first.x + first.w / 2.0, first.y + first.h / 2.0),
            active: false,
        });
        panel.on_press_move(second.x + second.w / 2.0, second.y + second.h / 2.0);
        assert_eq!(panel.tiles[1].key, before[0]);
        panel.cancel_drag();
        assert_eq!(panel.tiles.iter().map(|item| item.key.clone()).collect::<Vec<_>>(), before);
    }

    #[test]
    fn thinking_bubble_renders_and_stop_cancels_cleanly() {
        let mut panel = AiPanel::default();
        panel.chat_mode = true;
        panel.history.push(ChatMessage::user("hai"));
        panel.busy = true;
        panel.busy_since = Some(Instant::now());
        panel.provider_label = "Gemini".into();
        assert_eq!(panel.tick_ms(), Some(33));
        let mut hits = Vec::new();
        crate::ui::painter::shot::take("ai-thinking", 528, 202, |p| {
            panel.draw(p, AREA, &mut hits);
        });
        assert!(hits.iter().any(|h| matches!(h.action, Action::AiStop)));
        panel.cancel_busy();
        assert!(!panel.busy);
        assert_eq!(panel.history.last().unwrap().content, "Dibatalkan.");
    }

    #[test]
    fn wrap_lines_preserves_newlines_and_adds_ellipsis() {
        let lines = wrap_lines("Tugas aktif:\n• Bayar kos\n• Rapat DSI", 40, 5);
        assert_eq!(lines, vec!["Tugas aktif:", "• Bayar kos", "• Rapat DSI"]);
        let long = "kata ".repeat(30);
        let cut = wrap_lines(&long, 18, 2);
        assert_eq!(cut.len(), 2);
        assert!(cut[1].ends_with('…'));
    }

    #[test]
    #[ignore = "a picture for the README"]
    fn picture_ai() {
        crate::ui::painter::shot::tab(PanelId::Ai, |p, area, hits| AiPanel::default().draw(p, area, hits));
    }
}
