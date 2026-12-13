use super::*;
use Button::*;

const STEP: f32 = 1. / 60.;

use crate::replay::{frame, pilot};

fn press(game: &mut Game, button: Button) {
    game.update(Pad::read(&frame(&[button]), &mut 0), STEP);
}

fn arena() -> Game {
    let mut game = Game::new(Settings::default());
    game.begin(0);
    game.bots.clear();
    game.walls.clear();
    game.player = Vec2::ZERO;
    game
}

#[test]
fn held_fire_repeats_but_actions_and_menu_moves_need_an_edge() {
    let mut last = 0;
    let held = frame(&[A, B, X, Y, Start, Select, Up, L1]);
    let first = Pad::read(&held, &mut last);
    assert!(first.shoot && first.confirm && first.back && first.pulse && first.face);
    assert!(first.start && first.language && first.menu == -1);
    assert!(first.walk.abs_diff_eq(vec2(-1., 1.).normalize(), 1e-6));

    let next = Pad::read(&held, &mut last);
    assert!(next.shoot && !next.confirm && !next.back && !next.pulse && !next.face);
    assert!(!next.start && !next.language && next.menu == 0);
    assert_eq!(next.walk, first.walk);
    Pad::read(&Frame::default(), &mut last);
    let mut tap = Frame::default();
    tap.presses[A as usize] = true;
    assert!(Pad::read(&tap, &mut last).confirm);
    assert!(Pad::read(&held, &mut last).confirm);
}

#[test]
fn sticks_and_shoulders_mix_without_extra_speed_or_trigger_confirmation() {
    let mut input = frame(&[Right, R1, R2, L2]);
    input.mapped.sticks = [(0.5, -0.5), (0.5, 0.25)];
    let mut last = 0;
    let pad = Pad::read(&input, &mut last);
    assert!(pad.walk.abs_diff_eq(vec2(1.5, 0.5).normalize(), 1e-6));
    assert_eq!(pad.aim, vec2(1., -0.25));
    assert!(pad.menu == 1 && pad.shoot && pad.pulse && !pad.confirm);
    assert!(!Pad::read(&input, &mut last).pulse);
    let mut trigger = Frame::default();
    trigger.mapped.triggers[1] = 0.35;
    assert!(!Pad::read(&trigger, &mut last).shoot);
    trigger.mapped.triggers[1] = 0.36;
    let pad = Pad::read(&trigger, &mut last);
    assert!(pad.shoot && !pad.confirm);
}

#[test]
fn suspend_freezes_combat_and_home_preserves_settings() {
    let mut game = Game::new(Settings::default());
    let chinese = game.prefs.chinese;
    press(&mut game, Select);
    press(&mut game, Down);
    press(&mut game, A);
    assert_eq!(game.screen, Screen::Guide);
    press(&mut game, Start);
    press(&mut game, B);
    let frozen = (game.elapsed, game.player, game.dash_cd, game.bots[0].timer);
    game.suspend();
    assert_eq!(game.screen, Screen::Pause);
    game.update(Pad::default(), 1.);
    for _ in 0..3 {
        press(&mut game, Down);
        press(&mut game, A);
    }
    assert_eq!(
        frozen,
        (game.elapsed, game.player, game.dash_cd, game.bots[0].timer)
    );
    press(&mut game, B);
    assert_eq!(game.screen, Screen::Play);
    press(&mut game, Start);
    press(&mut game, Up);
    press(&mut game, A);
    assert_eq!(game.screen, Screen::Home);
    assert!(game.changed && game.prefs.chinese != chinese);
    assert!(!game.prefs.music && !game.prefs.sound && !game.prefs.motion);
    assert!(game.bots.is_empty() && game.dash_cd == 0.);
}

