//! The opening: Ytunes' icon in the middle of the window on a liquid-glass drop that
//! settles with a spring, catches a sweep of light and then lifts away, revealing the app.
//! Drawn over everything for its first couple of seconds on screen; Animation speed Off
//! skips it, and a faster speed shortens it. `YTM_NO_SPLASH` turns it off (screenshots).

use std::sync::atomic::{AtomicU64, Ordering};

use egui::{Color32, Mesh, Pos2, Rect, Sense, Shape, Stroke, Vec2, pos2, vec2};

use crate::theme;

const ICON: &[u8] = include_bytes!("../../assets/icon/splash.png");

/// When the splash started (the first frame drawn), as f64 bits; 0 before that.
static START: AtomicU64 = AtomicU64::new(0);

/// Its written length in seconds: in, a moment held, out.
const TOTAL: f64 = 1.9;
const OUT_AT: f64 = 1.25;

/// A spring settling on 1 from 0: overshoots a little, then rests.
fn spring(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (-6.0 * t).exp() * (9.0 * t).cos()
}

fn ease_in(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t
}

/// How far through the splash `now` is, from 0, or None once it's over.
fn progress(now: f64) -> Option<f64> {
    if theme::anim_off() || std::env::var_os("YTM_NO_SPLASH").is_some() {
        return None;
    }
    let start = match START.load(Ordering::Relaxed) {
        0 => {
            START.store(now.max(f64::MIN_POSITIVE).to_bits(), Ordering::Relaxed);
            now
        }
        bits => f64::from_bits(bits),
    };
    let t = (now - start) * f64::from(theme::anim_speed());
    (t < TOTAL).then_some(t)
}

/// Draw the splash over the window this frame, if it's still running.
pub fn show(ctx: &egui::Context, now: f64, base: Color32, accent: Color32) {
    let Some(t) = progress(now) else { return };
    ctx.request_repaint();
    let t = t as f32;
    let screen = ctx.content_rect();
    let out = ((t - OUT_AT as f32) / (TOTAL - OUT_AT) as f32).clamp(0.0, 1.0);
    let veil = 1.0 - theme::ease_out(out);

    egui::Area::new(egui::Id::unique("ytunes-splash")).order(egui::Order::Debug).fixed_pos(screen.min).interactable(true).show(ctx, |ui| {
        // Holds the clicks while it's up, so nothing underneath is pressed blind.
        ui.allocate_rect(screen, Sense::click_and_drag());
        let p = ui.painter();
        p.rect_filled(screen, 0.0, theme::with_alpha(base, veil));

        let c = screen.center();
        let size = (screen.width().min(screen.height()) * 0.22).clamp(96.0, 168.0);

        // Coloured light pooling behind the glass.
        let glow = theme::ease_out(t / 0.8) * veil;
        soft_disc(p, c + vec2(-size * 0.35, -size * 0.2), size * 1.25, theme::with_alpha(accent, 0.22 * glow));
        soft_disc(p, c + vec2(size * 0.45, size * 0.3), size * 1.1, theme::with_alpha(Color32::from_rgb(34, 211, 238), 0.16 * glow));

        // The glass drop: swells in on a spring, then rises and thins away.
        let grow = spring(t / 0.9);
        let lift = 1.0 + 0.18 * ease_in(out);
        let r = size * 0.92 * (0.55 + 0.45 * grow) * lift;
        let a = (t / 0.25).clamp(0.0, 1.0) * veil;
        glass_drop(p, c, r, a);

        // A ripple of the glass's edge going out as it lands.
        let rip = ((t - 0.15) / 0.9).clamp(0.0, 1.0);
        if rip > 0.0 && rip < 1.0 {
            let rr = r * (1.0 + 0.9 * theme::ease_out(rip));
            p.circle_stroke(c, rr, Stroke::new(1.5, theme::with_alpha(Color32::WHITE, 0.35 * (1.0 - rip) * veil)));
        }

        // The icon, settling on the same spring, a beat behind the glass.
        let s = spring((t - 0.08) / 0.85) * lift;
        let ia = ((t - 0.05) / 0.3).clamp(0.0, 1.0) * veil;
        if s > 0.01 && ia > 0.0 {
            let rect = Rect::from_center_size(c - vec2(0.0, 6.0 * ease_in(out) * size / 100.0), Vec2::splat(size * s));
            egui::Image::from_bytes("bytes://ytunes-splash.png", ICON).tint(theme::with_alpha(Color32::WHITE, ia)).paint_at(ui, rect);
            // A sweep of light across its face.
            let sweep = (t - 0.45) / 0.6;
            if (0.0..1.0).contains(&sweep) {
                light_sweep(ui.painter(), rect, sweep, ia);
            }
        }

        // The name underneath, fading up after the icon.
        let ta = ((t - 0.45) / 0.35).clamp(0.0, 1.0) * veil;
        if ta > 0.0 {
            let y = c.y + size * 0.5 + 34.0 + 8.0 * (1.0 - theme::ease_out(ta));
            p.text(pos2(c.x, y), egui::Align2::CENTER_CENTER, "Ytunes", theme::bold(26.0), theme::with_alpha(Color32::WHITE, ta));
        }
    });
}

