use bevy::prelude::*;

use crate::GameState;

#[derive(Component)]
pub struct MainMenuText;

pub fn spawn_main_menu(mut commands: Commands) {
    let text_font = TextFont {
        font_size: FontSize::Px(50.0),
        ..default()
    };

    commands.spawn((
        Text2d::new("SPACE SHOOTER"),
        text_font.clone(),
        Transform::from_translation(Vec3::new(0.0, 100.0, 0.0)),
        MainMenuText,
    ));

    commands.spawn((Text2d::new("space to start"), MainMenuText));
    commands.spawn((
        Text2d::new("escape to end"),
        Transform::from_translation(Vec3::new(0.0, -35.0, 0.0)),
        MainMenuText,
    ));
}

pub(crate) fn start_game(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    text_query: Query<Entity, With<MainMenuText>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut exit: MessageWriter<AppExit>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        for entity in &text_query {
            commands.entity(entity).despawn();
            next_state.set(GameState::Playing);
        }
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}
