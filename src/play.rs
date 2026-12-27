//! Ein laufendes Spiel: Steuerung, Geräusche, Anzeigen und Abrechnung.

use crate::audio::{Audio, Cue, Mood};
use crate::save::Progress;
use crate::scene::{self, View};
use crate::sim::{Attack, Event, Input, State, World};
use crate::track::*;
use crate::ui::{CYAN, DIM, GOLD, GREEN, NIGHT, PALE, PINK, RED, Ui, fade};
use macroquad::prelude::*;

pub enum Exit {
    Stay,
    Menu,
    Gear,
    Again,
    Next,
}

pub struct Summary {
    pub won: bool,
    pub fish: i32,
    pub stars: u8,
    pub record: bool,
    /// Schadensbonus für den nächsten Versuch.
    pub spite: f32,
}

pub struct Play {
    pub world: World,
    pub paused: bool,
    pub summary: Option<Summary>,
    pub autopilot: bool,
    goal: f32,
    mouse: Vec2,
    by_mouse: bool,
    pub intro: f32,
    travel: f32,
    /// Weich nachlaufende Anzeigewerte.
    shown_count: f32,
    count_pulse: f32,
    boss_shown: f32,
}

impl Play {
    pub fn new(world: World) -> Play {
        let count = world.count as f32;
        Play {
            world,
            paused: false,
            summary: None,
            autopilot: false,
            goal: 0.0,
            mouse: Vec2::from(mouse_position()),
            by_mouse: false,
            intro: 0.0,
            travel: 0.0,
            shown_count: count,
            count_pulse: 0.0,
            boss_shown: 1.0,
        }
    }

    pub fn mood(&self) -> Mood {
        if self.world.state != State::Run {
            return Mood::Over;
        }
        if self.world.boss.as_ref().is_some_and(|b| b.z - self.world.dist < 45.0) { Mood::Boss } else { Mood::Run }
    }

    fn input(&mut self, dt: f32) -> Input {
        if self.autopilot {
            return self.world.autopilot();
        }
        let mouse = Vec2::from(mouse_position());
        if mouse.distance(self.mouse) > 1.5 {
            self.by_mouse = true;
        }
        self.mouse = mouse;
        let left = is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
        let right = is_key_down(KeyCode::D) || is_key_down(KeyCode::Right);
        if left || right {
            self.by_mouse = false;
        }
        if self.by_mouse {
            // Die Mitte des Bildes entspricht der Straße, nicht der ganzen Bildbreite.
            let across = (mouse.x - screen_width() / 2.0) / screen_height();
            self.goal = (across * 9.5).clamp(-HALF, HALF);
        } else {
            let way = f32::from(right) - f32::from(left);
            self.goal = if way == 0.0 { self.world.x } else { (self.world.x + way * 11.0 * dt.max(0.1)).clamp(-HALF, HALF) };
        }
        Input { goal: self.goal, rage: is_key_pressed(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Right) }
    }

    pub fn advance(&mut self, view: &mut View, audio: &mut Audio, progress: &mut Progress, dt: f32) -> bool {
        if self.paused {
            return false;
        }
        // Kurze Zeitlupe, wenn der Endgegner fällt.
        let slow = if self.world.state == State::Won && self.world.after < 0.55 { 0.35 } else { 1.0 };
        let dt = dt * slow;
        let input = self.input(dt);
        let before = self.world.count;
        self.world.step(&input, dt);
        self.intro += dt;
        self.travel = (self.travel - dt).max(0.0);
        if self.world.count > before {
            self.count_pulse = 1.0;
        }
        self.count_pulse = (self.count_pulse - dt * 3.0).max(0.0);
        self.shown_count += (self.world.count as f32 - self.shown_count) * (1.0 - (-14.0 * dt).exp());
        if let Some(b) = &self.world.boss {
            self.boss_shown += ((b.health / b.full).max(0.0) - self.boss_shown) * (1.0 - (-5.0 * dt).exp());
        } else {
            self.boss_shown = 1.0;
        }
        let now = get_time();
        for event in std::mem::take(&mut self.world.events) {
            if let Event::Travel(_) = event {
                self.travel = 3.0;
            }
            view.show(&self.world, &event);
            sound(audio, &event, now);
        }
        view.update(&self.world, dt);

        let wait = if self.world.state == State::Won { 2.3 } else { 1.5 };
        if self.world.state != State::Run && self.world.after > wait && self.summary.is_none() {
            self.summary = Some(self.settle(progress));
            return true;
        }
        false
    }

