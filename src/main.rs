mod collision;
mod enemy;
mod laser;
mod movement;
mod player;
mod score;

use bevy::prelude::*;

use crate::{
    collision::CollisionPlugin, enemy::EnemyPlugin, laser::LaserPlugin, movement::MovementPlugin,
    player::PlayerPlugin, score::ScorePlugin,
};

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    Playing,
    GameOver,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(PlayerPlugin)
        .add_plugins(EnemyPlugin)
        .add_plugins(CollisionPlugin)
        .add_plugins(LaserPlugin)
        .add_plugins(MovementPlugin)
        .add_plugins(ScorePlugin)
        .add_systems(Startup, setup)
        .init_state::<GameState>()
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}
