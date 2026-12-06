use bevy::{color::palettes::css::RED, prelude::*};

use crate::{
    collision::{Collider, Collision},
    enemy::Enemy,
    player::Player,
};

const LASER_SIZE: f32 = 5.0;
const LASER_SPEED: f32 = 400.0;

pub struct LaserPlugin;

impl Plugin for LaserPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (fire_laser, move_laser))
            .add_observer(on_laser_hit_enemy);
    }
}

#[derive(Component)]
struct Laser;

#[derive(Component)]
struct Velocity(Vec2);

fn fire_laser(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    player_query: Query<&Transform, With<Player>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    if keyboard.just_pressed(KeyCode::Space) {
        let shape = meshes.add(Circle::new(LASER_SIZE));
        let material = materials.add(ColorMaterial::from_color(RED));

        commands.spawn((
            Transform::from_translation(player_transform.translation),
            Velocity(Vec2::new(0.0, LASER_SPEED)),
            Mesh2d(shape),
            MeshMaterial2d(material),
            Laser,
            Collider,
        ));
    }
}

fn move_laser(mut laser_query: Query<(&mut Transform, &Velocity), With<Laser>>, time: Res<Time>) {
    for (mut transform, velocity) in laser_query.iter_mut() {
        transform.translation += velocity.0.extend(0.0) * time.delta_secs();
    }
}

fn on_laser_hit_enemy(
    on: On<Collision>,
    enemies: Query<Entity, With<Enemy>>,
    player: Query<Entity, With<Laser>>,
    mut commands: Commands,
) {
    if let (Ok(laser_entity), Ok(enemy_entity)) = (player.get(on.entity), enemies.get(on.other)) {
        commands.entity(laser_entity).despawn();
        commands.entity(enemy_entity).despawn();
    }
}
