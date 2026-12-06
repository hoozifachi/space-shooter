use bevy::{color::palettes::css::GREEN, prelude::*, window::PrimaryWindow};

use crate::{GameState, collision::Collider};

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (spawn_enemy, move_enemy, despawn_off_screen).run_if(in_state(GameState::Playing)),
        );
    }
}

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
struct Velocity(Vec2);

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