    /// Schreibt Fische, Sterne und Bestwerte gut.
    fn settle(&self, progress: &mut Progress) -> Summary {
        let world = &self.world;
        let won = world.state == State::Won;
        let fish = world.reward();
        progress.fish += fish;
        let mut record = false;
        let stars = if won { world.stars() } else { 0 };
        match world.level {
            Some(level) if won => progress.complete(level, stars),
            Some(level) => progress.fail(level),
            None => {
                let far = world.dist as i32;
                let best = &mut progress.records[world.loadout.difficulty as usize];
                record = far > *best;
                *best = far.max(*best);
                progress.best_kills = progress.best_kills.max(world.kills);
            }
        }
        let spite = world.level.map_or(0.0, |l| progress.spite(l));
        Summary { won, fish, stars, record, spite }
    }

    /// Wer abbricht, behält die gesammelten Fische.
    pub fn abandon(&self, progress: &mut Progress) {
        if self.summary.is_none() {
            progress.fish += self.world.fish.round() as i32;
        }
    }

    pub fn draw(&mut self, view: &View, ui: &mut Ui, progress: &Progress) -> Exit {
        self.labels(view, ui);
        let mut exit = Exit::Stay;
        if let Some(summary) = &self.summary {
            exit = self.finale(ui, summary);
        } else {
            self.hud(ui, view.time);
            if self.paused {
                exit = self.pause(ui);
            }
        }
        let _ = progress;
        exit
    }

    /// Texte, die an Stellen der Strecke hängen.
    fn labels(&self, view: &View, ui: &Ui) {
        let w = &self.world;
        let size = vec2(screen_width(), screen_height());
        let spot = |p: Vec3| view.screen(p, w.dist, size).map(|p| ui.from_screen(p));
        for c in &w.crates {
            let far = c.z - w.dist;
            if far > 1.0 && far < 42.0 {
                if let Some(p) = spot(vec3(c.x, 0.85, c.z - 0.75)) {
                    let s = (560.0 / (far + 9.0)).clamp(14.0, 44.0);
                    ui.outlined(&short(c.health), p.x, p.y + s * 0.35, s, PALE);
                }
            }
        }
        for g in w.gates.iter().filter(|g| g.z > w.dist + 1.0 && g.z < w.dist + 40.0) {
            for (i, op) in g.ops.iter().enumerate() {
                let x = if i == 0 { -2.3 } else { 2.3 };
                let number = match op {
                    Op::Add(v) if v.round() >= 0.0 => format!("+{}", v.round() as i32),
                    Op::Add(v) => format!("-{}", -v.round() as i32),
                    Op::Mul(n) => format!("×{n}"),
                    Op::Div(n) => format!("÷{n}"),
                    _ => String::new(),
                };
                if let Some(p) = spot(vec3(x, 1.75, g.z)).filter(|_| !number.is_empty()) {
                    // Über allem Mündungsfeuer gezeichnet, damit die Zahl lesbar bleibt
                    let s = (1500.0 / (g.z - w.dist + 9.0)).clamp(20.0, 110.0) * (1.0 + g.pulse[i] * 0.06);
                    let color = if op.good() { PALE } else { Color::new(1.0, 0.72, 0.68, 1.0) };
                    ui.outlined(&number, p.x, p.y + s * 0.35, s, color);
                }
                let name = match op {
                    Op::Weapon(k) => k.name().to_string(),
                    Op::Drone => "Drohne".into(),
                    Op::Rate => "Feuerrate".into(),
                    Op::Power => "Schaden".into(),
                    Op::Shield(n) => format!("Schild +{n}"),
                    _ => continue,
                };
                if let Some(p) = spot(vec3(x, 0.55, g.z)) {
                    let far = g.z - w.dist;
                    ui.outlined(&name, p.x, p.y, (430.0 / (far + 9.0)).clamp(11.0, 30.0), GOLD);
                }
            }
        }
        if w.count > 0 && w.state == State::Run && self.summary.is_none() {
            let back = w.extent() * 0.4;
            if let Some(p) = spot(vec3(w.x, 1.65, w.dist + back)) {
                let s = 46.0 + self.count_pulse * 18.0;
                let text = format!("{}", self.shown_count.round() as i32);
                let half = ui.width(&text, s) / 2.0 + 26.0;
                ui.rect(Rect::new(p.x - half, p.y - 46.0, half * 2.0, 50.0), fade(NIGHT, 0.6));
                ui.rect(Rect::new(p.x - half, p.y + 2.0, half * 2.0, 3.0), if w.raging > 0.0 { GREEN } else { CYAN });
                ui.outlined(&text, p.x, p.y - 6.0, s, if w.raging > 0.0 { GREEN } else { PALE });
                if w.shield > 0 {
                    ui.outlined(&format!("Schild {}", w.shield), p.x, p.y - 56.0, 22.0, Color::new(0.4, 1.0, 0.85, 1.0));
                }
            }
        }
        for p in &view.popups {
            if let Some(q) = spot(p.pos) {
                let grow = (p.age * 9.0).min(1.0) * (1.0 + 0.25 * (1.0 - (p.age * 5.0).min(1.0)));
                let alpha = ((1.35 - p.age) * 3.0).min(1.0);
                ui.outlined(&p.text, q.x, q.y - 40.0, (p.size * grow).max(6.0), fade(scene::paint(p.color), alpha));
            }
        }
    }

