//! Prüft den Spielablauf mit dem eingebauten Mitspieler.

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

#[test]
fn campaign_can_be_won() {
    let mut progress = Progress::default();
    let mut total = 0;
    for level in 0..LEVELS {
        let mut tries = 0;
        loop {
            tries += 1;
            let world = play(Some(level), progress.loadout(), (total + tries) as u64 * 31 + 5, 240.0);
            progress.fish += world.reward();
            println!(
                "Level {:2} Versuch {tries}: {:?} nach {:3.0} s, {:3} Katzen (max {:3}), {:3} Hunde, {:3} Fische, Boss {:?}",
                level + 1, world.state, world.time, world.count, world.most, world.kills, world.reward(),
                world.boss.as_ref().map(|b| (b.health / b.full * 100.0) as i32)
            );
            assert!(world.state != State::Run, "Level {} endet nicht", level + 1);
            shop(&mut progress);
            if world.state == State::Won {
                progress.complete(level, world.stars());
                break;
            }
            assert!(tries < 9, "Level {} ist zu schwer", level + 1);
        }
        total += tries;
    }
    println!("{total} Versuche, Ausrüstung {:?}", progress.upgrades);
    assert!(total <= 60, "Der Feldzug ist zu zäh: {total} Versuche");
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
fn upgrades_cost_and_end() {
    let mut p = Progress { fish: 1_000_000, ..Default::default() };
    for u in Upgrade::ALL {
        while p.buy(u) {}
        assert_eq!(p.step(u), u.most());
    }
    assert!(p.fish > 0 && p.fish < 1_000_000);
    assert_eq!(p.loadout().drones, 2);
}

/// Schreibt wirklich auf die Platte, darum nur auf Zuruf und mit umgeleitetem `APPDATA`:
/// `APPDATA=<leerer Ordner> cargo test --release -- --ignored`
#[test]
#[ignore]
fn progress_survives_saving() {
    assert!(!crate::save::folder().exists(), "nur mit leerem, umgeleitetem Ordner ausführen");
    let mut p = Progress { fish: 77, best: 1234, ..Default::default() };
    p.complete(2, 3);
    crate::save::store_progress(&p);
    let q = crate::save::load_progress();
    assert_eq!((q.fish, q.best, q.stars_of(2), q.stars_of(3)), (77, 1234, 3, 0));
    std::fs::write(crate::save::folder().join("progress.json"), "kaputt").unwrap();
    assert_eq!(crate::save::load_progress().fish, 0);
    assert!(crate::save::folder().join("progress.defekt").exists(), "Unlesbares wird aufgehoben");
}
