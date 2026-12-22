use bevy::prelude::*;

use crate::{GameState, game_assets::GameAssets};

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
    ));
}

pub fn continue_game(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    text_query: Query<Entity, With<PauseMenuText>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        for entity in &text_query {
            commands.entity(entity).despawn();
        }
        next_state.set(GameState::Playing);
        info!("continue");
    }
}
