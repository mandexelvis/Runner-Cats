//! Runner Cats: Ein Katzenrudel rennt, schießt und wächst durch Tore.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod difficulty;
mod fx;
mod gfx;
mod glyphs;
mod mesh;
mod models;
mod music;
mod neon;
mod outfits;
mod play;
mod save;
mod scene;
mod scenery;
mod sculpt;
mod shaders;
mod shots;
mod sim;
mod synth;
#[cfg(test)]
mod tests;
mod track;
mod ui;
mod util;
mod worlds;

use audio::{Audio, Cue, Mood};
use difficulty::Difficulty;
use macroquad::prelude::*;
use play::{Exit, Play};
use save::{Progress, Settings, Upgrade};
use sim::{Loadout, State, World};
use track::{Area, LEVELS};
use ui::{CYAN, DIM, GOLD, GREEN, NIGHT, PALE, PINK, RED, Ui, fade};

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Title,
    Levels,
    Gear,
    Settings,
    Help,
}

pub enum Mode {
    /// Im Hintergrund läuft ein Vorführlauf.
    Menu(Page, Box<World>),
    Play(Box<Play>),
}

pub struct Game {
    pub settings: Settings,
    pub progress: Progress,
    pub view: scene::View,
    pub ui: Ui,
    pub audio: Audio,
    pub mode: Mode,
    /// Bei Bildprüfungen bleibt der Spielstand unberührt.
    pub persist: bool,
    quit: bool,
}

fn conf() -> Conf {
    Conf {
        window_title: "Runner Cats".into(),
        window_width: 1440,
        window_height: 810,
        high_dpi: true,
        fullscreen: std::env::args().len() < 2 && save::load_settings().fullscreen,
        ..Default::default()
    }
}

fn endless_area() -> Area {
    track::endless_start(miniquad::date::now())
}

fn demo() -> Box<World> {
    let seed = (miniquad::date::now() * 10.0) as u64;
    let loadout = Loadout { cats: 26, power: 1.6, rate: 1.1, ..Loadout::basic() };
    Box::new(World::endless(endless_area(), loadout, seed))
}

impl Game {
    fn new(settings: Settings, progress: Progress, persist: bool) -> Game {
        Game { settings, progress, view: scene::View::new(), ui: Ui::new(), audio: Audio::new(), mode: Mode::Menu(Page::Title, demo()), persist, quit: false }
    }

    fn store(&self) {
        if self.persist {
            save::store_progress(&self.progress);
            save::store_settings(&self.settings);
        }
    }

    pub fn start(&mut self, level: Option<usize>) {
        let seed = (miniquad::date::now() * 1000.0) as u64;
        self.view.reset();
        let loadout = self.progress.loadout(level);
        let world = if level.is_some() { World::new(level, loadout, seed) } else { World::endless(endless_area(), loadout, seed) };
        self.mode = Mode::Play(Box::new(Play::new(world)));
        self.ui.rewind();
    }

    fn menu(&mut self, page: Page) {
        self.view.reset();
        self.mode = Mode::Menu(page, demo());
        self.ui.rewind();
    }

    pub async fn frame(&mut self, dt: f32) {
        self.view.renderer.shadows = self.settings.shadows;
        self.view.renderer.reflections = self.settings.reflections;
        self.view.shaking = self.settings.shake;
        self.audio.music_volume = self.settings.music;
        self.audio.sound_volume = self.settings.sound;
        if is_key_pressed(KeyCode::F11) {
            self.settings.fullscreen = !self.settings.fullscreen;
            set_fullscreen(self.settings.fullscreen);
        }
        self.ui.begin();
        let area = match &self.mode {
            Mode::Menu(_, world) => world.area,
            Mode::Play(play) => play.world.area,
        };
        let mood = match &mut self.mode {
            Mode::Menu(..) => {
                self.menu_frame(dt);
                Mood::Menu
            }
            Mode::Play(play) => {
                if is_key_pressed(KeyCode::Escape) && play.summary.is_none() {
                    play.paused = !play.paused;
                }
                let settled = play.advance(&mut self.view, &mut self.audio, &mut self.progress, dt);
                self.view.draw(&play.world);
                let exit = play.draw(&self.view, &mut self.ui, &self.progress);
                let mood = play.mood();
                let level = play.world.level;
                if matches!(exit, Exit::Menu | Exit::Again | Exit::Gear) {
                    play.abandon(&mut self.progress);
                }
                if settled || !matches!(exit, Exit::Stay) {
                    self.store();
                }
                match exit {
                    Exit::Stay => {}
                    Exit::Menu => self.menu(if level.is_some() { Page::Levels } else { Page::Title }),
                    Exit::Gear => self.menu(Page::Gear),
                    Exit::Again => self.start(level),
                    Exit::Next => self.start(level.map(|l| (l + 1).min(LEVELS - 1))),
                }
                mood
            }
        };
        if self.ui.clicked {
            self.audio.play(Cue::Click, get_time());
        }
        self.audio.update(area, mood, dt).await;
        // Die nächste Endloswelt gleich zu Beginn der jetzigen laden: Das Laden stockt kurz,
        // und am Anfang einer Welt stört das nicht.
        if matches!(&self.mode, Mode::Play(play) if play.world.level.is_none()) {
            self.audio.prepare(area.ahead(1));
        }
    }

