use bevy::app::AppExit;
use bevy::prelude::*;
#[derive(Component)]
struct PlayButton;

#[derive(Component)]
struct QuitButton;

pub fn launch_game() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (handle_play_button, handle_quit_button))
        .run();
}

pub fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // La caméra et le conteneur principal restent les mêmes...
    commands.spawn(Camera2dBundle::default());

    commands
        .spawn(NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceAround,
                align_items: AlignItems::Center,
                ..Default::default()
            },
            background_color: Color::rgb(0.05, 0.05, 0.2).into(),
            ..Default::default()
        })
        .with_children(|parent| {
            // Titre et image restent les mêmes...
            parent.spawn(TextBundle {
                text: Text::from_section(
                    "Bienvenue Multiplayer",
                    TextStyle {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                        font_size: 60.0,
                        color: Color::WHITE,
                    },
                ),
                style: Style {
                    margin: UiRect::all(Val::Px(10.0)),
                    ..Default::default()
                },
                ..Default::default()
            });

            parent.spawn(ImageBundle {
                style: Style {
                    width: Val::Px(300.0),
                    height: Val::Px(500.0),
                    margin: UiRect::all(Val::Px(10.0)),
                    ..Default::default()
                },
                image: UiImage::from(asset_server.load("game_soldat.png")),
                ..Default::default()
            });

            // Conteneur pour les boutons
            parent
                .spawn(NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..Default::default()
                    },
                    background_color: Color::NONE.into(),
                    ..Default::default()
                })
                .with_children(|column| {
                    // Bouton Play avec le composant PlayButton
                    column
                        .spawn((
                            ButtonBundle {
                                style: Style {
                                    width: Val::Px(150.0),
                                    height: Val::Px(50.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    margin: UiRect::all(Val::Px(10.0)),
                                    ..Default::default()
                                },
                                background_color: Color::rgb(0.2, 0.5, 0.8).into(),
                                ..Default::default()
                            },
                            PlayButton, // Ajout du composant PlayButton
                        ))
                        .with_children(|button| {
                            button.spawn(TextBundle {
                                text: Text::from_section(
                                    "Play",
                                    TextStyle {
                                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                                        font_size: 30.0,
                                        color: Color::WHITE,
                                    },
                                ),
                                ..Default::default()
                            });
                        });

                    // Bouton Quitter avec le composant QuitButton
                    column
                        .spawn((
                            ButtonBundle {
                                style: Style {
                                    width: Val::Px(150.0),
                                    height: Val::Px(50.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    margin: UiRect::all(Val::Px(10.0)),
                                    ..Default::default()
                                },
                                background_color: Color::rgb(0.8, 0.2, 0.2).into(),
                                ..Default::default()
                            },
                            QuitButton, // Ajout du composant QuitButton
                        ))
                        .with_children(|button| {
                            button.spawn(TextBundle {
                                text: Text::from_section(
                                    "Quitter",
                                    TextStyle {
                                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                                        font_size: 30.0,
                                        color: Color::WHITE,
                                    },
                                ),
                                ..Default::default()
                            });
                        });
                });
        });
}

// Système spécifique pour le bouton Play
fn handle_play_button(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>, With<PlayButton>),
    >,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    for (interaction, mut background_color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                println!("Chargement de la carte...");
                commands.spawn(SceneBundle {
                    scene: asset_server.load("scenes/map.gltf#Scene0"),
                    ..default()
                });
                *background_color = Color::rgb(0.1, 0.5, 0.1).into();
            }
            Interaction::Hovered => {
                *background_color = Color::rgb(0.3, 0.8, 0.3).into();
            }
            Interaction::None => {
                *background_color = Color::rgb(0.2, 0.7, 0.2).into();
            }
        }
    }
}

// Système pour le bouton Quitter
fn handle_quit_button(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>, With<QuitButton>),
    >,
    mut exit: EventWriter<AppExit>,
) {
    for (interaction, mut background_color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                exit.send(AppExit);
            }
            Interaction::Hovered => {
                *background_color = Color::rgb(0.9, 0.3, 0.3).into();
            }
            Interaction::None => {
                *background_color = Color::rgb(0.8, 0.2, 0.2).into();
            }
        }
    }
}
