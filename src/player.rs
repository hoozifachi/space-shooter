use bevy::{color::palettes::css::YELLOW, prelude::*, window::PrimaryWindow};

use crate::{
    GameState,
    collision::{Collider, GameOverText},
    enemy::Enemy,
};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Playing), spawn_player)
            .add_systems(
                Update,
                (
                    move_player,
                    reset_game.run_if(in_state(GameState::GameOver)),
                ),
            );
    }
}

const PLAYER_SPEED: f32 = 200.0;
const PLAYER_RADIUS: f32 = 32.0;

#[derive(Component)]
pub struct Player;

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let player = meshes.add(Circle::new(PLAYER_RADIUS));
    let material = materials.add(ColorMaterial::from_color(YELLOW));

    commands.spawn((Mesh2d(player), MeshMaterial2d(material), Player, Collider));
}

fn move_player(
    mut player_transform: Single<&mut Transform, With<Player>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    if keyboard.pressed(KeyCode::ArrowRight) {
        player_transform.translation.x += PLAYER_SPEED * time.delta_secs();
    }
    if keyboard.pressed(KeyCode::ArrowLeft) {
        player_transform.translation.x -= PLAYER_SPEED * time.delta_secs();
    }
    if keyboard.pressed(KeyCode::ArrowUp) {
        player_transform.translation.y += PLAYER_SPEED * time.delta_secs();
    }
    if keyboard.pressed(KeyCode::ArrowDown) {
        player_transform.translation.y -= PLAYER_SPEED * time.delta_secs();
    }

    // Keep player on screen
    player_transform.translation.x = player_transform.translation.x.clamp(
        -window.resolution.width() / 2.0 + PLAYER_RADIUS,
        window.resolution.width() / 2.0 - PLAYER_RADIUS,
    );
    player_transform.translation.y = player_transform.translation.y.clamp(
        -window.resolution.height() / 2.0 + PLAYER_RADIUS,
        window.resolution.height() / 2.0 - PLAYER_RADIUS,
    );
}

fn reset_game(
    text_query: Query<Entity, With<GameOverText>>,
    enemy_query: Query<Entity, With<Enemy>>,
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let Ok(entity) = text_query.single() else {
        return;
    };

    if keyboard.just_pressed(KeyCode::Space) {
        commands.entity(entity).despawn();

        // Clear enemies
        for entity in &enemy_query {
            commands.entity(entity).despawn();
        }

        next_state.set(GameState::Playing);
    }
}
