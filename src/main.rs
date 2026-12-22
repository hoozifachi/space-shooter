mod animation;
mod audio;
mod background;
mod collision;
mod enemy;
mod game;
mod game_assets;
mod laser;
mod movement;
mod particles;
mod player;
mod score;

use bevy::{
    prelude::*,
    settings::{SaveSettingsSync, SettingsPlugin},
    window::WindowCloseRequested,
};

use crate::{
    animation::GameAnimationPlugin, audio::AudioPlugin, background::BackgroundPlugin,
    collision::CollisionPlugin, enemy::EnemyPlugin, game::GamePlugin,
    game_assets::GameAssetsPlugin, laser::LaserPlugin, movement::MovementPlugin,
    particles::ParticlesPlugin, player::PlayerPlugin, score::ScorePlugin,
};

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    Loading,
    MainMenu,
    Playing,
    Pause,
    GameOver,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(GameAssetsPlugin)
        .add_plugins(PlayerPlugin)
        .add_plugins(EnemyPlugin)
        .add_plugins(CollisionPlugin)
        .add_plugins(LaserPlugin)
        .add_plugins(MovementPlugin)
        .add_plugins(ScorePlugin)
        .add_plugins(GamePlugin)
        .add_plugins(BackgroundPlugin)
        .add_plugins(SettingsPlugin::new("hoozifachi.space_shooter.settings"))
        .add_plugins(ParticlesPlugin)
        .add_plugins(GameAnimationPlugin)
        .add_plugins(AudioPlugin)
        .add_systems(Startup, setup)
        .add_systems(Update, on_window_close)
        .init_state::<GameState>()
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn on_window_close(mut close: MessageReader<WindowCloseRequested>, mut commands: Commands) {
    // Save settings immediately, then quit.
    if let Some(_close_event) = close.read().next() {
        commands.queue(SaveSettingsSync::IfChanged);
        commands.write_message(AppExit::Success);
    }
}
