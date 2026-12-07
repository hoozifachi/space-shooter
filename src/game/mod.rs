mod game_over;
pub mod main_menu;

use bevy::prelude::*;

use crate::GameState;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::MainMenu), main_menu::spawn_main_menu)
            .add_systems(
                OnEnter(GameState::GameOver),
                game_over::spawn_game_over_menu,
            )
            .add_systems(
                Update,
                main_menu::start_game.run_if(in_state(GameState::MainMenu)),
            )
            .add_systems(
                Update,
                game_over::start_main_menu.run_if(in_state(GameState::GameOver)),
            )
            .add_systems(OnExit(GameState::GameOver), game_over::remove_score_text);
    }
}
