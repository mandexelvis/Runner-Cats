//! Bildprüfung: `runner-cats --shots <Ordner> [Filter]` legt Ansichten als PNG ab.
//! Der eigene Spielstand bleibt dabei unberührt.

use crate::play::Play;
use crate::sim::{Loadout, State, World};
use crate::track::*;
use crate::{Game, Mode, Page};
use macroquad::prelude::*;

/// Lässt den eingebauten Mitspieler laufen, bis `stop` zutrifft.
fn run_until(game: &mut Game, level: Option<usize>, cats: i32, weapon: Option<Weapon>, stop: impl Fn(&World) -> bool) {
    let power = 1.0 + level.unwrap_or(0) as f32 * 0.12;
    let loadout = Loadout { cats, power, rate: 1.1, ..Loadout::basic() };
    let mut world = World::new(level, loadout, 4);
    if let Some(w) = weapon {
        world.weapon = w;
    }
    game.view.reset();
    while !stop(&world) && world.time < 200.0 {
        let input = world.autopilot();
        world.step(&input, 1.0 / 60.0);
        world.events.clear();
        // Für das Bild zählt der Ort, nicht der Spielausgang.
        if world.state == State::Run && world.count < cats / 2 {
            world.add_cats(cats / 2);
        }
    }
    let mut play = Play::new(world);
    play.autopilot = true;
    play.intro = 9.0;
    game.mode = Mode::Play(Box::new(play));
}

/// Alle Rassen dicht vor dem Rudel, dazu Gefahren und Kiste.
fn parade(game: &mut Game, level: usize) {
    run_until(game, Some(level), 7, None, |w| w.time > 0.1);
    if let Mode::Play(p) = &mut game.mode {
        let w = &mut p.world;
        w.gates.clear();
        for (i, breed) in Breed::ALL.into_iter().enumerate() {
            w.place(What::Pack { breed, n: 2, health: 1.0e5, x: (i as f32 - 2.0) * 1.75, spread: 0.6 }, 5.5);
        }
        w.place(What::Vacuum { x: -2.6, speed: 0.1 }, 9.5);
        w.place(What::Saw { x: 2.4, spin: 2.0 }, 9.5);
        w.place(What::Roller { x: 0.0, speed: 0.0 }, 8.0);
        w.place(What::Crate { x: 0.0, health: 80.0, prize: Prize::Weapon(Weapon::Rocket) }, 11.0);
    }
}

fn boss(game: &mut Game, level: usize) {
    run_until(game, Some(level), 60, None, |w| w.boss.as_ref().is_some_and(|b| b.z - w.dist < 16.5));
    if let Mode::Play(p) = &mut game.mode {
        if let Some(b) = &mut p.world.boss {
            b.full *= 40.0;
            b.health = b.full * 0.7;
        }
    }
}

fn page(game: &mut Game, wanted: Page) {
    game.progress.fish = 640;
    game.progress.upgrades = [4, 3, 2, 1, 0, 1];
    game.progress.stars = vec![3, 2, 3, 1, 2, 3];
    *game.progress.record() = 1834;
    if let Mode::Menu(p, _) = &mut game.mode {
        *p = wanted;
    } else {
        game.menu(wanted);
    }
}

fn save_screen(path: &str) {
    unsafe { get_internal_gl() }.flush();
    let mut image = get_screen_data();
    for pixel in image.bytes.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    image.export_png(path);
}

/// Einzelbilder für den Trailer im README: `--film <Ordner>`, 20 Bilder je Sekunde.
pub async fn film(game: &mut Game, folder: &str) {
    let _ = std::fs::create_dir_all(folder);
    let mut n = 0;
    for (level, cats, weapon) in [
        (2, 30, Weapon::Bones),
        (21, 45, Weapon::Laser),
        (27, 45, Weapon::Storm),
        (30, 50, Weapon::Rocket),
        (39, 45, Weapon::Bones),
        (45, 50, Weapon::Storm),
    ] {
        run_until(game, Some(level), cats, Some(weapon), |w| w.dist > 86.0);
        for frame in 0..150 {
            game.frame(1.0 / 60.0).await;
            // Die ersten Bilder schwingt sich die Kamera noch ein.
            if frame >= 30 && frame % 3 == 0 {
                save_screen(&format!("{folder}/film_{n:04}.png"));
                n += 1;
            }
            next_frame().await;
        }
    }
}

