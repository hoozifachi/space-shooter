use bevy::{prelude::*, window::PrimaryWindow};

use crate::GameState;

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Scores>()
            .add_systems(OnEnter(GameState::Playing), spawn_score)
            .add_systems(Update, update_score_text)
            .add_observer(on_score);
    }
}

#[derive(Resource, Default)]
struct Scores {
    score: u32,
}

#[derive(Event)]
pub struct Scored {
    pub amount: u32,
}

#[derive(Component)]
struct ScoreText;

fn on_score(triggered: On<Scored>, mut scores: ResMut<Scores>) {
    let scored = triggered.event();
    scores.score += scored.amount;
}

fn spawn_score(mut commands: Commands, window: Single<&Window, With<PrimaryWindow>>) {
    commands.spawn((
        Text2d::new("SCORE: 0"),
        Transform::from_translation(Vec3::new(0.0, window.resolution.height() / 2.0, 0.0)),
        ScoreText,
    ));
}

fn update_score_text(mut score_text: Single<&mut Text2d, With<ScoreText>>, scores: Res<Scores>) {
    score_text.0 = format!("Score: {}", scores.score);
}
