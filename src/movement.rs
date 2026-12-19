use bevy::prelude::*;

use crate::GameState;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            move_entities.run_if(not(in_state(GameState::Pause))),
        );
    }
}

#[derive(Component, Default)]
pub struct Velocity(pub Vec2);

fn move_entities(mut query: Query<(&mut Transform, &Velocity)>, time: Res<Time>) {
    for (mut transform, velocity) in query.iter_mut() {
        transform.translation += velocity.0.extend(0.0) * time.delta_secs();
    }
}
