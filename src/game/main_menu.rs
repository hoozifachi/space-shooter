use bevy::color::palettes::css::{LIGHT_GRAY, WHITE};
use bevy::picking::hover::Hovered;
use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button, observe};

use crate::GameState;
use crate::game_assets::GameAssets;

#[derive(Component)]
pub struct MainMenu;

pub fn spawn_main_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlases: ResMut<Assets<TextureAtlasLayout>>,
    game_assets: Res<GameAssets>,
) {
    let font = game_assets.font.clone();
    let texture_handle = asset_server.load("button_sheet.png");
    let atlas_layout = TextureAtlasLayout::from_grid(UVec2::new(36, 36), 2, 1, None, None);
    let atlas_layout_handle = texture_atlases.add(atlas_layout);

    let slicer = TextureSlicer {
        border: BorderRect::all(12.0),
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Stretch,
        max_corner_scale: 1.0,
    };
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            MainMenu,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Space Shooter"),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(80.0),
                    ..default()
                },
                Node {
                    margin: UiRect::all(px(20.0)),
                    ..default()
                },
            ));

            parent
                .spawn((
                    ImageNode::new(asset_server.load("window_background.png")),
                    Node {
                        width: px(376.0),
                        height: px(312.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        // padding: UiRect::top(Val::Px(60.0)),
                        ..default()
                    },
                ))
                .with_children(|parent| {
                    parent.spawn((
                        spawn_button(
                            texture_handle.clone(),
                            atlas_layout_handle.clone(),
                            slicer.clone(),
                            font.clone().into(),
                            "Play",
                        ),
                        observe(handle_play_button),
                    ));
                    parent.spawn((
                        spawn_button(
                            texture_handle,
                            atlas_layout_handle,
                            slicer,
                            font.into(),
                            "Quit",
                        ),
                        observe(handle_quit_button),
                    ));
                });
        });
}

fn handle_play_button(
    _activate: On<Activate>,
    mut next_state: ResMut<NextState<GameState>>,
    main_menu_query: Query<Entity, With<MainMenu>>,
    mut commands: Commands,
) {
    for entity in &main_menu_query {
        commands.entity(entity).despawn();
    }
    next_state.set(GameState::Playing);
}

fn handle_quit_button(_active: On<Activate>, mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
}

fn spawn_button(
    texture_handle: Handle<Image>,
    atlas_layout_handle: Handle<TextureAtlasLayout>,
    slicer: TextureSlicer,
    font: FontSource,
    button_text: &str,
) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        ImageNode::from_atlas_image(
            texture_handle.clone(),
            TextureAtlas {
                layout: atlas_layout_handle.clone(),
                index: 0,
            },
        )
        .with_mode(NodeImageMode::Sliced(slicer.clone())),
        Node {
            width: px(200.0),
            height: px(80.0),
            // horizontally center child text
            justify_content: JustifyContent::Center,
            // vertically center child text
            align_items: AlignItems::Center,
            margin: px(20).all(),
            ..default()
        },
        children![(
            Text::new(button_text),
            TextFont {
                font,
                font_size: FontSize::Px(64.0),
                ..default()
            },
            TextColor(Color::srgb(0.9, 0.9, 0.9)),
        )],
    )
}

pub fn button_system(
    mut buttons: Query<(Entity, Option<Ref<Pressed>>, Ref<Hovered>, &mut ImageNode), With<Button>>,
    mut removed_pressed: RemovedComponents<Pressed>,
) {
    // Buttons that had `Pressed` removed this frame; change detection does not report removals.
    let just_unpressed: HashSet<Entity> = removed_pressed.read().collect();
    for (entity, pressed, hovered, mut image) in &mut buttons {
        let changed = hovered.is_changed()
            || pressed.as_ref().is_some_and(Ref::is_changed)
            || just_unpressed.contains(&entity);
        if changed {
            set_button_style(pressed.is_some(), hovered.get(), &mut image);
        }
    }
}

/// Shared styling logic: pressed take precedence over hover.
fn set_button_style(pressed: bool, hovered: bool, image: &mut ImageNode) {
    match (pressed, hovered) {
        (true, _) => {
            image.color = LIGHT_GRAY.into();
        }
        (false, true) => {
            image.color = WHITE.into();
            if let Some(atlas) = &mut image.texture_atlas {
                atlas.index = 1;
            }
        }
        (false, false) => {
            image.color = WHITE.into();
            if let Some(atlas) = &mut image.texture_atlas {
                atlas.index = 0;
            }
        }
    }
}

pub(crate) fn start_game(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    main_menu_query: Query<Entity, With<MainMenu>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut exit: MessageWriter<AppExit>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        for entity in &main_menu_query {
            commands.entity(entity).despawn();
            next_state.set(GameState::Playing);
        }
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}
