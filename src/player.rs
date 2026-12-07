use bevy::{color::palettes::css::YELLOW, prelude::*, window::PrimaryWindow};

use crate::{
    GameState,
    collision::{Collider, Collision, GameOverText},
    enemy::Enemy,
    movement::Velocity,
    score::Score,
};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Playing), spawn_player)
            .add_systems(
                Update,
                (
                    (player_input, keep_on_screen).run_if(in_state(GameState::Playing)),
                    reset_game.run_if(in_state(GameState::GameOver)),
                ),
            )
            .add_observer(on_player_hit_enemy);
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
    player: Query<&Player>,
) {
    if let Ok(_) = player.single() {
        return;
    }

    let player = meshes.add(Circle::new(PLAYER_RADIUS));
    let material = materials.add(ColorMaterial::from_color(YELLOW));

    commands.spawn((
        Mesh2d(player),
        MeshMaterial2d(material),
        Player,
        Collider,
        Velocity::default(),
    ));
}

fn player_input(
    mut player_velocity: Single<&mut Velocity, With<Player>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        info!("pause");
        next_state.set(GameState::Pause);
        return;
    }

    let mut dir = Vec2::ZERO;

    if keyboard.pressed(KeyCode::ArrowRight) {
        dir.x += 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowLeft) {
        dir.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowUp) {
        dir.y += 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowDown) {
        dir.y -= 1.0;
    }

    player_velocity.0 = dir.normalize_or_zero() * PLAYER_SPEED;
}

fn keep_on_screen(
    mut player_transform: Single<&mut Transform, With<Player>>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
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
    mut score: ResMut<Score>,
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

        score.0 = 0;

        next_state.set(GameState::Playing);
    }
}

fn on_player_hit_enemy(
    on: On<Collision>,
    enemies: Query<Entity, With<Enemy>>,
    player: Query<Entity, With<Player>>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if let (Ok(player_entity), Ok(enemy_entity)) = (player.get(on.entity), enemies.get(on.other)) {
        commands.entity(player_entity).despawn();
        commands.entity(enemy_entity).despawn();

        next_state.set(GameState::GameOver);
    }
}
