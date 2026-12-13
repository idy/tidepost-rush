use crate::game::*;
use gizlet_device_input::{Button, Button::*, Frame};
use glam::vec2;

pub fn frame(buttons: &[Button]) -> Frame {
    let mut frame = Frame::default();
    for &button in buttons {
        frame.mapped.buttons[button as usize] = true;
    }
    frame
}

pub fn pilot(game: &Game, tick: usize, choices: [i32; 2]) -> Frame {
    match game.screen {
        Screen::Home => frame(&[A]),
        Screen::Perk if game.menu != choices[game.stage] => frame(&[Down]),
        Screen::Perk => frame(&[Start]),
        Screen::Play => {
            let mut input = frame(&[A]);
            let travel = (vec2(0., 3.) - game.player).clamp_length_max(1.);
            let ahead = forward(game.yaw);
            input.mapped.sticks[0] = (travel.dot(ahead.perp()), -travel.dot(ahead));
            input.mapped.buttons[Y as usize] = game.focus.is_none() && tick.is_multiple_of(15);
            let nearby = game.bots.iter().filter(|bot| {
                bot.at.distance(game.player) < 8. && visible(&game.walls, game.player, bot.at)
            });
            input.mapped.buttons[X as usize] = game.energy >= 100.
                && (game.orbs.iter().any(|shot| !shot.returned) || nearby.count() >= 2);
            input
        }
        screen => panic!(
            "unexpected {screen:?} on route {} wave {}",
            game.stage, game.wave
        ),
    }
}
