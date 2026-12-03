use bevy::{color::palettes::css::YELLOW, prelude::*};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (setup, spawn_player))
        .add_systems(Update, move_player)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

#[derive(Component)]
struct Player;

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let player = meshes.add(Circle::new(32.0));
    let material = materials.add(ColorMaterial::from_color(YELLOW));

    commands.spawn((Mesh2d(player), MeshMaterial2d(material), Player));
}

fn move_player(
    mut player_transform: Single<&mut Transform, With<Player>>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    if keyboard.pressed(KeyCode::ArrowRight) {
        player_transform.translation.x += 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowLeft) {
        player_transform.translation.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowUp) {
        player_transform.translation.y += 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowDown) {
        player_transform.translation.y -= 1.0;
    }
}
