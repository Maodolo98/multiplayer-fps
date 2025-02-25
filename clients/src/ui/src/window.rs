// multiplayer_fps/clients/src/ui/src/window.rs
use crate::fps_display::*;
use crate::maps::*;
use crate::minimap::*;
use crate::shoot::*;
use bevy::app::AppExit;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use std::net::*;
use std::sync::Arc;
use tokio::net::UdpSocket;

#[derive(Component)]
struct PlayButton;

#[derive(Component)]
struct MenuCamera;

#[derive(Component)]
struct QuitButton;

#[derive(States, Default, Debug, Clone, Eq, PartialEq, Hash)]
pub enum GameState {
    #[default]
    Menu,
    Game,
    GameOver,
}

pub fn launch_game(socket: Arc<UdpSocket>, server_addr: String, username: String) {
    let server_addr: SocketAddr = server_addr.parse().expect("Invalid server address");
    App::new()
        .add_state::<GameState>()
        .add_plugins(DefaultPlugins)
        .add_plugins(FrameTimeDiagnosticsPlugin)
        .insert_resource(NetworkResource {
            socket,
            server_addr,
            username,
        })
        .insert_resource(OtherPlayers::default()) // Ajout de la ressource OtherPlayers
        .add_systems(Startup, (setup_assets, setup, setup_bullet_assets))
        .add_systems(
            Update,
            (handle_play_button, handle_quit_button).run_if(in_state(GameState::Menu)),
        )
        .add_systems(
            OnEnter(GameState::Game),
            (
                cleanup_menu,
                setup_maze,
                setup_minimap,
                setup_fps_text,
                setup_player_gun,
                setup_player,
                setup_username_ui,
            ),
        )
        .add_systems(
            Update,
            (
                update_username_ui,
                player_movement,
                update_player_model,
                toggle_cursor_lock,
                update_minimap,
                update_fps_text,
                send_player_position,
                receive_player_positions,
                interpolate_player_positions,
                shooting_system,
                update_bullets,
                receive_shots,
                interpolate_bullets,
                check_player_death,
                // handle_death_players,
                //update_death_players,
                check_own_death, // Nouveau système pour vérifier la mort du joueur local
                handle_respawn,
                update_health_ui,
                update_game_over_messages, // Nouveau système pour les messages temporaires
                update_cursor_visibility,  // Nouveau système pour gérer la visibilité du curseur
                handle_return_to_menu_button, // Nouveau système pour le bouton de retour au menu
            )
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            Update,
            disable_game_interface.run_if(in_state(GameState::GameOver)),
        )
        .add_systems(Update, draw_minimap_walls.run_if(in_state(GameState::Game)))
        .run();
}



fn cleanup_menu(
    mut commands: Commands,
    menu_query: Query<Entity, Or<(With<MenuCamera>, With<Button>, With<Node>)>>,
) {
    for entity in menu_query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

pub fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // La caméra et le conteneur principal restent les mêmes...
    commands.spawn((
        Camera2dBundle::default(),
        MenuCamera, // Marqueur pour identifier la caméra du menu
    ));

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
    mut next_state: ResMut<NextState<GameState>>,
) {
    // print!("nnnnn {:?}", next_state);
    for (interaction, mut background_color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                next_state.set(GameState::Game);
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
//**************************** */
pub fn check_player_death(
    mut commands: Commands,
    player_query: Query<(Entity, &Health, &OtherPlayer)>, // Utiliser OtherPlayer directement
    game_state: ResMut<NextState<GameState>>,
    asset_server: Res<AssetServer>,
    network: Res<NetworkResource>,
    mut other_players: ResMut<OtherPlayers>,
) {
    let _ = game_state;
    for (entity, health, other_player) in player_query.iter() {
        if health.value <= 0 {
            // Récupérer le nom du joueur tué depuis OtherPlayer
            let killed_player_name = &other_player.username;

            // Envoyer un message au serveur pour informer de la mort du joueur
            let death_message = format!("DEATH {}", killed_player_name);
            if let Err(e) = network
                .socket
                .try_send_to(death_message.as_bytes(), network.server_addr)
            {
                eprintln!("Erreur lors de l'envoi du message PLAYER_KILLED: {}", e);
            }

            // Retirer l'adversaire du jeu
            commands.entity(entity).despawn_recursive();
            println!("Adversaire mort: {}", killed_player_name);

            // Trouver et supprimer l'entité correspondant au joueur mort
            if let Some(entity) = other_players.players.remove(killed_player_name) {
                commands.entity(entity).despawn_recursive();
                // println!("Joueur mort supprimé: {}", killed_player_name);

                // Supprimer également la position du joueur mort
                other_players.positions.remove(killed_player_name);
            } else {
                println!("Joueur mort non trouvé: {}", killed_player_name);
            }

            // Afficher un message "Adversaire mort" (optionnel)
            commands.spawn(
                TextBundle::from_section(
                    format!("Adversaire mort: {}", killed_player_name),
                    TextStyle {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                        font_size: 60.0,
                        color: Color::RED,
                    },
                )
                .with_style(Style {
                    position_type: PositionType::Absolute,
                    top: Val::Px(200.0),
                    left: Val::Px(200.0),
                    ..default()
                }),
            );
        }
    }
}

#[derive(Component)]
pub struct UsernameText;

pub fn update_username_ui(
    network: Res<NetworkResource>,
    mut username_text_query: Query<&mut Text, With<UsernameText>>,
) {
    if let Ok(mut text) = username_text_query.get_single_mut() {
        text.sections[0].value = format!("Joueur: {}", network.username.to_uppercase());
        // Met à jour le texte
    }
}

pub fn setup_username_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    network: Res<NetworkResource>,
) {
    commands
        .spawn((NodeBundle {
            style: Style {
                top: Val::Px(10.0),
                position_type: PositionType::Absolute,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                width: Val::Percent(100.0),
                ..default()
            },
            ..default()
        },))
        .with_children(|parent| {
            parent.spawn((
                TextBundle::from_section(
                    format!("Joueur: {}", network.username),
                    TextStyle {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                        font_size: 24.0,
                        color: Color::WHITE,
                    },
                ),
                UsernameText,
            ));
        });
}