/// A soft round light: rings of falling alpha, wide enough to read as blurred.
fn soft_disc(p: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    const STEPS: usize = 32;
    for i in 0..STEPS {
        let f = 1.0 - i as f32 / STEPS as f32;
        p.circle_filled(c, r * f, theme::with_alpha(color, 1.0 / STEPS as f32 * 1.7));
    }
}

/// A clear glass disc: a faint body, a darker lower edge, a bright rim at the top left and
/// a highlight arc, the way liquid glass catches light.
fn glass_drop(p: &egui::Painter, c: Pos2, r: f32, a: f32) {
    if a <= 0.0 || r <= 1.0 {
        return;
    }
    let w = |x: f32| theme::with_alpha(Color32::WHITE, x * a);
    p.circle_filled(c + vec2(0.0, r * 0.08), r, theme::with_alpha(Color32::BLACK, 0.18 * a));
    p.circle_filled(c, r, w(0.07));
    // Brighter towards the top: a few stacked discs, each nudged up.
    for i in 1..=5 {
        let f = i as f32 / 5.0;
        p.circle_filled(c - vec2(0.0, r * 0.12 * f), r * (1.0 - 0.14 * f), w(0.018));
    }
    p.circle_stroke(c, r, Stroke::new(1.2, w(0.45)));
    p.circle_stroke(c, r - 3.0, Stroke::new(1.0, w(0.12)));
    arc(p, c, r - 6.0, 200f32.to_radians(), 265f32.to_radians(), Stroke::new(3.0, w(0.75)));
    arc(p, c, r - 6.0, 20f32.to_radians(), 55f32.to_radians(), Stroke::new(2.0, w(0.35)));
}

fn arc(p: &egui::Painter, c: Pos2, r: f32, from: f32, to: f32, stroke: Stroke) {
    let n = 24;
    let pts: Vec<Pos2> = (0..=n).map(|i| {
        let a = from + (to - from) * i as f32 / n as f32;
        c + vec2(a.cos(), a.sin()) * r
    }).collect();
    p.add(Shape::line(pts, stroke));
}

/// A slanted band of light crossing `rect` from left to right as `t` goes 0 to 1, kept off
/// the icon's rounded corners.
fn light_sweep(p: &egui::Painter, rect: Rect, t: f32, a: f32) {
    let inner = rect.shrink(rect.width() * 0.16);
    let p = p.with_clip_rect(inner);
    let w = rect.width() * 0.28;
    let x = inner.left() - w + (inner.width() + 2.0 * w) * theme::ease_out(t);
    let slant = rect.height() * 0.35;
    let (top, bottom) = (rect.top(), rect.bottom());
    let peak = theme::with_alpha(Color32::WHITE, 0.32 * a * (1.0 - (2.0 * t - 1.0).abs()).max(0.0));
    let clear = Color32::TRANSPARENT;
    let mut m = Mesh::default();
    // Three columns: clear, bright, clear.
    for (i, (dx, col)) in [(0.0, clear), (w * 0.5, peak), (w, clear)].into_iter().enumerate() {
        m.colored_vertex(pos2(x + dx + slant, top), col);
        m.colored_vertex(pos2(x + dx, bottom), col);
        if i > 0 {
            let b = (i as u32) * 2;
            m.add_triangle(b - 2, b - 1, b);
            m.add_triangle(b - 1, b, b + 1);
        }
    }
    p.add(Shape::mesh(m));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spring_lands_on_one() {
        assert_eq!(spring(0.0), 0.0);
        assert!((spring(1.0) - 1.0).abs() < 0.01);
        assert!((0..=100).map(|i| spring(i as f32 / 100.0)).fold(0.0f32, f32::max) > 1.0, "it overshoots");
    }

    #[test]
    fn the_icon_is_a_png() {
        assert_eq!(&ICON[1..4], b"PNG");
    }
}
