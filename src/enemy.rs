use bevy::{
    camera::primitives::Aabb, color::palettes::css::GREEN, prelude::*, window::PrimaryWindow,
};

use crate::{GameState, player::Player};

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                spawn_enemy,
                move_enemy,
                despawn_off_screen,
                check_collisions,
            )
                .run_if(in_state(GameState::Playing)),
        );
    }
}

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
struct Velocity(Vec2);

#[derive(Component)]
pub struct Collider;

#[derive(Component)]
pub struct GameOverText;

fn spawn_enemy(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    // spawn enemy 5% of the time
    if fastrand::u16(0..=100) >= 95 {
        let top = window.resolution.height() / 2.0;
        let half_width = window.resolution.width() / 2.0;

        let size = fastrand::u32(16..=64);
        let speed = fastrand::u32(50..=150);
        let x = (fastrand::f32() * 2.0 - 1.0) * half_width; // between -half_width and half_width
        let enemy = meshes.add(Rectangle::new(size as f32, size as f32));
        let color = materials.add(ColorMaterial::from_color(GREEN));

        commands.spawn((
            Enemy,
            Transform::from_translation(Vec3::new(x, top, 0.0)),
            Velocity(Vec2::new(0.0, -(speed as f32))),
            Mesh2d(enemy),
            MeshMaterial2d(color),
            Collider,
        ));
    }
}

fn move_enemy(mut enemy_query: Query<(&mut Transform, &Velocity), With<Enemy>>, time: Res<Time>) {
    for (mut transform, velocity) in enemy_query.iter_mut() {
        transform.translation += velocity.0.extend(0.0) * time.delta_secs();
    }
}

fn despawn_off_screen(
    enemy_query: Query<(Entity, &Transform), With<Enemy>>,
    mut commands: Commands,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    for (entity, transform) in enemy_query.iter() {
        if transform.translation.y - 64.0 < -window.height() / 2.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn check_collisions(
    player_query: Query<(Entity, &Aabb, &GlobalTransform), (With<Mesh2d>, With<Player>)>,
    enemy_query: Query<(Entity, &Aabb, &GlobalTransform), (With<Mesh2d>, With<Enemy>)>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let Ok((player_entity, player_aabb, player_transform)) = player_query.single() else {
        return;
    };

    let player_bounds = to_aabb2d(player_aabb, player_transform);

    for (enemy_entity, enemy_aabb, enemy_transform) in enemy_query.iter() {
        let enemy_bounds = to_aabb2d(enemy_aabb, enemy_transform);

        if player_bounds.intersects(&enemy_bounds) {
            commands.entity(player_entity).despawn();
            commands.entity(enemy_entity).despawn();

            commands.spawn((Text2d::new("GAME OVER"), GameOverText));
            next_state.set(GameState::GameOver);
        }
    }
}

fn to_aabb2d(aabb: &Aabb, global_transform: &GlobalTransform) -> Aabb2d {
    let (scale, _, translation) = global_transform.to_scale_rotation_translation();

    // Account for off-center mesh origins (aabb.center) and scale
    let world_center = translation.xy() + (aabb.center.xy() * scale.xy());
    let world_half_size = aabb.half_extents.xy() * scale.xy();

    // If the entity rotates, wrap the rotated bounds in and axis-aligned box
    Aabb2d::new(world_center, world_half_size)
}
