use bevy::prelude::*;

use crate::GameState;

pub struct GameAssetsPlugin;

impl Plugin for GameAssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoadingAssets>()
            .add_systems(OnEnter(GameState::Loading), load_assets)
            .add_systems(
                Update,
                check_assets_ready.run_if(in_state(GameState::Loading)),
            )
            .add_systems(OnExit(GameState::Loading), cleanup_loading_screen);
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

#[derive(Resource, Default)]
struct LoadingAssets(Vec<UntypedHandle>);

#[derive(Component)]
struct LoadingScreenUi;

#[derive(Component, Deref, DerefMut)]
struct LoadingTimer(Timer);

impl Default for LoadingTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(3.0, TimerMode::Once))
    }
}

fn load_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut loading_assets: ResMut<LoadingAssets>,
) {
    commands.spawn((Text2d::new("Loading..."), LoadingScreenUi));
    commands.spawn(LoadingTimer::default());

    let font = asset_server.load("atari_games.ttf");
    let explosion_audio = asset_server.load("explosion.wav");
    let laser_audio = asset_server.load("laser.wav");
    let music_audio = asset_server.load("8bit-spaceshooter.ogg");
    let starfield_image = asset_server.load("starfield.png");
    let enemy_image = asset_server.load("enemy-small.png");
    let button_image = asset_server.load("button_sheet.png");
    let menu_image = asset_server.load("window_background.png");
    let laser_image = asset_server.load("laser-bolts.png");
    let player_image = asset_server.load("ship.png");

    loading_assets.0.push(font.clone().untyped());
    loading_assets.0.push(explosion_audio.clone().untyped());
    loading_assets.0.push(laser_audio.clone().untyped());
    loading_assets.0.push(music_audio.clone().untyped());
    loading_assets.0.push(starfield_image.clone().untyped());
    loading_assets.0.push(enemy_image.clone().untyped());
    loading_assets.0.push(button_image.clone().untyped());
    loading_assets.0.push(menu_image.clone().untyped());
    loading_assets.0.push(laser_image.clone().untyped());
    loading_assets.0.push(player_image.clone().untyped());

    commands.insert_resource(GameAssets {
        font,
        explosion_audio,
        laser_audio,
        music_audio,
        starfield_image,
        enemy_image,
        button_image,
        menu_image,
        laser_image,
        player_image,
    });
}

fn check_assets_ready(
    asset_server: Res<AssetServer>,
    loading_assets: Res<LoadingAssets>,
    mut next_state: ResMut<NextState<GameState>>,
    mut loading_timer_query: Query<&mut LoadingTimer>,
    time: Res<Time>,
) {
    // The timer just makes sure the laoding screen shows.
    // Otherwise, it all loads to fast to see.
    let Ok(mut loading_timer) = loading_timer_query.single_mut() else {
        return;
    };

    loading_timer.tick(time.delta());

    let all_loaded = loading_assets
        .0
        .iter()
        .all(|handle| asset_server.is_loaded_with_dependencies(handle.id()));

    if all_loaded && loading_timer.just_finished() {
        next_state.set(GameState::MainMenu);
    }
}

fn cleanup_loading_screen(mut commands: Commands, query: Query<Entity, With<LoadingScreenUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