#[test]
fn a_full_dash_cannot_cross_either_axis_of_any_route_barrier() {
    for stage in 0..ROUTES.len() {
        for [across, depth, half_width, half_depth] in port::barriers(stage) {
            let center = vec2(across, depth);
            for (axis, extent, button) in [(Vec2::X, half_width, L1), (Vec2::Y, half_depth, Up)] {
                for step in [STEP, 0.09 / 6.] {
                    let mut game = Game::new(Settings::default());
                    game.begin(stage);
                    game.player = center + axis * (extent + 1.);
                    game.update(Pad::read(&frame(&[B, button]), &mut 0), step);
                    for _ in 0..12 {
                        game.update(Pad::default(), step);
                    }
                    let gap = (game.player - center).dot(axis) - extent;
                    assert!(
                        (0.42 - 1e-4..0.99).contains(&gap),
                        "route {stage}, {center}, {axis}, step {step}, gap {gap}"
                    );
                }
            }
        }
    }
}

#[test]
fn dash_locks_direction_blocks_damage_and_cannot_chain_during_cooldown() {
    let mut game = arena();
    game.spawn(0, vec2(0., -8.), 0);
    game.orbs.push(Orb {
        pos: vec3(0., EYE, -0.5),
        dir: Vec3::Z * 5.4,
        returned: false,
    });
    press(&mut game, B);
    assert!(game.orbs.is_empty() && game.hp == game.max_hp);
    for _ in 0..9 {
        game.update(Pad::read(&frame(&[Right, R1]), &mut 0), STEP);
    }
    assert!(game.yaw > 0. && game.player.y < -3. && game.player.x.abs() < 1e-5);
    for _ in 0..12 {
        game.update(Pad::default(), STEP);
    }
    let stopped = game.player;
    press(&mut game, B);
    assert_eq!(game.player, stopped);
    game.hurt(Vec2::ZERO, 14);
    assert_eq!(game.hp, 86);
}

#[test]
fn cover_blocks_lock_and_shots_but_face_finds_a_visible_threat() {
    let mut game = arena();
    game.walls.push([0., -3., 1., 1.]);
    game.spawn(0, vec2(0., -5.), 0);
    game.spawn(1, vec2(7., 0.), 1);
    assert_eq!(game.aimed(), None);
    game.fire();
    assert_eq!(game.impact, vec3(0., EYE, -2.));
    assert_eq!(game.score, 0);
    press(&mut game, Y);
    for _ in 0..10 {
        game.update(Pad::default(), STEP);
    }
    assert_eq!(game.focus, Some(1));
    assert!((game.yaw - PI / 2.).abs() < 1e-4);
    game.pitch = -0.75;
    assert_eq!(game.aimed(), None);
}

#[test]
fn aim_wraps_at_pi_and_only_centered_charging_hits_are_critical() {
    let mut game = arena();
    game.spawn(2, vec2(0., 6.), 0);
    game.yaw = -PI + 0.01;
    game.fire();
    game.bots[0].timer = 0.4;
    game.yaw = PI - 0.2;
    game.fire();
    game.yaw = -PI + 0.01;
    game.fire();
    assert_eq!(
        game.pop
            .iter()
            .map(|pop| (pop.amount, pop.crit))
            .collect::<Vec<_>>(),
        [(17, false), (17, false), (38, true)]
    );
    assert_eq!(game.bots[0].hp, game.bots[0].max() - 72);
}

#[test]
fn pulse_needs_full_energy_and_hits_only_visible_targets_in_range() {
    let mut game = arena();
    game.walls.push([0., -3., 1., 1.]);
    game.spawn(0, vec2(0., -5.), 0);
    game.spawn(1, vec2(-4., 0.), 1);
    game.spawn(0, vec2(9., 0.), 2);
    game.spawn(0, vec2(4., 0.), 3);
    game.energy = 99.;
    press(&mut game, X);
    assert_eq!((game.energy, game.pulse, game.delivered), (99., 0., 0));
    game.energy = 100.;
    press(&mut game, X);
    assert!(game.pulse > 0. && game.energy < 100.);
    assert_eq!((game.bots.len(), game.delivered, game.chain), (2, 2, 2));
    assert!(game.bots.iter().all(|bot| bot.hp == bot.max()));
    game.hurt(Vec2::X, 14);
    assert_eq!(game.hp, game.max_hp);
    assert_eq!(game.chain, 2);
}

