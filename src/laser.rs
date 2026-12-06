use bevy::{color::palettes::css::RED, prelude::*, window::PrimaryWindow};

use crate::{
    collision::{Collider, Collision},
    enemy::Enemy,
    movement::Velocity,
    player::Player,
    score::Scored,
};

const LASER_SIZE: f32 = 5.0;
const LASER_SPEED: f32 = 400.0;

pub struct LaserPlugin;

impl Plugin for LaserPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (fire_laser, despawn_off_screen))
            .add_observer(on_laser_hit_enemy);
    }
}

#[derive(Component)]
struct Laser;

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

fn on_laser_hit_enemy(
    on: On<Collision>,
    enemies: Query<Entity, With<Enemy>>,
    player: Query<Entity, With<Laser>>,
    mut commands: Commands,
) {
    if let (Ok(laser_entity), Ok(enemy_entity)) = (player.get(on.entity), enemies.get(on.other)) {
        commands.entity(laser_entity).despawn();
        commands.entity(enemy_entity).despawn();
        commands.trigger(Scored { amount: 1 });
    }
}

fn despawn_off_screen(
    laser_query: Query<(Entity, &Transform), With<Laser>>,
    mut commands: Commands,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    for (entity, transform) in laser_query.iter() {
        if transform.translation.y - 64.0 > window.height() / 2.0 {
            commands.entity(entity).despawn();
        }
    }
}
