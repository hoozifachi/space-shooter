use bevy::prelude::*;

use crate::{GameState, game::main_menu::MainMenuText};

#[derive(Component)]
pub struct PauseMenuText;

pub fn spawn_pause_menu(mut commands: Commands) {
    let text_font = TextFont {
        font_size: FontSize::Px(50.0),
        ..default()
    };

    commands.spawn((
        Text2d::new("Paused"),
        text_font.clone(),
        Transform::from_translation(Vec3::new(0.0, 100.0, 0.0)),
        PauseMenuText,
    ));

    commands.spawn((Text2d::new("space to continue"), PauseMenuText));
}

pub fn continue_game(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    text_query: Query<Entity, With<PauseMenuText>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        for entity in &text_query {
            commands.entity(entity).despawn();
        }
        next_state.set(GameState::Playing);
        info!("continue");
    }
}