#[test]
fn perks_change_health_cooldowns_and_both_parts_of_a_return() {
    for (perks, health, fire, dash, blast, returned) in [
        ([true, false, true, false], 100, 0.124, 1.14, 99, 105),
        ([false, true, false, true], 140, 0.173, 0.63, 60, 66),
    ] {
        let mut game = Game::new(Settings::default());
        game.perks = perks;
        game.begin(2);
        assert_eq!((game.hp, game.max_hp), (health, health));
        game.bots.clear();
        game.spawn(3, vec2(0., 2.), 0);
        let hp = game.bots[0].hp;
        game.orbs.push(Orb {
            pos: vec3(1., EYE, 7.),
            dir: Vec3::Z * 6.,
            returned: false,
        });
        press(&mut game, X);
        assert_eq!(game.bots[0].hp, hp - blast);
        let shot = &game.orbs[0];
        assert!(shot.returned && shot.dir.x < 0. && shot.dir.z < 0.);
        for _ in 0..20 {
            game.projectiles(STEP);
        }
        assert!(game.orbs.is_empty());
        assert_eq!(game.bots[0].hp, hp - blast - returned);
        game.fire();
        assert_eq!(game.fire_cd, fire);
        press(&mut game, B);
        assert_eq!(game.dash_cd, dash);
    }
}

#[test]
fn enemies_need_sight_to_attack_and_cover_stops_fast_projectiles() {
    let mut game = arena();
    game.walls.push([0., -3., 1., 1.]);
    game.spawn(1, vec2(0., -6.), 0);
    game.bots[0].timer = 0.;
    game.enemies(STEP);
    assert!(game.orbs.is_empty());
    game.orbs.push(Orb {
        pos: vec3(0., EYE, -6.),
        dir: Vec3::Z * 6.,
        returned: false,
    });
    game.projectiles(1.);
    assert!(game.orbs.is_empty() && game.hp == game.max_hp);
}

#[test]
fn enemy_volleys_telegraph_and_damage_once_even_if_shots_overlap() {
    for (kind, count) in [(0, 1), (1, 1), (2, 3), (3, 5)] {
        let mut game = arena();
        game.stage = 2;
        game.spawn(kind, vec2(0., -6.), 0);
        game.bots[0].timer = STEP * 1.5;
        game.enemies(STEP);
        assert!(game.bots[0].charging() && game.orbs.is_empty());
        game.enemies(STEP);
        assert_eq!(game.orbs.len(), count);
        assert!(!game.bots[0].charging());
        assert!(game
            .orbs
            .iter()
            .all(|shot| !shot.returned && shot.dir.z > 0.));
        for _ in 0..90 {
            game.projectiles(STEP);
        }
        assert_eq!(game.hp, 85, "enemy {kind}");
        game.hurt(Vec2::Y, 14);
        assert_eq!(game.hp, 85);
    }
}

#[test]
fn boss_escalates_once_per_threshold_and_summons_reinforcements() {
    let mut game = arena();
    game.stage = 2;
    game.wave = 2;
    game.spawn(3, vec2(0., -6.), 0);
    for (hp, phase, count) in [(600, 0, 5), (599, 1, 7), (300, 1, 7), (299, 2, 9)] {
        game.bots[0].hp = hp;
        game.enemies(STEP);
        game.bots[0].timer = 0.;
        game.enemies(STEP);
        assert_eq!(game.boss_phase, phase);
        assert_eq!(game.bots.len(), 1 + 2 * phase);
        assert_eq!(game.orbs.len(), count);
        game.orbs.clear();
    }
}