    fn menu_frame(&mut self, dt: f32) {
        let Mode::Menu(page, world) = &mut self.mode else { return };
        let input = world.autopilot();
        world.step(&input, dt);
        for event in std::mem::take(&mut world.events) {
            self.view.show(world, &event);
        }
        // Aufsteigende Texte gehören zum Spiel, nicht hinter das Menü.
        self.view.popups.clear();
        if world.state == State::Lost && world.after > 1.5 {
            *world = demo();
        }
        self.view.update(world, dt);
        self.view.draw(world);
        let mut page = *page;
        let before = page;
        if is_key_pressed(KeyCode::Escape) {
            page = Page::Title;
        }
        let mut start = None;
        let (w, h) = (self.ui.w, self.ui.h);
        self.ui.rect(Rect::new(0.0, 0.0, w, h), fade(NIGHT, if page == Page::Title { 0.28 } else { 0.66 }));
        match page {
            Page::Title => {
                let ui = &mut self.ui;
                ui.neon("RUNNER", 90.0, 190.0, 138.0, PINK);
                ui.neon("CATS", 90.0, 312.0, 138.0, CYAN);
                ui.paw(90.0 + ui.width("CATS", 138.0) + 74.0, 268.0, 84.0, PALE);
                ui.text("Ein Rudel. Eine Straße. Viel zu viele Hunde.", 96.0, 362.0, 25.0, PALE);
                let open = self.progress.open_level();
                let first = self.progress.stars_of(0) == 0;
                let play = if first { "Spielen".to_string() } else { format!("Level {} spielen", open + 1) };
                let entries = [(play.as_str(), GREEN), ("Levelauswahl", CYAN), ("Endlos", PINK), ("Ausrüstung", GOLD), ("Einstellungen", CYAN), ("Hilfe", CYAN), ("Beenden", RED)];
                for (i, (text, color)) in entries.into_iter().enumerate() {
                    let r = if i == 0 { Rect::new(104.0, 398.0, 400.0, 72.0) } else { Rect::new(104.0 - i as f32 * 3.0, 426.0 + i as f32 * 62.0, 330.0, 50.0) };
                    if ui.button(r, text, color, true) {
                        match i {
                            0 => start = Some(Some(open)),
                            1 => page = Page::Levels,
                            2 => start = Some(None),
                            3 => page = Page::Gear,
                            4 => page = Page::Settings,
                            5 => page = Page::Help,
                            _ => self.quit = true,
                        }
                    }
                }
                self.purse();
                let best = *self.progress.record();
                if best > 0 {
                    let text = format!("Endlos-Rekord ({}) {best} m", self.progress.difficulty.name());
                    self.ui.right(&text, w - 40.0, 88.0, 22.0, DIM);
                }
                self.ui.text("Schwierigkeit", w - 640.0, h - 128.0, 24.0, PALE);
                self.difficulties(w - 640.0, h - 112.0);
            }
            Page::Levels => {
                self.heading("LEVELAUSWAHL", CYAN);
                for (a, area) in Area::ALL.into_iter().enumerate() {
                    // Zwei Spalten, von oben nach unten gefüllt
                    let y = 166.0 + (a % 7) as f32 * 86.0;
                    let left = w / 2.0 - 588.0 + (a / 7) as f32 * 594.0;
                    let color = [PINK, CYAN, GOLD, RED, GREEN][a % 5];
                    let ui = &mut self.ui;
                    ui.panel(Rect::new(left, y, 582.0, 78.0), color);
                    ui.text(area.name(), left + 18.0, y + 36.0, 23.0, color);
                    ui.text(area.boss().name(), left + 18.0, y + 60.0, 15.0, DIM);
                    for i in 0..area.levels() {
                        let level = area.first_level() + i;
                        let r = Rect::new(left + 246.0 + i as f32 * 66.0, y + 9.0, 56.0, 42.0);
                        let on = self.progress.unlocked(level);
                        if ui.button(r, &format!("{}", level + 1), color, on) {
                            start = Some(Some(level));
                        }
                        let stars = self.progress.stars_of(level);
                        for s in 0..3 {
                            ui.star(r.x + 11.0 + s as f32 * 17.0, y + 64.0, 7.0, if s < stars { GOLD } else { fade(DIM, 0.3) });
                        }
                    }
                }
                self.purse();
                if self.back() {
                    page = Page::Title;
                }
                self.difficulties(w / 2.0 + 12.0, h - 110.0);
            }
            Page::Gear => {
                self.heading("AUSRÜSTUNG", GOLD);
                for (i, u) in Upgrade::ALL.into_iter().enumerate() {
                    let (x, y) = (w / 2.0 - 570.0 + (i % 2) as f32 * 580.0, 190.0 + (i / 2) as f32 * 184.0);
                    let step = self.progress.step(u);
                    let ui = &mut self.ui;
                    ui.panel(Rect::new(x, y, 560.0, 164.0), GOLD);
                    ui.text(u.name(), x + 28.0, y + 48.0, 30.0, PALE);
                    ui.text(&u.effect(step), x + 28.0, y + 80.0, 20.0, CYAN);
                    let dots = u.most();
                    for d in 0..dots {
                        let c = if d < step { GOLD } else { fade(DIM, 0.28) };
                        ui.rect(Rect::new(x + 28.0 + d as f32 * 20.0, y + 122.0, 15.0, 15.0), c);
                    }
                    let r = Rect::new(x + 380.0, y + 90.0, 150.0, 52.0);
                    if step >= dots {
                        ui.centered("Voll", r.x + 75.0, r.y + 36.0, 26.0, GREEN);
                    } else {
                        ui.right(&format!("dann {}", u.effect(step + 1)), x + 532.0, y + 46.0, 17.0, DIM);
                        let cost = u.cost(step);
                        if ui.button(r, &format!("{cost} Fische"), GREEN, self.progress.affordable(u)) && self.progress.buy(u) {
                            self.audio.play(Cue::Buy, get_time());
                            self.store();
                        }
                    }
                }
                self.purse();
                if self.back() {
                    page = Page::Title;
                }
                let r = Rect::new(w / 2.0 + 30.0, h - 116.0, 300.0, 60.0);
                let open = self.progress.open_level();
                if self.ui.button(r, &format!("Level {} spielen", open + 1), GREEN, true) {
                    start = Some(Some(open));
                }
            }
            Page::Settings => {
                self.heading("EINSTELLUNGEN", CYAN);
                let left = w / 2.0 - 330.0;
                let ui = &mut self.ui;
                ui.panel(Rect::new(left - 50.0, 190.0, 760.0, 470.0), CYAN);
                let row = |i: usize| Rect::new(left, 230.0 + i as f32 * 68.0, 660.0, 40.0);
                ui.slider(row(0), "Musik", &mut self.settings.music);
                ui.slider(row(1), "Geräusche", &mut self.settings.sound);
                if ui.toggle(row(2), "Vollbild (F11)", &mut self.settings.fullscreen) {
                    set_fullscreen(self.settings.fullscreen);
                }
                ui.toggle(row(3), "Schatten", &mut self.settings.shadows);
                ui.toggle(row(4), "Spiegelungen", &mut self.settings.reflections);
                ui.toggle(row(5), "Bild wackelt bei Explosionen", &mut self.settings.shake);
                if self.back() {
                    page = Page::Title;
                }
            }
            Page::Help => {
                self.heading("HILFE", CYAN);
                let left = w / 2.0 - 520.0;
                self.ui.panel(Rect::new(left - 40.0, 180.0, 1120.0, 560.0), CYAN);
                let lines = [
                    ("Steuern", "Maus oder A und D. Dein Rudel schießt von allein."),
                    ("Tore", "Blau hilft, Rot schadet, Gold rüstet auf. Schüsse dahinter sind schwächer."),
                    ("Kisten", "Zerschießen bringt den Inhalt. Dagegenlaufen kostet Katzen."),
                    ("Gefahren", "Weiche Staubsaugern, Sägen und Rollendem aus. Nichts hält sie auf."),
                    ("Hunde", "Jeder Hund, der durchkommt, kostet Katzen. Bulldoggen gleich mehrere."),
                    ("Katzenminze", "Ist die grüne Leiste voll: Leertaste oder rechte Maustaste."),
                    ("Bosse", "Rote Flächen zeigen den nächsten Einschlag. Schnell raus da!"),
                    ("Fische", "Kaufen dauerhafte Ausrüstung. Du behältst sie auch nach Niederlagen."),
                    ("Tasten", "Esc: Pause, F11: Vollbild, Pfeile und Eingabe: Menü"),
                ];
                for (i, (name, text)) in lines.into_iter().enumerate() {
                    let y = 238.0 + i as f32 * 56.0;
                    self.ui.text(name, left, y, 26.0, GOLD);
                    self.ui.text(text, left + 220.0, y, 22.0, PALE);
                }
                if self.back() {
                    page = Page::Title;
                }
                let r = Rect::new(w / 2.0 + 30.0, h - 116.0, 300.0, 60.0);
                if self.ui.button(r, "Lizenzen", CYAN, true) {
                    let opened = save::write_licenses().and_then(|path| std::process::Command::new("notepad.exe").arg(path).spawn());
                    if let Err(e) = opened {
                        eprintln!("Lizenzen nicht angezeigt: {e}");
                    }
                }
            }
        }
        if let Some(level) = start {
            self.start(level);
        } else if page != before {
            self.ui.rewind();
            self.store();
            if let Mode::Menu(p, _) = &mut self.mode {
                *p = page;
            }
        }
    }

