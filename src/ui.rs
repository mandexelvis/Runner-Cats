//! Schrift, Knöpfe und Anzeigen. Alle Maße beziehen sich auf 900 Zeilen.

use macroquad::prelude::*;

pub const PALE: Color = Color::new(0.93, 0.96, 1.0, 1.0);
pub const DIM: Color = Color::new(0.6, 0.65, 0.78, 1.0);
pub const PINK: Color = Color::new(1.0, 0.24, 0.62, 1.0);
pub const CYAN: Color = Color::new(0.2, 0.86, 1.0, 1.0);
pub const GOLD: Color = Color::new(1.0, 0.74, 0.22, 1.0);
pub const RED: Color = Color::new(1.0, 0.24, 0.2, 1.0);
pub const GREEN: Color = Color::new(0.4, 1.0, 0.5, 1.0);
pub const NIGHT: Color = Color::new(0.035, 0.035, 0.075, 1.0);

pub fn fade(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

/// Schriftgrößen in Bildpunkten, die im Speicher liegen; alles dazwischen wird skaliert.
/// Jede weitere Größe müsste macroquad mitten im Spiel nachtragen und dafür das ganze
/// Schriftbild neu zur Grafikkarte schicken, was jedes Mal 10 bis 300 ms kostet.
const SIZES: [u16; 17] = [12, 14, 16, 18, 20, 22, 24, 28, 32, 38, 46, 56, 68, 84, 104, 128, 160];
/// Darüber kommen nur Überschriften und Zahlen vor.
const LARGE: u16 = 60;
const CAPITALS: &str = " !+-÷×%0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÜ";
const LETTERS: &str = "abcdefghijklmnopqrstuvwxyzäöüß.,:;?()'\"/–„“·";

/// Vorrätige Größe und der Faktor bis zur gewünschten.
fn stocked(size: f32) -> (u16, f32) {
    let size = size.max(4.0);
    let step = SIZES.into_iter().find(|s| *s as f32 >= size - 0.5).unwrap_or(SIZES[SIZES.len() - 1]);
    (step, size / step as f32)
}

pub struct Ui {
    font: Font,
    /// Breite und Höhe in Anzeigeeinheiten.
    pub w: f32,
    pub h: f32,
    unit: f32,
    mouse: Vec2,
    click: bool,
    /// Tastaturauswahl unter den Knöpfen des Bildes.
    focus: usize,
    count: usize,
    moved: bool,
    enter: bool,
    pub clicked: bool,
}

impl Ui {
    pub fn new() -> Ui {
        let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/RussoOne-Regular.ttf")).expect("eingebettete Schrift");
        font.set_filter(FilterMode::Linear);
        // Große Zeichen zuerst, dann füllen die kleinen den Platz besser.
        for size in SIZES.into_iter().rev() {
            let letters = if size > LARGE { "" } else { LETTERS };
            font.populate_font_cache(&CAPITALS.chars().chain(letters.chars()).collect::<Vec<_>>(), size);
        }
        Ui { font, w: 1600.0, h: 900.0, unit: 1.0, mouse: Vec2::ZERO, click: false, focus: 0, count: 0, moved: false, enter: false, clicked: false }
    }

    pub fn begin(&mut self) {
        self.unit = (screen_height() / 900.0).min(screen_width() / 1200.0).max(0.2);
        (self.w, self.h) = (screen_width() / self.unit, screen_height() / self.unit);
        let mouse = Vec2::from(mouse_position()) / self.unit;
        if mouse.distance(self.mouse) > 1.0 {
            self.moved = false;
        }
        self.mouse = mouse;
        self.click = is_mouse_button_pressed(MouseButton::Left);
        self.enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        let n = self.count.max(1);
        let next = is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::Tab);
        let back = is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Left);
        if next || back {
            self.focus = if !self.moved { self.focus.min(n - 1) } else if next { (self.focus + 1) % n } else { (self.focus + n - 1) % n };
            self.moved = true;
        }
        self.count = 0;
        self.clicked = false;
    }

    /// Nach einem Seitenwechsel wieder oben anfangen.
    pub fn rewind(&mut self) {
        self.focus = 0;
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        let (step, scale) = stocked(size * self.unit);
        measure_text(text, Some(&self.font), step, scale).width / self.unit
    }

    fn raw(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        let u = self.unit;
        let (font_size, font_scale) = stocked(size * u);
        let params = TextParams { font: Some(&self.font), font_size, font_scale, color, ..Default::default() };
        draw_text_ex(text, x * u, y * u, params);
    }

    pub fn text(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        let drop = (size * 0.07).max(1.5);
        self.raw(text, x + drop * 0.6, y + drop, size, Color::new(0.0, 0.0, 0.02, 0.75 * color.a));
        self.raw(text, x, y, size, color);
    }

    pub fn centered(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        self.text(text, x - self.width(text, size) / 2.0, y, size, color);
    }

    pub fn right(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        self.text(text, x - self.width(text, size), y, size, color);
    }

    /// Schrift mit dunklem Rand, für Zahlen mitten im Getümmel.
    pub fn outlined(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        let x = x - self.width(text, size) / 2.0;
        let o = (size * 0.06).max(1.5);
        let dark = Color::new(0.01, 0.01, 0.04, color.a * color.a * 0.9);
        for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o * 1.4), (-o, -o), (o, o), (o, -o), (-o, o)] {
            self.raw(text, x + dx, y + dy, size, dark);
        }
        self.raw(text, x, y, size, color);
    }

    /// Leuchtende Überschrift.
    pub fn neon(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        for (r, a) in [(0.1, 0.05), (0.06, 0.09), (0.03, 0.16)] {
            for i in 0..12 {
                let d = Vec2::from_angle(i as f32 / 12.0 * std::f32::consts::TAU) * size * r;
                self.raw(text, x + d.x, y + d.y, size, fade(color, a));
            }
        }
        self.raw(text, x + size * 0.03, y + size * 0.05, size, Color::new(0.0, 0.0, 0.0, 0.8));
        let light = Color::new(color.r * 0.35 + 0.65, color.g * 0.35 + 0.65, color.b * 0.35 + 0.65, color.a);
        self.raw(text, x, y, size, light);
    }

    pub fn rect(&self, r: Rect, color: Color) {
        let u = self.unit;
        draw_rectangle(r.x * u, r.y * u, r.w * u, r.h * u, color);
    }

    pub fn frame(&self, r: Rect, thick: f32, color: Color) {
        let u = self.unit;
        draw_rectangle_lines(r.x * u, r.y * u, r.w * u, r.h * u, thick * 2.0 * u, color);
    }

    pub fn circle(&self, x: f32, y: f32, r: f32, color: Color) {
        let u = self.unit;
        draw_circle(x * u, y * u, r * u, color);
    }

    pub fn line(&self, a: Vec2, b: Vec2, thick: f32, color: Color) {
        let u = self.unit;
        draw_line(a.x * u, a.y * u, b.x * u, b.y * u, thick * u, color);
    }

    pub fn triangle(&self, a: Vec2, b: Vec2, c: Vec2, color: Color) {
        let u = self.unit;
        draw_triangle(a * u, b * u, c * u, color);
    }

    pub fn panel(&self, r: Rect, edge: Color) {
        self.rect(r, fade(NIGHT, 0.86));
        self.frame(r, 1.5, fade(edge, 0.55));
        self.rect(Rect::new(r.x, r.y, r.w, 4.0), edge);
    }

    /// Schräger Knopf; liefert `true` beim Anklicken.
    pub fn button(&mut self, r: Rect, label: &str, color: Color, on: bool) -> bool {
        let (hot, hit) = self.area(r, on);
        let slant = r.h * 0.22;
        let u = self.unit;
        let shape = |grow: f32, c: Color| {
            let (a, b) = (vec2(r.x + slant - grow, r.y - grow), vec2(r.x + r.w + slant + grow, r.y - grow));
            let (d, e) = (vec2(r.x - slant - grow, r.y + r.h + grow), vec2(r.x + r.w - slant + grow, r.y + r.h + grow));
            draw_triangle(a * u, b * u, d * u, c);
            draw_triangle(b * u, e * u, d * u, c);
        };
        if hot {
            shape(8.0, fade(color, 0.16));
            shape(4.0, fade(color, 0.3));
        }
        shape(0.0, fade(NIGHT, 0.92));
        let fill = if !on { fade(DIM, 0.12) } else if hot { fade(color, 0.92) } else { fade(color, 0.3) };
        shape(-2.5, fill);
        let ink = if !on { fade(DIM, 0.55) } else if hot { NIGHT } else { PALE };
        let size = (r.h * 0.46).min((r.w - 24.0) / self.width(label, 100.0).max(1.0) * 100.0);
        let x = r.x + (r.w - self.width(label, size)) / 2.0;
        if hot {
            self.raw(label, x, r.y + r.h * 0.5 + size * 0.36, size, ink);
        } else {
            self.text(label, x, r.y + r.h * 0.5 + size * 0.36, size, ink);
        }
        hit
    }

    /// Bedienbare Fläche ohne eigenes Aussehen: (hervorgehoben, ausgelöst).
    pub fn area(&mut self, r: Rect, on: bool) -> (bool, bool) {
        if !on {
            return (false, false);
        }
        let id = self.count;
        self.count += 1;
        let over = r.contains(self.mouse);
        if over && !self.moved {
            self.focus = id;
        }
        let hot = if self.moved { self.focus == id } else { over };
        let hit = (over && self.click) || (hot && self.enter);
        self.clicked |= hit;
        (hot, hit)
    }

    /// Regler von 0 bis 1; liefert `true` bei Änderung.
    pub fn slider(&mut self, r: Rect, label: &str, value: &mut f32) -> bool {
        self.text(label, r.x, r.y + 24.0, 24.0, PALE);
        let bar = Rect::new(r.x + r.w * 0.45, r.y + 10.0, r.w * 0.55, 14.0);
        self.rect(bar, fade(DIM, 0.3));
        self.rect(Rect::new(bar.x, bar.y, bar.w * *value, bar.h), CYAN);
        self.circle(bar.x + bar.w * *value, bar.y + 7.0, 12.0, PALE);
        let grip = Rect::new(bar.x - 12.0, bar.y - 12.0, bar.w + 24.0, bar.h + 24.0);
        if is_mouse_button_down(MouseButton::Left) && grip.contains(self.mouse) {
            let new = ((self.mouse.x - bar.x) / bar.w).clamp(0.0, 1.0);
            let changed = (new - *value).abs() > 0.001;
            *value = new;
            return changed;
        }
        false
    }

    pub fn toggle(&mut self, r: Rect, label: &str, value: &mut bool) -> bool {
        let (hot, hit) = self.area(r, true);
        self.text(label, r.x, r.y + 27.0, 24.0, if hot { CYAN } else { PALE });
        let bar = Rect::new(r.x + r.w - 64.0, r.y + 5.0, 64.0, 28.0);
        self.rect(bar, if *value { fade(CYAN, 0.75) } else { fade(DIM, 0.3) });
        self.rect(Rect::new(bar.x + if *value { 36.0 } else { 3.0 }, bar.y + 3.0, 25.0, 22.0), PALE);
        if hit {
            *value = !*value;
        }
        hit
    }

    pub fn paw(&self, x: f32, y: f32, s: f32, color: Color) {
        self.circle(x, y + s * 0.25, s * 0.42, color);
        for (dx, dy) in [(-0.5, -0.12), (-0.18, -0.42), (0.18, -0.42), (0.5, -0.12)] {
            self.circle(x + dx * s, y + dy * s, s * 0.18, color);
        }
    }

    pub fn fish(&self, x: f32, y: f32, s: f32, color: Color) {
        let u = self.unit;
        draw_ellipse(x * u, y * u, s * 0.62 * u, s * 0.36 * u, 0.0, color);
        self.triangle(vec2(x + s * 0.45, y), vec2(x + s, y - s * 0.4), vec2(x + s, y + s * 0.4), color);
        self.circle(x - s * 0.32, y - s * 0.08, s * 0.08, NIGHT);
    }

    pub fn star(&self, x: f32, y: f32, s: f32, color: Color) {
        let p = |i: i32| {
            let r = if i % 2 == 0 { s } else { s * 0.45 };
            let a = i as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
            vec2(x + a.cos() * r, y + a.sin() * r)
        };
        for i in 0..10 {
            self.triangle(vec2(x, y), p(i), p(i + 1), color);
        }
    }

    /// Umrechnung von Bildpunkten in Anzeigeeinheiten.
    pub fn from_screen(&self, p: Vec2) -> Vec2 {
        p / self.unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fehlt ein Zeichen im Vorrat, hängt das Spiel beim ersten Auftauchen.
    #[test]
    fn all_visible_letters_are_stocked() {
        use crate::track::{Area, BossKind};
        let known = |c: char| CAPITALS.contains(c) || LETTERS.contains(c);
        let names = Area::ALL.iter().flat_map(|a| [a.name(), a.boss().name()]).chain([BossKind::Alpha.name()]);
        let sources = [include_str!("main.rs"), include_str!("play.rs"), include_str!("scene.rs"), include_str!("difficulty.rs"), include_str!("save.rs")];
        // Umlaute und Sonderzeichen in Zeichenketten stehen stellvertretend für die Texte des Spiels.
        let special = sources.iter().flat_map(|s| s.lines()).filter(|l| !l.trim_start().starts_with("//")).flat_map(|l| l.chars()).filter(|c| !c.is_ascii());
        for c in names.flat_map(|n| n.chars()).chain(special) {
            assert!(known(c), "{c} fehlt");
        }
    }

    #[test]
    fn stocked_sizes_scale_to_the_wanted_one() {
        for size in [4.0, 12.0, 17.3, 33.0, 101.0, 160.0, 240.0] {
            let (step, scale) = stocked(size);
            assert!((step as f32 * scale - size).abs() < 0.01);
            assert!(size > 160.0 || scale <= 1.05, "{size} wird vergrößert");
        }
    }
}