    fn hud(&self, ui: &Ui, time: f32) {
        let w = &self.world;
        let middle = ui.w / 2.0;
        // Fortschritt bis zum Boss
        if let Some(b) = w.boss.as_ref().filter(|b| b.z - w.dist < 40.0) {
            let bar = Rect::new(middle - 330.0, 52.0, 660.0, 22.0);
            ui.centered(&b.kind.name().to_uppercase(), middle, 40.0, 32.0, RED);
            ui.rect(Rect::new(bar.x - 4.0, bar.y - 4.0, bar.w + 8.0, bar.h + 8.0), fade(NIGHT, 0.85));
            ui.rect(Rect::new(bar.x, bar.y, bar.w * self.boss_shown, bar.h), fade(PALE, 0.7));
            ui.rect(Rect::new(bar.x, bar.y, bar.w * (b.health / b.full).clamp(0.0, 1.0), bar.h), RED);
            for i in 1..10 {
                ui.rect(Rect::new(bar.x + bar.w * i as f32 / 10.0 - 1.0, bar.y, 2.0, bar.h), fade(NIGHT, 0.7));
            }
        } else {
            let bar = Rect::new(middle - 260.0, 34.0, 520.0, 12.0);
            let part = match w.level {
                Some(_) => (w.dist / w.length).clamp(0.0, 1.0),
                None => 1.0 - ((w.length - w.dist) / 380.0).clamp(0.0, 1.0),
            };
            ui.rect(Rect::new(bar.x - 3.0, bar.y - 3.0, bar.w + 6.0, bar.h + 6.0), fade(NIGHT, 0.8));
            ui.rect(Rect::new(bar.x, bar.y, bar.w * part, bar.h), CYAN);
            ui.paw(bar.x + bar.w * part, bar.y + 6.0, 26.0, PALE);
            let (sx, sy) = (bar.x + bar.w + 24.0, bar.y + 6.0);
            ui.circle(sx, sy, 15.0, RED);
            for s in [-1.0f32, 1.0] {
                ui.triangle(vec2(sx + s * 14.0, sy - 20.0), vec2(sx + s * 2.0, sy - 12.0), vec2(sx + s * 15.0, sy - 2.0), RED);
                ui.circle(sx + s * 5.5, sy - 2.0, 3.2, NIGHT);
            }
        }
        let title = match w.level {
            Some(l) => format!("Level {}", l + 1),
            None => format!("{} m", w.dist as i32),
        };
        ui.text(&title, 34.0, 50.0, 32.0, PALE);
        ui.text(&format!("{} – {}", w.area.name(), w.loadout.difficulty.name()), 34.0, 78.0, 20.0, DIM);
        ui.right(&format!("{}", w.fish as i32), ui.w - 78.0, 50.0, 32.0, GOLD);
        ui.fish(ui.w - 52.0, 40.0, 24.0, GOLD);
        ui.right(&format!("{} Hunde", w.kills), ui.w - 34.0, 80.0, 20.0, DIM);
        // Waffe
        let y = ui.h - 40.0;
        ui.text(w.weapon.name(), 34.0, y, 26.0, scene::paint(w.weapon.color()));
        let base = w.loadout;
        let extra = format!("Schaden {:.0} %   Tempo {:.0} %", w.power / base.power.max(0.1) * 100.0, w.rate / base.rate.max(0.1) * 100.0);
        ui.text(&extra, 34.0, y + 24.0, 17.0, DIM);
        // Katzenminze
        let bar = Rect::new(middle - 170.0, ui.h - 46.0, 340.0, 20.0);
        let full = w.meter >= 100.0;
        let part = if w.raging > 0.0 { w.raging / (crate::sim::RAGE_TIME * base.catnip) } else { w.meter / 100.0 };
        ui.rect(Rect::new(bar.x - 4.0, bar.y - 4.0, bar.w + 8.0, bar.h + 8.0), fade(NIGHT, 0.82));
        let beat = 0.65 + 0.35 * (time * 9.0).sin();
        ui.rect(Rect::new(bar.x, bar.y, bar.w * part.clamp(0.0, 1.0), bar.h), if full { fade(GREEN, beat) } else { fade(GREEN, 0.8) });
        let text = if w.raging > 0.0 { "KATZENMINZE!" } else if full { "LEERTASTE: KATZENMINZE!" } else { "Katzenminze" };
        ui.centered(text, middle, bar.y - 12.0, if full { 26.0 } else { 18.0 }, if full || w.raging > 0.0 { GREEN } else { DIM });
        // Einstiegshilfe
        if w.level == Some(0) && w.dist < 60.0 {
            let lines = if w.dist < 24.0 { "Maus oder A und D: Rudel lenken" } else { "Schieß auf die Tore, um ihre Zahl zu erhöhen!" };
            ui.outlined(lines, middle, ui.h - 150.0, 34.0, PALE);
        } else if self.intro < 2.4 {
            let a = (self.intro * 4.0).min(1.0) * ((2.4 - self.intro) * 2.5).min(1.0);
            let text = w.level.map_or("ENDLOS".into(), |l| format!("LEVEL {}", l + 1));
            ui.neon(&text, middle - ui.width(&text, 90.0) / 2.0, ui.h * 0.32, 90.0, fade(PINK, a));
        }
    }

