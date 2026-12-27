//! Prüft den Spielablauf mit dem eingebauten Mitspieler.

use crate::difficulty::Difficulty;
use crate::save::{Progress, Upgrade};
use crate::sim::*;
use crate::track::*;

fn play(level: Option<usize>, loadout: Loadout, seed: u64, seconds: f32) -> World {
    let mut world = World::new(level, loadout, seed);
    while world.after < 0.5 && world.time < seconds {
        let input = world.autopilot();
        world.step(&input, 1.0 / 60.0);
        assert!(world.x.is_finite() && world.count >= 0 && world.count <= MAX_CATS);
        assert!(world.cats.len() <= MAX_VISIBLE && world.cats.len() <= world.count.max(0) as usize);
        assert!(world.shots.len() < 1200, "zu viele Geschosse: {}", world.shots.len());
        assert!(world.dogs.len() < 400, "zu viele Hunde: {}", world.dogs.len());
        world.events.clear();
    }
    world
}

/// Kauft reihum das Günstigste der drei Kampfwerte.
fn shop(progress: &mut Progress) {
    loop {
        let wanted = [Upgrade::Cats, Upgrade::Power, Upgrade::Rate, Upgrade::Nose, Upgrade::Drone];
        let Some(u) = wanted.into_iter().filter(|u| progress.affordable(*u)).min_by_key(|u| u.cost(progress.step(*u))) else { break };
        assert!(progress.buy(u));
    }
}

/// Spielt alle Level nacheinander und liefert die Zahl der Versuche.
fn campaign(difficulty: Difficulty) -> usize {
    let mut progress = Progress { difficulty, ..Default::default() };
    let mut total = 0;
    for level in 0..LEVELS {
        let mut tries = 0;
        loop {
            tries += 1;
            let world = play(Some(level), progress.loadout(Some(level)), (total + tries) as u64 * 31 + 5, 400.0);
            progress.fish += world.reward();
            println!(
                "{difficulty:?} Level {:2} Versuch {tries}: {:?} nach {:3.0} s, {:3} Katzen (max {:3}), {:3} Hunde, {:3} Fische, Boss {:?}",
                level + 1, world.state, world.time, world.count, world.most, world.kills, world.reward(),
                world.boss.as_ref().map(|b| (b.health / b.full * 100.0) as i32)
            );
            assert!(world.state != State::Run, "Level {} endet nicht", level + 1);
            shop(&mut progress);
            if world.state == State::Won {
                progress.complete(level, world.stars());
                break;
            }
            progress.fail(level);
            assert!(tries < 40, "{difficulty:?}: Level {} ist zu schwer", level + 1);
        }
        total += tries;
    }
    println!("{difficulty:?}: {total} Versuche, Ausrüstung {:?}", progress.upgrades);
    total
}

#[test]
fn campaign_can_be_won_easy() {
    assert!(campaign(Difficulty::Easy) <= 90);
}

#[test]
fn campaign_can_be_won_normal() {
    assert!(campaign(Difficulty::Normal) <= 110);
}

#[test]
fn campaign_can_be_won_hard() {
    assert!(campaign(Difficulty::Hard) <= 140);
}

#[test]
fn campaign_can_be_won_brutal() {
    assert!(campaign(Difficulty::Brutal) <= 200);
}

#[test]
fn shots_are_weaker_behind_gates() {
    let damage = |difficulty, gates: usize| {
        let mut world = World::new(Some(0), Loadout { difficulty, ..Loadout::basic() }, 1);
        for i in 0..gates {
            world.gates.push(GatePair::fixed(12.0 + i as f32, [Op::Drone, Op::Drone]));
        }
        world.place(What::Crate { x: 0.0, health: 1.0e4, prize: Prize::Drone }, 18.0);
        while world.dist < 9.0 {
            world.step(&Input::default(), 1.0 / 60.0);
        }
        1.0e4 - world.crates[0].health
    };
    for d in Difficulty::ALL {
        let (free, one, two) = (damage(d, 0), damage(d, 1), damage(d, 2));
        assert!((one / free - d.rules().behind_gate).abs() < 0.02, "{d:?}: {one} statt {free}");
        assert!((two - one).abs() < 0.01 * one, "zwei Tore schwächen nur einmal");
    }
}

