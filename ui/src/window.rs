use bevy::prelude::*;

// Fonction pour lancer le jeu avec Bevy
pub fn launch_game() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup) // Utilisation de add_startup_system
        //.add_systems(Update, button_interaction) // Gestion des interactions des boutons
        .run();
}

// Configuration initiale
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
                        flex_direction: FlexDirection::Column,  // Orientation verticale
                        justify_content: JustifyContent::Center, // Centrage vertical
                        align_items: AlignItems::Center,        // Alignement horizontal centré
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

            // Nouveau conteneur en bas de l'interface
            parent
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Percent(100.0),
                        height: Val::Px(150.0), // Taille de la zone de communication
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        align_items: AlignItems::Stretch,
                        padding: UiRect::all(Val::Px(10.0)),
                        ..Default::default()
                    },
                    background_color: Color::rgb(0.1, 0.1, 0.3).into(), // Couleur de fond sombre
                    ..Default::default()
                })
                .with_children(|parent| {
                    // Exemple : Ajout de texte
                    parent.spawn(TextBundle {
                        text: Text::from_section(
                            "Message ici", // Texte affiché
                            TextStyle {
                                font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                                font_size: 20.0,
                                color: Color::WHITE,
                            },
                        ),
                        ..Default::default()
                    });

                    // Zone de saisie avec bouton d'envoi
                    parent
                        .spawn(NodeBundle {
                            style: Style {
                                width: Val::Percent(100.0),
                                height: Val::Percent(30.0),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..Default::default()
                            },
                            ..Default::default()
                        })
                        .with_children(|input| {
                            // Champ de texte
                            input.spawn(NodeBundle {
                                style: Style {
                                    width: Val::Percent(80.0),
                                    height: Val::Px(40.0),
                                    ..Default::default()
                                },
                                background_color: Color::rgb(1.0, 1.0, 1.0).into(), // Couleur blanche
                                ..Default::default()
                            });

                            // Bouton "Envoyer"
                            input
                                .spawn(ButtonBundle {
                                    style: Style {
                                        width: Val::Px(100.0),
                                        height: Val::Px(40.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..Default::default()
                                    },
                                    background_color: Color::rgb(0.2, 0.5, 0.8).into(),
                                    ..Default::default()
                                })
                                .with_children(|button| {
                                    button.spawn(TextBundle {
                                        text: Text::from_section(
                                            "Envoyer",
                                            TextStyle {
                                                font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                                                font_size: 20.0,
                                                color: Color::WHITE,
                                            },
                                        ),
                                        ..Default::default()
                                    });
                                });
                        });
                });
        });
}

// Système pour gérer les interactions avec les boutons
/* fn button_interaction(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<Button>)>,
) {
    for (interaction, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Clicked => {
                *color = Color::rgb(0.5, 0.5, 0.5).into(); // Exemple d'effet sur clic
                println!("Bouton cliqué !");
            }
            Interaction::Hovered => {
                *color = Color::rgb(0.7, 0.7, 0.7).into(); // Exemple d'effet au survol
            }
            Interaction::None => {
                *color = Color::rgb(0.2, 0.5, 0.8).into(); // Couleur par défaut
            }
        }
    }
}
 */