    fn pause(&mut self, ui: &mut Ui) -> Exit {
        ui.rect(Rect::new(0.0, 0.0, ui.w, ui.h), fade(NIGHT, 0.6));
        let middle = ui.w / 2.0;
        ui.neon("PAUSE", middle - ui.width("PAUSE", 100.0) / 2.0, 300.0, 100.0, CYAN);
        let r = |i: usize| Rect::new(middle - 190.0, 380.0 + i as f32 * 84.0, 380.0, 62.0);
        if ui.button(r(0), "Weiter", CYAN, true) {
            self.paused = false;
        }
        if ui.button(r(1), "Neu starten", GOLD, true) {
            return Exit::Again;
        }
        if ui.button(r(2), "Zum Menü", PINK, true) {
            return Exit::Menu;
        }
        ui.centered("Gesammelte Fische behältst du.", middle, 660.0, 20.0, DIM);
        Exit::Stay
    }

    fn finale(&self, ui: &mut Ui, s: &Summary) -> Exit {
        let w = &self.world;
        // Links bleibt beim Sieg Platz für das jubelnde Rudel.
        let middle = if s.won { ui.w - 480.0 } else { ui.w / 2.0 };
        ui.rect(Rect::new(0.0, 0.0, ui.w, ui.h), fade(NIGHT, if s.won { 0.15 } else { 0.55 }));
        let (title, color) = if s.won {
            ("SIEG!", GREEN)
        } else if w.level.is_none() {
            (if s.record { "NEUER REKORD!" } else { "LAUF VORBEI" }, PINK)
        } else {
            ("AUF DEN HUND GEKOMMEN", RED)
        };
        let size = if title.len() > 14 { 70.0 } else { 110.0 };
        ui.neon(title, middle - ui.width(title, size) / 2.0, 200.0, size, color);
        let panel = Rect::new(middle - 300.0, 250.0, 600.0, 330.0);
        ui.panel(panel, color);
        let mut y = panel.y + 60.0;
        if s.won {
            for i in 0..3 {
                let on = i < s.stars;
                ui.star(middle + (i as f32 - 1.0) * 110.0, panel.y + 68.0, if i == 1 { 48.0 } else { 40.0 }, if on { GOLD } else { fade(DIM, 0.3) });
            }
            y += 110.0;
        }
        let mut row = |name: &str, value: String, c: Color| {
            ui.text(name, panel.x + 50.0, y, 26.0, DIM);
            ui.right(&value, panel.x + panel.w - 50.0, y, 28.0, c);
            y += 46.0;
        };
        if w.level.is_none() {
            row("Strecke", format!("{} m", w.dist as i32), PALE);
        }
        if s.won {
            row("Katzen im Ziel", format!("{}", w.count), PALE);
        } else {
            row("Größtes Rudel", format!("{}", w.most), PALE);
        }
        row("Hunde verjagt", format!("{}", w.kills), PALE);
        row("Fische", format!("+{}", s.fish), GOLD);
        if !s.won && w.level.is_some() {
            row("Trotzbonus", format!("+{:.0} % Schaden", s.spite * 100.0), GREEN);
            row("Tipp", "Ausrüstung verbessern!".into(), CYAN);
        }
        let last = w.level == Some(LEVELS - 1);
        if s.won && last {
            ui.centered("Baron Knochen ist besiegt. Alle Welten gehören wieder den Katzen!", middle, 624.0, 28.0, GOLD);
        }
        let r = |i: usize| Rect::new(middle - 420.0 + i as f32 * 285.0, 650.0, 260.0, 66.0);
        if s.won && !last {
            if ui.button(r(0), "Weiter", GREEN, true) {
                return Exit::Next;
            }
        } else if ui.button(r(0), "Nochmal", GREEN, true) {
            return Exit::Again;
        }
        if ui.button(r(1), "Ausrüstung", GOLD, true) {
            return Exit::Gear;
        }
        if ui.button(r(2), "Menü", PINK, true) {
            return Exit::Menu;
        }
        Exit::Stay
    }
}

