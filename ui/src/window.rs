use bevy::prelude::*;

// Fonction pour lancer le jeu avec Bevy
pub fn launch_game() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup) // Utilisation de add_startup_system
        .run();
}

pub fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Ajout de la caméra
    commands.spawn(Camera2dBundle::default());

    // Création d'un conteneur principal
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
            background_color: Color::rgb(0.05, 0.05, 0.2).into(), // Bleu très sombre
            ..Default::default()
        })
        .with_children(|parent| {
            // Ajout du texte centré en haut
            parent.spawn(TextBundle {
                text: Text::from_section(
                    "Bienvenue Multiplayer", // Texte à afficher
                    TextStyle {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"), // Charger la police
                        font_size: 60.0,                                    // Taille du texte
                        color: Color::WHITE,                                // Couleur du texte
                    },
                ),
                style: Style {
                    margin: UiRect::all(Val::Px(10.0)), // Marges autour du texte
                    ..Default::default()
                },
                ..Default::default()
            });

            // Ajout de l'image entre le titre et les boutons
            parent.spawn(ImageBundle {
                style: Style {
                    width: Val::Px(300.0),              // Largeur de l'image
                    height: Val::Px(500.0),             // Hauteur de l'image
                    margin: UiRect::all(Val::Px(10.0)), // Marges autour de l'image
                    ..Default::default()
                },
                image: UiImage::from(asset_server.load("game_soldat.png")), // Chemin de l'image
                ..Default::default()
            });

            // Conteneur pour les boutons
            parent
                .spawn(NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column, // Orientation verticale
                        justify_content: JustifyContent::Center, // Centrage vertical
                        align_items: AlignItems::Center,       // Alignement horizontal centré
                        ..Default::default()
                    },
                    background_color: Color::NONE.into(), // Pas de couleur de fond
                    ..Default::default()
                })
                .with_children(|column| {
                    // Bouton "Play"
                    column
                        .spawn(ButtonBundle {
                            style: Style {
                                width: Val::Px(150.0),                   // Largeur du bouton
                                height: Val::Px(50.0),                   // Hauteur du bouton
                                justify_content: JustifyContent::Center, // Centrage horizontal du texte
                                align_items: AlignItems::Center, // Centrage vertical du texte
                                margin: UiRect::all(Val::Px(10.0)), // Marges autour du bouton
                                ..Default::default()
                            },
                            background_color: Color::rgb(0.2, 0.5, 0.8).into(), // Couleur du bouton
                            ..Default::default()
                        })
                        .with_children(|button| {
                            button.spawn(TextBundle {
                                text: Text::from_section(
                                    "Play", // Texte du bouton
                                    TextStyle {
                                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                                        font_size: 30.0,
                                        color: Color::WHITE,
                                    },
                                ),
                                ..Default::default()
                            });
                        });

                    // Bouton "Quitter"
                    column
                        .spawn(ButtonBundle {
                            style: Style {
                                width: Val::Px(150.0),                   // Largeur du bouton
                                height: Val::Px(50.0),                   // Hauteur du bouton
                                justify_content: JustifyContent::Center, // Centrage horizontal du texte
                                align_items: AlignItems::Center, // Centrage vertical du texte
                                margin: UiRect::all(Val::Px(10.0)), // Marges autour du bouton
                                ..Default::default()
                            },
                            background_color: Color::rgb(0.8, 0.2, 0.2).into(), // Couleur du bouton
                            ..Default::default()
                        })
                        .with_children(|button| {
                            button.spawn(TextBundle {
                                text: Text::from_section(
                                    "Quitter", // Texte du bouton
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