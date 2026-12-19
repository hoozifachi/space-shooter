use bevy::prelude::*;

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ExplosionSoundEffect>()
            .init_resource::<LaserSoundEffect>()
            .add_systems(Startup, setup);
    }
}

#[derive(Resource, Deref)]
pub struct ExplosionSoundEffect {
    handle: Handle<AudioSource>,
}

impl FromWorld for ExplosionSoundEffect {
    fn from_world(world: &mut World) -> Self {
        let asset_server = world.resource::<AssetServer>();
        ExplosionSoundEffect {
            handle: asset_server.load("explosion.wav"),
        }
    }
}

#[derive(Resource, Deref)]
pub struct LaserSoundEffect {
    handle: Handle<AudioSource>,
}

impl FromWorld for LaserSoundEffect {
    fn from_world(world: &mut World) -> Self {
        let asset_server = world.resource::<AssetServer>();
        LaserSoundEffect {
            handle: asset_server.load("laser.wav"),
        }
    }
}

fn setup(asset_server: Res<AssetServer>, mut commands: Commands) {
    commands.spawn(AudioPlayer::new(asset_server.load("8bit-spaceshooter.ogg")));
}
