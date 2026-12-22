use bevy::{
    prelude::*,
    settings::{ReflectSettingsGroup, SaveSettingsDeferred, SettingsGroup},
    window::PrimaryWindow,
};

use crate::{
    GameState,
    game_assets::{self, GameAssets},
};

const FONT_SIZE: f32 = 35.0;

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Score>()
            .init_resource::<HighScore>()
            .register_type::<HighScore>()
            .add_systems(
                OnEnter(GameState::Playing),
                (spawn_score, update_score_text).chain(),
            )
            .add_systems(Update, update_score_text.run_if(resource_changed::<Score>))
            .add_observer(on_score);
    }
}

#[derive(Resource, Default)]
pub struct Score(pub u32);

#[derive(Resource, SettingsGroup, Reflect, Default, Debug)]
#[reflect(Resource, SettingsGroup, Default)]
struct HighScore(u32);

#[derive(Event)]
pub struct Scored {
    pub amount: u32,
}

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct HighScoreText;

fn on_score(
    triggered: On<Scored>,
    mut score: ResMut<Score>,
    mut high_score: ResMut<HighScore>,
    mut commands: Commands,
) {
    let scored = triggered.event();
    score.0 += scored.amount;
    if score.0 > high_score.0 {
        high_score.0 = score.0;
        commands.queue(SaveSettingsDeferred::default());
    }
}

fn spawn_score(
    mut commands: Commands,
    window: Single<&Window, With<PrimaryWindow>>,
    text_query: Query<&ScoreText>,
    game_assets: Res<GameAssets>,
) {
    if let Ok(_) = text_query.single() {
        return;
    }

    commands.spawn((
        Text2d::new("SCORE: 0"),
        TextFont {
            font: game_assets.font.clone().into(),
            font_size: FontSize::Px(FONT_SIZE),
            ..default()
        },
        Transform::from_translation(Vec3::new(
            -100.0,
            window.resolution.height() / 2.0 - 20.0,
            0.0,
        )),
        ScoreText,
    ));
    commands.spawn((
        Text2d::new("HIGH SCORE: 0"),
        TextFont {
            font: game_assets.font.clone().into(),
            font_size: FontSize::Px(FONT_SIZE),
            ..default()
        },
        Transform::from_translation(Vec3::new(
            100.0,
            window.resolution.height() / 2.0 - 20.0,
            0.0,
        )),
        HighScoreText,
    ));
}

fn update_score_text(
    mut score_text: Single<&mut Text2d, (With<ScoreText>, Without<HighScoreText>)>,
    mut high_score_text: Single<&mut Text2d, (With<HighScoreText>, Without<ScoreText>)>,
    score: Res<Score>,
    high_score: Res<HighScore>,
) {
    info!("update score");
    score_text.0 = format!("Score: {}", score.0);
    high_score_text.0 = format!("High Score: {}", high_score.0);
}
