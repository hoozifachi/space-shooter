use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    GameState,
    animation::{AnimationIndices, AnimationTimer},
    collision::Collider,
    game_assets::GameAssets,
    movement::Velocity,
};

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (spawn_enemy, despawn_off_screen).run_if(in_state(GameState::Playing)),
        );
    }
}

#[derive(Component)]
pub struct Enemy;

fn spawn_enemy(
    mut commands: Commands,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    window: Single<&Window, With<PrimaryWindow>>,
    game_assets: Res<GameAssets>,
) {
    // spawn enemy 5% of the time
    if fastrand::u16(0..=100) >= 95 {
        let top = window.resolution.height() / 2.0;
        let half_width = window.resolution.width() / 2.0;

        let size = fastrand::u32(1..=4);
        let speed = fastrand::u32(50..=150);
        let x = (fastrand::f32() * 2.0 - 1.0) * half_width; // between -half_width and half_width
        let layout =
            TextureAtlasLayout::from_grid(UVec2::new(16, 16), 2, 1, Some(UVec2::new(1, 0)), None);
        let texture_atlas_layout = texture_atlas_layouts.add(layout);

        commands.spawn((
            Enemy,
            Transform::from_translation(Vec3::new(x, top, 0.0))
                .with_scale(Vec3::splat(size as f32)),
            Velocity(Vec2::new(0.0, -(speed as f32))),
            Sprite::from_atlas_image(
                game_assets.enemy_image.clone(),
                TextureAtlas {
                    layout: texture_atlas_layout,
                    index: 0,
                },
            ),
            AnimationIndices { first: 0, last: 1 },
            AnimationTimer(Timer::from_seconds(0.1, TimerMode::Repeating)),
            Collider,
            DespawnOnExit(GameState::GameOver),
        ));
    }
}

fn despawn_off_screen(
    enemy_query: Query<(Entity, &Transform), With<Enemy>>,
    mut commands: Commands,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    for (entity, transform) in enemy_query.iter() {
        if transform.translation.y + 64.0 < -window.height() / 2.0 {
            commands.entity(entity).despawn();
        }
    }
}
