use bevy::prelude::*;

pub struct BackgroundPlugin;

impl Plugin for BackgroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, scroll_background);
    }
}

#[derive(Component)]
struct ScrollingBackground {
    height: f32,
    speed: f32,
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let texture = asset_server.load("starfield.png");

    commands.spawn((
        Sprite::from_image(texture.clone()),
        Transform::from_xyz(0.0, 0.0, -10.0),
        ScrollingBackground {
            height: 1024.0,
            speed: 100.0,
        },
    ));
    commands.spawn((
        Sprite::from_image(texture),
        Transform::from_xyz(0.0, 1024.0, -10.0),
        ScrollingBackground {
            height: 1024.0,
            speed: 100.0,
        },
    ));
}

fn scroll_background(time: Res<Time>, mut query: Query<(&mut Transform, &ScrollingBackground)>) {
    let dt = time.delta_secs();
    for (mut transform, background) in &mut query {
        transform.translation.y -= background.speed * dt;

        // Reset smoothly by full height (avoid snapping to a fixed spot to prevent gaps)
        if transform.translation.y <= -background.height {
            transform.translation.y += background.height * 2.0;
        }
    }
}
