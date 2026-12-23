pub mod game_over;
pub mod main_menu;
mod pause_menu;

use bevy::prelude::*;

use crate::{GameState, game::main_menu::button_system};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        // Main Menu screen
        app.add_systems(OnEnter(GameState::MainMenu), main_menu::spawn_main_menu)
            .add_systems(
                Update,
                main_menu::start_game.run_if(in_state(GameState::MainMenu)),
            )
            // Game over screen
            .add_systems(
                OnEnter(GameState::GameOver),
                game_over::spawn_game_over_menu,
            )
            .add_systems(
                Update,
                (
                    game_over::start_main_menu.run_if(in_state(GameState::GameOver)),
                    button_system,
                ),
            )
            .add_systems(OnExit(GameState::GameOver), game_over::remove_score_text)
            // Pause screen
            .add_systems(OnEnter(GameState::Pause), pause_menu::spawn_pause_menu)
            .add_systems(
                Update,
                pause_menu::continue_game.run_if(in_state(GameState::Pause)),
            );
    }
}