    fn heading(&self, text: &str, color: Color) {
        self.ui.neon(text, self.ui.w / 2.0 - self.ui.width(text, 76.0) / 2.0, 130.0, 76.0, color);
    }

    /// Vier Knöpfe zur Wahl der Schwierigkeit, darunter die Regeln der gewählten.
    fn difficulties(&mut self, x: f32, y: f32) {
        for (i, d) in Difficulty::ALL.into_iter().enumerate() {
            let chosen = d == self.progress.difficulty;
            let color = if chosen { [GREEN, CYAN, GOLD, RED][i] } else { DIM };
            let r = Rect::new(x + i as f32 * 146.0, y, 134.0, 44.0);
            if self.ui.button(r, d.name(), color, true) && !chosen {
                self.progress.difficulty = d;
                self.store();
            }
            if chosen {
                self.ui.rect(Rect::new(r.x - 8.0, y + 50.0, r.w, 4.0), color);
            }
        }
        self.ui.text(&self.progress.difficulty.summary(), x - 6.0, y + 80.0, 17.0, PALE);
    }

    fn purse(&self) {
        let ui = &self.ui;
        ui.right(&format!("{}", self.progress.fish), ui.w - 84.0, 56.0, 36.0, GOLD);
        ui.fish(ui.w - 56.0, 44.0, 26.0, GOLD);
    }