#[test]
fn spite_helps_only_where_you_are_stuck() {
    let mut p = Progress::default();
    p.fail(3);
    p.fail(3);
    assert!((p.loadout(Some(3)).power - (1.0 + 2.0 * p.difficulty.rules().spite)).abs() < 1e-4);
    assert_eq!((p.loadout(Some(4)).power, p.loadout(None).power), (1.0, 1.0));
    p.complete(3, 1);
    assert_eq!(p.loadout(Some(3)).power, 1.0);
}

#[test]
fn old_record_moves_to_easy() {
    let old: Progress = serde_json::from_str(r#"{"fish": 5, "stars": [3], "best": 900}"#).unwrap();
    let new = old.migrate();
    assert_eq!((new.records, new.difficulty, new.fish), ([900, 0, 0, 0], Difficulty::Normal, 5));
    assert!(!serde_json::to_string(&new).unwrap().contains("best\""));
}

#[test]
fn old_levels_move_to_wider_areas() {
    // 30 von 50 Leveln geschafft, zuletzt das erste der Weltraumstation
    let mut stars = vec![0; 50];
    stars[..30].fill(3);
    let new = Progress { stars, stuck: (30, 2), ..Default::default() }.migrate();
    let station = Area::Station.first_level();
    assert_eq!((new.open_level(), new.stuck), (station + 1, (station + 1, 2)));
    assert_eq!(new.stars[20..25], [3, 3, 1, 1, 3]);
    assert_eq!((new.stars.len(), new.clone().migrate().stars), (LEVELS, new.stars.clone()));
    // Alles geschafft bleibt alles geschafft
    let done = Progress { stars: vec![2; 50], ..Default::default() }.migrate();
    assert!(done.stars.iter().all(|s| *s > 0) && done.stars[LEVELS - 1] == 2);
}

#[test]
fn first_level_is_friendly() {
    let won = (0..10).filter(|s| play(Some(0), Loadout::basic(), *s, 200.0).state == State::Won).count();
    println!("{won} von 10 gewonnen");
    assert!(won >= 8);
}

#[test]
fn standing_still_does_not_win_late_levels() {
    let mut world = World::new(Some(12), Loadout::basic(), 3);
    while world.after < 0.1 && world.time < 240.0 {
        world.step(&Input::default(), 1.0 / 60.0);
        world.events.clear();
    }
    assert_eq!(world.state, State::Lost);
}

#[test]
fn endless_gets_harder_and_ends() {
    let mut total = 0.0;
    for seed in 0..8 {
        let world = play(None, Loadout::basic(), seed, 1500.0);
        println!("Endlos {seed}: {:.0} m, {:.0} s, {} Hunde, max {} Katzen, {:?}", world.dist, world.time, world.kills, world.most, world.area);
        assert_eq!(world.state, State::Lost);
        assert!(world.dist > 60.0);
        total += world.dist;
    }
    assert!(total / 8.0 > 250.0, "im Schnitt nur {:.0} m", total / 8.0);
}

#[test]
fn gates_do_what_they_say() {
    let mut world = World::new(Some(0), Loadout::basic(), 1);
    world.gates.push(GatePair::fixed(1.0, [Op::Mul(3), Op::Div(2)]));
    world.x = -2.0;
    while world.dist < 1.5 {
        world.step(&Input { goal: -2.0, rage: false }, 1.0 / 60.0);
    }
    assert_eq!(world.count, 15);
    world.gates.push(GatePair::fixed(world.dist + 1.0, [Op::Mul(3), Op::Add(-500.0)]));
    let end = world.dist + 1.5;
    world.x = 2.0;
    while world.dist < end {
        world.step(&Input { goal: 2.0, rage: false }, 1.0 / 60.0);
    }
    assert_eq!(world.count, 1, "ein Tor allein beendet den Lauf nicht");
}

#[test]
fn shots_fly_through_every_gate() {
    let gates = [
        Op::Add(5.0),
        Op::Add(-5.0),
        Op::Mul(2),
        Op::Div(2),
        Op::Weapon(Weapon::Laser),
        Op::Drone,
        Op::Rate,
        Op::Power,
        Op::Shield(5),
    ];
    for op in gates {
        let mut world = World::new(Some(0), Loadout::basic(), 1);
        world.gates.push(GatePair::fixed(14.0, [op, op]));
        world.place(What::Crate { x: 0.0, health: 1.0e6, prize: Prize::Drone }, 18.0);
        while world.dist < 9.0 {
            world.step(&Input::default(), 1.0 / 60.0);
        }
        assert!(world.crates[0].health < 1.0e6 - 5.0, "{op:?} hält Schüsse auf");
    }
}

#[test]
fn number_gates_still_grow_when_shot() {
    let mut world = World::new(Some(0), Loadout::basic(), 1);
    world.gates.push(GatePair::fixed(14.0, [Op::Add(5.0), Op::Add(5.0)]));
    world.gates[0].gain = 1.0;
    while world.dist < 9.0 {
        world.step(&Input::default(), 1.0 / 60.0);
    }
    let sum: f32 = world.gates[0].ops.iter().map(|o| if let Op::Add(v) = o { *v } else { 0.0 }).sum();
    assert!(sum > 15.0, "nur {sum}");
}

#[test]
fn areas_cover_all_levels() {
    for (i, area) in Area::ALL.into_iter().enumerate() {
        assert_eq!(area as usize, i);
        let last = area.first_level() + LEVELS_PER_AREA - 1;
        assert_eq!((area_of(area.first_level()), area_of(last)), (area, area));
        assert_eq!(boss_of(last), area.boss());
        assert_eq!(Area::ALL.iter().filter(|a| a.boss() == area.boss()).count(), 1);
    }
}

#[test]
fn veiled_boss_takes_no_damage() {
    let mut world = World::new(Some(LEVELS - 1), Loadout { cats: 40, ..Loadout::basic() }, 1);
    world.place(What::Boss { kind: BossKind::Baron, health: 1.0e6 }, 15.0);
    for veil in [9.0, 0.0] {
        let boss = world.boss.as_mut().unwrap();
        (boss.veil, boss.health) = (veil, 1.0e6);
        world.shots.clear();
        for _ in 0..90 {
            world.step(&Input::default(), 1.0 / 60.0);
            world.add_cats(5);
        }
        assert_eq!(world.boss.as_ref().unwrap().health == 1.0e6, veil > 0.0);
    }
}

#[test]
fn christmas_opens_the_endless_run() {
    assert_eq!(month_and_day(0), (1, 1));
    assert_eq!(month_and_day(19_782), (2, 29)); // 29. 2. 2024
    let day = |d: i64| endless_start(d as f64 * 86_400.0);
    // 30. 11. und 1. 12. 2026, 6. und 7. 1. 2027
    assert_eq!([day(20_787), day(20_788), day(20_824), day(20_825)], [Area::Neon, Area::Christmas, Area::Christmas, Area::Neon]);
}

#[test]
fn upgrades_cost_and_end() {
    let mut p = Progress { fish: 1_000_000, ..Default::default() };
    for u in Upgrade::ALL {
        while p.buy(u) {}
        assert_eq!(p.step(u), u.most());
    }
    assert!(p.fish > 0 && p.fish < 1_000_000);
    assert_eq!(p.loadout(None).drones, 2);
}

/// Schreibt wirklich auf die Platte, darum nur auf Zuruf und mit umgeleitetem `APPDATA`:
/// `APPDATA=<leerer Ordner> cargo test --release -- --ignored`
#[test]
#[ignore]
fn progress_survives_saving() {
    assert!(!crate::save::folder().exists(), "nur mit leerem, umgeleitetem Ordner ausführen");
    let mut p = Progress { fish: 77, records: [0, 1234, 0, 0], ..Default::default() };
    p.complete(2, 3);
    crate::save::store_progress(&p);
    let q = crate::save::load_progress();
    assert_eq!((q.fish, q.records[1], q.stars_of(2), q.stars_of(3)), (77, 1234, 3, 0));
    std::fs::write(crate::save::folder().join("progress.json"), "kaputt").unwrap();
    assert_eq!(crate::save::load_progress().fish, 0);
    let licenses = std::fs::read_to_string(crate::save::write_licenses().unwrap()).unwrap();
    assert!(licenses.contains("Russo One") && licenses.contains("macroquad v"));
    assert!(crate::save::folder().join("progress.defekt").exists(), "Unlesbares wird aufgehoben");
}
