use bevy::{camera::primitives::Aabb, prelude::*};

use crate::GameState;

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

#[derive(EntityEvent)]
pub struct Collision {
    #[event_target]
    pub entity: Entity,
    pub other: Entity,
}

fn check_collisions(
    mut commands: Commands,
    colliders: Query<(Entity, &Aabb, &GlobalTransform), (With<Mesh2d>, With<Collider>)>,
) {
    let mut combinations = colliders.iter_combinations();

    while let Some(
        [
            (entity_a, aabb_a, transform_a),
            (entity_b, aabb_b, transform_b),
        ],
    ) = combinations.fetch_next()
    {
        let bounds_a = to_aabb2d(aabb_a, transform_a);
        let bounds_b = to_aabb2d(aabb_b, transform_b);

        if bounds_a.intersects(&bounds_b) {
            commands.trigger(Collision {
                entity: entity_a,
                other: entity_b,
            });
            commands.trigger(Collision {
                entity: entity_b,
                other: entity_a,
            });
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