    fn back(&mut self) -> bool {
        let r = Rect::new(self.ui.w / 2.0 - 330.0, self.ui.h - 116.0, 300.0, 60.0);
        self.ui.button(r, "Zurück", PINK, true)
    }
}

#[macroquad::main(conf)]
async fn main() {
    // Das fertige Programm hat keine Konsole, darum landet ein Absturz in einer Datei.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("{info}");
        let _ = std::fs::create_dir_all(save::folder());
        let _ = std::fs::write(save::folder().join("crash.txt"), info.to_string());
    }));
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "--listen") {
        if let Err(e) = audio::export(args.get(2).map_or("sounds", |s| s)) {
            eprintln!("Klänge nicht geschrieben: {e}");
        }
        return;
    }
    if args.get(1).is_some_and(|a| a == "--film") {
        let mut game = Game::new(Settings { music: 0.0, sound: 0.0, ..Default::default() }, Progress::default(), false);
        shots::film(&mut game, args.get(2).map_or("film", |s| s)).await;
        return;
    }
    if args.get(1).is_some_and(|a| a == "--shots") {
        let mut game = Game::new(Settings { music: 0.0, sound: 0.0, ..Default::default() }, Progress::default(), false);
        shots::run(&mut game, args.get(2).map_or("shots", |s| s), args.get(3).map(|s| s.as_str())).await;
        return;
    }
    let mut game = Game::new(save::load_settings(), save::load_progress(), true);
    prevent_quit();
    while !game.quit && !is_quit_requested() {
        game.frame(get_frame_time().min(0.04)).await;
        next_frame().await;
    }
    if let Mode::Play(play) = &game.mode {
        play.abandon(&mut game.progress);
    }
    game.store();
}