pub async fn run(game: &mut Game, folder: &str, filter: Option<&str>) {
    let _ = std::fs::create_dir_all(folder);
    type Step = (&'static str, f32, fn(&mut Game));
    let steps: Vec<Step> = vec![
        ("menu_title", 5.0, |g| page(g, Page::Title)),
        ("menu_levels", 0.5, |g| page(g, Page::Levels)),
        ("menu_gear", 0.5, |g| page(g, Page::Gear)),
        ("menu_settings", 0.5, |g| page(g, Page::Settings)),
        ("menu_help", 0.5, |g| page(g, Page::Help)),
        ("run_start", 1.0, |g| run_until(g, Some(0), 5, None, |_| true)),
        ("run_neon", 1.0, |g| run_until(g, Some(2), 24, Some(Weapon::Bones), |w| w.dist > 52.0)),
        ("dogs_mixed", 0.2, |g| parade(g, 1)),
        ("dogs_far", 0.2, |g| parade(g, 13)),
        ("run_gates", 0.6, |g| run_until(g, Some(3), 40, Some(Weapon::Yarn), |w| w.dist > 90.0)),
        ("run_harbor", 1.0, |g| run_until(g, Some(7), 50, Some(Weapon::Laser), |w| w.dist > 128.0)),
        ("run_fair", 1.0, |g| run_until(g, Some(12), 70, Some(Weapon::Rocket), |w| w.dist > 170.0)),
        ("run_fortress", 1.0, |g| run_until(g, Some(17), 90, Some(Weapon::Storm), |w| w.dist > 210.0)),
        ("run_cave", 1.0, |g| run_until(g, Some(21), 55, Some(Weapon::Bones), |w| w.dist > 128.0)),
        ("run_clouds", 1.0, |g| run_until(g, Some(24), 55, Some(Weapon::Yarn), |w| w.dist > 128.0)),
        ("run_sea", 1.0, |g| run_until(g, Some(27), 55, Some(Weapon::Laser), |w| w.dist > 128.0)),
        ("run_station", 1.0, |g| run_until(g, Some(30), 55, Some(Weapon::Storm), |w| w.dist > 128.0)),
        ("run_lava", 1.0, |g| run_until(g, Some(33), 55, Some(Weapon::Rocket), |w| w.dist > 128.0)),
        ("run_meadow", 1.0, |g| run_until(g, Some(36), 55, Some(Weapon::Yarn), |w| w.dist > 128.0)),
        ("run_christmas", 1.0, |g| run_until(g, Some(39), 55, Some(Weapon::Bones), |w| w.dist > 128.0)),
        ("run_shelter", 1.0, |g| run_until(g, Some(42), 55, Some(Weapon::Laser), |w| w.dist > 128.0)),
        ("run_nightmare", 1.0, |g| run_until(g, Some(45), 55, Some(Weapon::Storm), |w| w.dist > 128.0)),
        ("run_graveyard", 1.0, |g| run_until(g, Some(48), 55, Some(Weapon::Rocket), |w| w.dist > 128.0)),
        ("run_rage", 1.2, |g| {
            run_until(g, Some(8), 60, Some(Weapon::Bones), |w| w.dist > 90.0);
            if let Mode::Play(p) = &mut g.mode {
                p.world.meter = 100.0;
                p.world.shield = 20;
                p.world.add_drone();
                p.world.add_drone();
            }
        }),
        ("boss_alpha", 1.6, |g| boss(g, 1)),
        ("boss_bruno", 1.6, |g| boss(g, 4)),
        ("boss_robot", 1.6, |g| boss(g, 9)),
        ("boss_poodle", 1.6, |g| boss(g, 14)),
        ("boss_cerberus", 1.6, |g| boss(g, 19)),
        ("boss_miner", 1.6, |g| boss(g, 22)),
        ("boss_thunder", 1.6, |g| boss(g, 25)),
        ("boss_admiral", 1.6, |g| boss(g, 28)),
        ("boss_sputnik", 1.6, |g| boss(g, 31)),
        ("boss_magma", 1.6, |g| boss(g, 34)),
        ("boss_dachshund", 1.6, |g| boss(g, 37)),
        ("boss_santa", 1.6, |g| boss(g, 40)),
        ("boss_doctor", 1.6, |g| boss(g, 43)),
        ("boss_nightmare", 1.6, |g| boss(g, 46)),
        ("boss_baron", 1.6, |g| boss(g, 49)),
        ("dogs_cave", 0.2, |g| parade(g, 20)),
        ("dogs_clouds", 0.2, |g| parade(g, 23)),
        ("dogs_sea", 0.2, |g| parade(g, 26)),
        ("dogs_station", 0.2, |g| parade(g, 29)),
        ("dogs_lava", 0.2, |g| parade(g, 32)),
        ("dogs_meadow", 0.2, |g| parade(g, 35)),
        ("dogs_christmas", 0.2, |g| parade(g, 38)),
        ("dogs_shelter", 0.2, |g| parade(g, 41)),
        ("dogs_nightmare", 0.2, |g| parade(g, 44)),
        ("dogs_graveyard", 0.2, |g| parade(g, 47)),
        ("end_won", 3.4, |g| {
            run_until(g, Some(4), 60, None, |w| w.boss.as_ref().is_some_and(|b| b.z - w.dist < 16.5));
            if let Mode::Play(p) = &mut g.mode {
                if let Some(b) = &mut p.world.boss {
                    b.health = 1.0;
                }
            }
        }),
        ("end_lost", 5.0, |g| {
            run_until(g, Some(6), 4, None, |w| w.dist > 60.0);
            if let Mode::Play(p) = &mut g.mode {
                p.world.count = 1;
                p.world.cats.truncate(1);
                p.world.power = 0.01;
                p.world.shield = 0;
                p.world.place(What::Pack { breed: Breed::Shepherd, n: 30, health: 1.0e5, x: 0.0, spread: 4.0 }, 4.0);
            }
        }),
        ("resize", 1.0, |g| {
            run_until(g, Some(2), 24, None, |w| w.dist > 60.0);
            request_new_screen_size(1000.0, 800.0);
        }),
        ("pause", 0.5, |g| {
            run_until(g, None, 30, None, |w| w.dist > 60.0);
            if let Mode::Play(p) = &mut g.mode {
                p.paused = true;
            }
        }),
    ];
    for (name, seconds, prepare) in steps {
        if filter.is_some_and(|f| !f.split(',').any(|part| name.contains(part))) {
            continue;
        }
        prepare(game);
        let started = get_time();
        let frames = (seconds * 60.0) as usize + 5;
        for i in 0..=frames {
            game.frame(1.0 / 60.0).await;
            if i < frames {
                next_frame().await;
            }
        }
        let spent = (get_time() - started) / frames as f64 * 1000.0;
        save_screen(&format!("{folder}/{name}.png"));
        println!("{name}: {spent:.1} ms je Bild");
        next_frame().await;
    }
}
