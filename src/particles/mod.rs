use bevy::{prelude::*, sprite_render::Material2dPlugin};

use crate::{GameState, particles::material::ParticleMaterial};

pub mod components;
pub mod material;
pub mod systems;

pub struct ParticlesPlugin;

pub use systems::*;

impl Plugin for ParticlesPlugin {
    fn build(&self, app: &mut App) {
        info!("Initializing ParticlesPlugin");
        app.add_plugins(Material2dPlugin::<ParticleMaterial>::default())
            .add_systems(
                Update,
                (update_emitters, update_particles, cleanup_finished_emitters)
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(OnEnter(GameState::GameOver), cleanup_particles);
        info!("ParticlePlugin initialized");
    }
}
