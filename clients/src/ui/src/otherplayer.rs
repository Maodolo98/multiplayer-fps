//otherplayer.rs

use bevy::prelude::*;

use crate::maps::PlayerAssets;

// Composant pour identifier les joueurs distants
#[derive(Component)]
pub struct RemotePlayer {
    pub id: String, // Identifiant unique du joueur distant
}

// Ressource pour stocker les informations des joueurs
#[derive(Resource)]
pub struct PlayersInfo {
    pub connected_players: Vec<PlayerData>,
}

// Structure pour stocker les données d'un joueur
#[derive(Clone)]
pub struct PlayerData {
    pub id: String,
    pub position: Vec3,
    pub rotation: Quat,
}

// Système pour initialiser la ressource PlayersInfo
pub fn setup_players_info(mut commands: Commands) {
    commands.insert_resource(PlayersInfo {
        connected_players: Vec::new(),
    });
}

// Système pour spawner les joueurs distants
pub fn spawn_remote_players(
    mut commands: Commands,
    player_assets: Res<PlayerAssets>,
    players_info: Res<PlayersInfo>,
    existing_players: Query<&RemotePlayer>,
) {
    // Pour chaque joueur connecté
    for player_data in &players_info.connected_players {
        // Vérifie si le joueur distant existe déjà
        if !existing_players.iter().any(|p| p.id == player_data.id) {
            // Spawn du modèle du joueur distant
            commands.spawn((
                SceneBundle {
                    scene: player_assets.scene_handle.clone(),
                    transform: Transform::from_translation(player_data.position)
                        .with_rotation(player_data.rotation)
                        .with_scale(Vec3::splat(0.06)),
                    ..default()
                },
                RemotePlayer {
                    id: player_data.id.clone(),
                },
            ));
        }
    }
}

// Système pour mettre à jour la position des joueurs distants
pub fn update_remote_players(
    mut remote_players: Query<(&RemotePlayer, &mut Transform)>,
    players_info: Res<PlayersInfo>,
) {
    for (remote_player, mut transform) in remote_players.iter_mut() {
        if let Some(player_data) = players_info
            .connected_players
            .iter()
            .find(|p| p.id == remote_player.id)
        {
            transform.translation = player_data.position;
            transform.rotation = player_data.rotation;
        }
    }
}

// Système pour simuler la connexion/déconnexion des joueurs (à des fins de test)
pub fn simulate_player_connections(
    mut players_info: ResMut<PlayersInfo>,
    keyboard_input: Res<Input<KeyCode>>,
) {
    if keyboard_input.just_pressed(KeyCode::T) {
        // Simule la connexion d'un nouveau joueur
        let new_player = PlayerData {
            id: format!("player_{}", players_info.connected_players.len()),
            position: Vec3::new(
                rand::random::<f32>() * 10.0 - 5.0,
                1.0,
                rand::random::<f32>() * 10.0 - 5.0,
            ),
            rotation: Quat::from_rotation_y(rand::random::<f32>() * std::f32::consts::PI * 2.0),
        };
        players_info.connected_players.push(new_player);
    }

    // Simule le mouvement aléatoire des joueurs distants
    for player in &mut players_info.connected_players {
        player.position += Vec3::new(
            (rand::random::<f32>() - 0.5) * 0.1,
            0.0,
            (rand::random::<f32>() - 0.5) * 0.1,
        );
        player.rotation *= Quat::from_rotation_y((rand::random::<f32>() - 0.5) * 0.1);
    }
}