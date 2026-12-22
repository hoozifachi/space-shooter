use bevy::prelude::*;

use crate::{
    GameState,
    enemy::Enemy,
    game_assets::GameAssets,
    score::{HighScoreText, Score, ScoreText},
};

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
    ));

    commands.spawn((
        Text2d::new("space for Main Menu"),
        TextFont {
            font: game_assets.font.clone().into(),
            font_size: FontSize::Px(40.0),
            ..default()
        },
        GameOverText,
    ));
}

pub fn start_main_menu(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    text_query: Query<Entity, With<GameOverText>>,
    enemy_query: Query<Entity, With<Enemy>>,
    mut score: ResMut<Score>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        for text_entity in &text_query {
            commands.entity(text_entity).despawn();
        }

        for enemy_entity in &enemy_query {
            commands.entity(enemy_entity).despawn();
        }

        score.0 = 0;

        next_state.set(GameState::MainMenu);
    }
}

pub fn remove_score_text(
    mut commands: Commands,
    score_query: Query<Entity, (With<ScoreText>, Without<HighScoreText>)>,
    high_score_query: Query<Entity, (With<HighScoreText>, Without<ScoreText>)>,
) {
    if let Ok(score_entity) = score_query.single() {
        commands.entity(score_entity).despawn();
    }
    if let Ok(high_score_entity) = high_score_query.single() {
        commands.entity(high_score_entity).despawn();
    }
}
