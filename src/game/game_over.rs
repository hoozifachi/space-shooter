use bevy::prelude::*;

use crate::{GameState, enemy::Enemy, game_assets::GameAssets, score::Score};

#[derive(Component)]
pub struct GameOverText;

pub fn spawn_game_over_menu(mut commands: Commands, game_assets: Res<GameAssets>) {
    commands.spawn((
        Text2d::new("GAME OVER"),
        TextFont {
            font: game_assets.font.clone().into(),
            font_size: FontSize::Px(64.0),
            ..default()
        },
        Transform::from_translation(Vec3::new(0.0, 100.0, 0.0)),
        GameOverText,
        DespawnOnExit(GameState::GameOver),
    ));

    commands.spawn((
        Text2d::new("space for Main Menu"),
        TextFont {
            font: game_assets.font.clone().into(),
            font_size: FontSize::Px(40.0),
            ..default()
        },
        GameOverText,
        DespawnOnExit(GameState::GameOver),
    ));
}

pub fn start_main_menu(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    enemy_query: Query<Entity, With<Enemy>>,
    mut score: ResMut<Score>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        for enemy_entity in &enemy_query {
            commands.entity(enemy_entity).despawn();
        }

        score.0 = 0;

        next_state.set(GameState::MainMenu);
    }
}
