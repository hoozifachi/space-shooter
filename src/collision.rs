use bevy::{camera::primitives::Aabb, prelude::*};

use crate::{GameState, enemy::Enemy, player::Player};

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            check_collisions.run_if(in_state(GameState::Playing)),
        );
    }
}

#[derive(Component)]
pub struct Collider;

#[derive(Component)]
pub struct GameOverText;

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
