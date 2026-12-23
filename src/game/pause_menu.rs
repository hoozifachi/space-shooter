use bevy::prelude::*;

use crate::{
    GameState::{self, GameOver},
    game_assets::GameAssets,
};

#[derive(Component)]
pub struct PauseMenuText;

pub fn spawn_pause_menu(mut commands: Commands, game_assets: Res<GameAssets>) {
    commands.spawn((
        Text2d::new("Paused"),
        TextFont {
            font: game_assets.font.clone().into(),
            font_size: FontSize::Px(64.0),
            ..default()
        },
        Transform::from_translation(Vec3::new(0.0, 100.0, 50.0)),
        PauseMenuText,
        DespawnOnExit(GameState::Pause),
    ));

    commands.spawn((
        Text2d::new("escape to continue"),
        TextFont {
            font: game_assets.font.clone().into(),
            font_size: FontSize::Px(35.0),
            ..default()
        },
        Transform::from_translation(Vec3::new(0.0, 0.0, 50.0)),
        PauseMenuText,
        DespawnOnExit(GameState::Pause),
    ));
}

pub fn continue_game(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(GameState::Playing);
        info!("continue");
    }
}
