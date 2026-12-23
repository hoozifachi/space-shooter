use bevy::prelude::*;

use crate::{GameState, game_assets::GameAssets};

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Playing), setup);
    }
}

#[derive(Resource, Deref)]
pub struct ExplosionSoundEffect {
    handle: Handle<AudioSource>,
}

impl ExplosionSoundEffect {
    fn new(audio_source: Handle<AudioSource>) -> Self {
        ExplosionSoundEffect {
            handle: audio_source,
        }
    }
}

#[derive(Resource, Deref)]
pub struct LaserSoundEffect {
    handle: Handle<AudioSource>,
}

impl LaserSoundEffect {
    fn new(audio_source: Handle<AudioSource>) -> Self {
        LaserSoundEffect {
            handle: audio_source,
        }
    }
}

fn setup(mut commands: Commands, game_assets: Res<GameAssets>) {
    commands.insert_resource(ExplosionSoundEffect::new(
        game_assets.explosion_audio.clone(),
    ));
    commands.insert_resource(LaserSoundEffect::new(game_assets.laser_audio.clone()));
    commands.spawn(AudioPlayer::new(game_assets.music_audio.clone()));
}