#[test]
fn letters_respect_cover_expire_and_cap_recovery() {
    let mut game = arena();
    game.walls.push([0., -1.5, 0.5, 0.5]);
    game.spawn(2, vec2(0., -3.), 0);
    game.damage(0, 115, false);
    assert_eq!(game.loot.len(), 1);
    game.loot.push(Loot {
        at: game.player,
        life: STEP,
    });
    let score = game.score;
    game.hp = 96;
    game.energy = 95.;
    game.collect(STEP);
    assert_eq!((game.hp, game.energy, game.score), (96, 95., score));
    assert_eq!(game.loot[0].at, vec2(0., -3.));
    game.walls.clear();
    for _ in 0..30 {
        game.collect(STEP);
    }
    assert_eq!((game.hp, game.energy, game.score), (100, 100., score + 80));
    assert!(game.loot.is_empty());
}

#[test]
fn last_hit_clears_incoming_fire_and_held_fire_cannot_pick_a_perk() {
    let mut game = arena();
    game.wave = ROUTES[0].len() - 1;
    game.spawn(0, vec2(0., -5.), 0);
    game.bots[0].hp = 17;
    game.orbs.push(Orb {
        pos: vec3(0., EYE, -3.),
        dir: Vec3::Z * 5.4,
        returned: false,
    });
    let held = frame(&[A]);
    let mut last = 0;
    for _ in 0..15 {
        game.update(Pad::read(&held, &mut last), STEP);
    }
    assert!(game.wait > 0. && game.bots.is_empty() && game.orbs.is_empty());
    let score = game.score;
    for _ in 0..120 {
        game.update(Pad::read(&held, &mut last), STEP);
    }
    assert_eq!(game.screen, Screen::Perk);
    assert_eq!(game.perks, [false; 4]);
    assert_eq!(game.score, score + 7 * game.max_hp);
    game.update(Pad::read(&Frame::default(), &mut last), STEP);
    game.update(Pad::read(&held, &mut last), STEP);
    assert_eq!((game.screen, game.stage, game.wave), (Screen::Play, 1, 0));
    assert_eq!(game.perks, [true, false, false, false]);
}

#[test]
fn defeat_after_the_boss_restores_the_route_checkpoint_on_retry() {
    let mut game = Game::new(Settings::default());
    game.perks = [false, true, true, false];
    game.score = 12000;
    game.delivered = 30;
    game.begin(2);
    game.bots.clear();
    game.wave = 2;
    game.spawn_wave();
    game.damage(0, 601, false);
    game.enemies(STEP);
    game.enemies(STEP);
    game.damage(0, 299, true);
    assert!(game.defeated_boss && game.boss_phase == 2);
    for _ in 0..60 * 60 {
        game.update(Pad::default(), STEP);
        if game.screen == Screen::Lost {
            break;
        }
    }
    assert_eq!((game.screen, game.hp), (Screen::Lost, 0));
    let best = game.score;
    assert!(game.changed && best > 12000 && game.prefs.best == best);
    press(&mut game, A);
    assert_eq!((game.screen, game.stage, game.wave), (Screen::Play, 2, 0));
    assert_eq!(
        (game.score, game.delivered, game.prefs.best),
        (12000, 30, best)
    );
    assert_eq!(game.perks, [false, true, true, false]);
    assert_eq!((game.hp, game.energy, game.chain), (140, 100., 0));
    assert!(!game.defeated_boss && game.boss_phase == 0);
    assert!(game.orbs.is_empty() && game.loot.is_empty() && game.hurt == 0.);
    assert_eq!(game.bots.len(), ROUTES[2][0].len());
}

#[test]
fn a_stranded_heavy_rounds_the_crate_even_when_the_player_stays_still() {
    let mut game = Game::new(Settings::default());
    game.begin(2);
    game.bots.clear();
    game.spawn(2, vec2(9.711, -1.711), 0);
    for _ in 0..600 {
        game.update(Pad::default(), STEP);
        if !game.orbs.is_empty() {
            return;
        }
    }
    panic!("No attack after ten seconds at {:?}", game.bots[0].at);
}

