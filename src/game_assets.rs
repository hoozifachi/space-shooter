use bevy::prelude::*;

use crate::GameState;

pub struct GameAssetsPlugin;

impl Plugin for GameAssetsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Loading), load_assets)
            .add_systems(Update, start_game.run_if(in_state(GameState::Loading)));
    }
}

#[derive(Resource)]
pub struct GameAssets {
    pub font: Handle<Font>,
    pub explosion_audio: Handle<AudioSource>,
    pub laser_audio: Handle<AudioSource>,
    pub music_audio: Handle<AudioSource>,
    pub starfield_image: Handle<Image>,
    pub enemy_image: Handle<Image>,
    pub button_image: Handle<Image>,
    pub menu_image: Handle<Image>,
    pub laser_image: Handle<Image>,
    pub player_image: Handle<Image>,
}

fn start_game(mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::MainMenu);
}

fn load_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(GameAssets {
        font: asset_server.load("atari_games.ttf"),
        explosion_audio: asset_server.load("explosion.wav"),
        laser_audio: asset_server.load("laser.wav"),
        music_audio: asset_server.load("8bit-spaceshooter.ogg"),
        starfield_image: asset_server.load("starfield.png"),
        enemy_image: asset_server.load("enemy-small.png"),
        button_image: asset_server.load("button_sheet.png"),
        menu_image: asset_server.load("window_background.png"),
        laser_image: asset_server.load("laser-bolts.png"),
        player_image: asset_server.load("ship.png"),
    });
}
