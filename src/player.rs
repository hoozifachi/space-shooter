use bevy::{prelude::*, window::PrimaryWindow};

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
                    (player_input, keep_on_screen, animate_player)
                        .run_if(in_state(GameState::Playing)),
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
    asset_server: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    player: Query<&Player>,
) {
    if let Ok(_) = player.single() {
        return;
    }

    let texture = asset_server.load("ship.png");
    let layout = TextureAtlasLayout::from_grid(UVec2::new(16, 24), 2, 5, None, None);
    let texture_atlas_layout = texture_atlas_layouts.add(layout);

    commands.spawn((
        Sprite::from_atlas_image(
            texture,
            TextureAtlas {
                layout: texture_atlas_layout,
                index: 1,
            },
        ),
        Transform::from_scale(Vec3::splat(2.0)),
        Player,
        Collider,
        Velocity::default(),
        AnimationIndices { first: 0, last: 1 },
        AnimationTimer(Timer::from_seconds(0.1, TimerMode::Repeating)),
    ));
}

#[derive(Component, Clone, Copy)]
struct AnimationIndices {
    first: usize,
    last: usize,
}

#[derive(Component, Deref, DerefMut)]
struct AnimationTimer(Timer);

fn animate_player(
    time: Res<Time>,
    mut query: Query<(&AnimationIndices, &mut AnimationTimer, &mut Sprite)>,
) {
    for (indices, mut timer, mut sprite) in &mut query {
        timer.tick(time.delta());

        if timer.just_finished()
            && let Some(atlas) = &mut sprite.texture_atlas
        {
            atlas.index = if atlas.index >= indices.last {
                indices.first
            } else {
                atlas.index + 1
            }
        }
    }
}

fn player_input(
    mut player_velocity: Single<&mut Velocity, With<Player>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut animation_query: Query<
        (&mut AnimationIndices, &mut AnimationTimer, &mut Sprite),
        With<Player>,
    >,
) {
    let Ok((mut animation_indices, mut animation_timer, mut animation_sprite)) =
        animation_query.single_mut()
    else {
        return;
    };

    if keyboard.just_pressed(KeyCode::Escape) {
        info!("pause");
        next_state.set(GameState::Pause);
        return;
    }

    let mut dir = Vec2::ZERO;
    *animation_indices = AnimationIndices { first: 0, last: 1 };
    animation_timer.reset();
    if let Some(atlas) = &mut animation_sprite.texture_atlas {
        atlas.index = animation_indices.first;
    }

    if keyboard.pressed(KeyCode::ArrowRight) {
        dir.x += 1.0;
        *animation_indices = AnimationIndices { first: 8, last: 9 };
        animation_timer.reset();
        if let Some(atlas) = &mut animation_sprite.texture_atlas {
            atlas.index = animation_indices.first;
        }
    }
    if keyboard.pressed(KeyCode::ArrowLeft) {
        dir.x -= 1.0;
        *animation_indices = AnimationIndices { first: 4, last: 5 };
        animation_timer.reset();
        if let Some(atlas) = &mut animation_sprite.texture_atlas {
            atlas.index = animation_indices.first;
        }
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