#[test]
fn boss_ward_blocks_direct_fire_but_can_be_countered() {
    let mut game = arena();
    game.stage = 2;
    game.wave = 2;
    game.spawn(3, vec2(0., -5.), 0);
    game.damage(0, 305, false);
    game.update(Pad::default(), STEP);
    assert!(game.ward > 3. && game.energy == 100.);
    game.fire();
    assert_eq!(game.bots[0].hp, 595);
    for _ in 0..60 {
        game.update(Pad::default(), STEP);
    }
    assert_eq!(game.orbs.len(), 7);
    press(&mut game, X);
    assert!(game.orbs.iter().all(|shot| shot.returned));
    assert!(game.bots[0].hp < 595);
}

#[test]
fn lethal_damage_takes_priority_over_pickups() {
    let mut game = arena();
    game.spawn(0, vec2(0., -5.), 0);
    game.hp = 1;
    game.loot.push(Loot {
        at: game.player,
        life: 5.,
    });
    game.orbs.push(Orb {
        pos: space(game.player, EYE),
        dir: Vec3::Z,
        returned: false,
    });
    game.update(Pad::default(), STEP);
    assert_eq!((game.hp, game.screen), (0, Screen::Lost));
}

#[test]
fn advancing_from_spawn_can_recover_the_hidden_heavy_on_star_reef() {
    let mut game = Game::new(Settings::default());
    game.begin(2);
    game.wave = 1;
    game.bots.clear();
    game.spawn(2, vec2(9.711, -1.711), 0);
    assert!(!visible(&game.walls, game.player, game.bots[0].at));
    let mut last = 0;
    for tick in 0..60 * 8 {
        let pad = Pad::read(&pilot(&game, tick, [0, 0]), &mut last);
        game.update(pad, STEP);
        if game.bots.is_empty() {
            break;
        }
    }
    assert_eq!((game.wave, game.delivered), (1, 1));
}

fn delivery(choices: [i32; 2]) -> Vec<(usize, i32, i32, i32)> {
    let mut game = Game::new(Settings::default());
    let mut last = 0;
    let mut waves = [0; 3];
    let mut checkpoints = Vec::new();
    for tick in 0..60 * 180 {
        let pad = Pad::read(&pilot(&game, tick, choices), &mut last);
        let playing = game.screen == Screen::Play;
        game.update(pad, STEP);
        if game.screen == Screen::Play && game.wave == waves[game.stage] {
            assert_eq!(game.stage, checkpoints.len());
            assert_eq!(
                game.bots.iter().map(|bot| bot.kind).collect::<Vec<_>>(),
                ROUTES[game.stage][game.wave]
            );
            waves[game.stage] += 1;
        }
        if playing && game.screen != Screen::Play {
            assert!(
                matches!(game.screen, Screen::Perk | Screen::Won),
                "route {} wave {} ended in {:?} at tick {tick}",
                game.stage,
                game.wave,
                game.screen
            );
            checkpoints.push((tick, game.hp, game.score, game.delivered));
        }
        if game.screen == Screen::Won {
            assert_eq!(waves, [3, 4, 3]);
            assert_eq!(checkpoints.len(), 3);
            assert!(game.defeated_boss && game.bots.is_empty() && game.orbs.is_empty());
            assert!(game.hp > 0 && game.delivered >= 43);
            assert!(game.changed && game.score == game.prefs.best);
            assert!(game.perks[choices[0] as usize] && game.perks[2 + choices[1] as usize]);
            return checkpoints;
        }
    }
    panic!(
        "stalled on route {} wave {} with perks {choices:?}",
        game.stage, game.wave
    );
}

#[test]
fn pad_only_delivery_clears_all_routes_with_either_choice_and_repeats_exactly() {
    for choices in [[0, 0], [0, 1], [1, 0], [1, 1]] {
        let checkpoints = delivery(choices);
        assert_eq!(checkpoints, delivery(choices), "perks {choices:?}");
    }
}