fn short(v: f32) -> String {
    let v = v.max(1.0);
    if v >= 10_000.0 { format!("{:.0}k", v / 1000.0) } else { format!("{v:.0}") }
}

fn sound(audio: &mut Audio, event: &Event, now: f64) {
    let cue = match event {
        Event::Shot { drone: true, .. } => return,
        Event::Shot { weapon, .. } => match weapon {
            Weapon::Yarn => Cue::Yarn,
            Weapon::Bones => Cue::Bones,
            Weapon::Laser => Cue::Laser,
            Weapon::Rocket => Cue::Rocket,
            Weapon::Storm => Cue::Storm,
        },
        Event::Hit { .. } | Event::CrateHit { .. } => Cue::Hit,
        Event::Blast { .. } => Cue::Blast,
        Event::Slam { .. } => Cue::Slam,
        Event::Kill { breed: Breed::Bulldog, .. } => Cue::Blast,
        Event::Kill { .. } => Cue::Yelp,
        Event::Bite { .. } => Cue::Bark,
        Event::CatLost { .. } => Cue::Hiss,
        Event::ShieldHit { .. } => Cue::Shield,
        Event::Gate { op, .. } if !op.good() => Cue::Bad,
        Event::Gate { op: Op::Add(_) | Op::Mul(_), .. } => {
            audio.play(Cue::Meow, now);
            Cue::Good
        }
        Event::Gate { .. } => Cue::Power,
        Event::CrateOpen { prize, .. } => {
            if prize.is_some() {
                audio.play(Cue::Power, now);
            }
            Cue::Break
        }
        Event::Fish { .. } => Cue::Fish,
        Event::Rage => Cue::Rage,
        Event::BossSeen(kind) => {
            audio.play(Cue::Growl(*kind), now);
            Cue::Roar
        }
        Event::BossAct { kind, attack } => {
            audio.play(Cue::Growl(*kind), now);
            match attack {
                Attack::Charge => Cue::Charge,
                Attack::Pack => Cue::Howl,
                Attack::Throw => Cue::Throw,
                Attack::Beams => Cue::Beam,
                Attack::Wave => Cue::Wave,
                Attack::Roll => Cue::Roll,
                Attack::Vanish => Cue::Vanish,
            }
        }
        Event::BossDown { .. } => {
            audio.play(Cue::Win, now);
            Cue::Blast
        }
        Event::Travel(_) => Cue::Power,
        Event::Lost => Cue::Lose,
        Event::Bolt { .. } | Event::GateHit { .. } => return,
    };
    audio.play(cue, now);
}
