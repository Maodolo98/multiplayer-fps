// multiplayer_fps/clients/src/ui/maps.rs

use bevy::{input::mouse::MouseMotion, prelude::*, window::CursorGrabMode};
use rand::seq::SliceRandom;
use std::{net::SocketAddr, sync::Arc};
use tokio::net::UdpSocket;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Wall {
    pub position: Vec3,
    pub size: Vec3,
}

#[derive(Resource)]
pub struct SpawnPoints {
    pub positions: Vec<Vec2>, // Stocke les coordonnées x,z des points de spawn valides
}

#[derive(Component)] // Déclarer WeaponMuzzle comme un composant
pub struct WeaponMuzzle;

#[derive(Resource)]
pub struct NetworkResource {
    pub socket: Arc<UdpSocket>,
    pub server_addr: SocketAddr,
    pub username: String,
}

#[derive(Resource)]
pub struct PlayerAssets {
    weapon_handle: Handle<Scene>,  // Modèle d'arme pour le joueur local
    soldier_handle: Handle<Scene>, // Modèle de soldat pour les autres joueurs
}

#[derive(Component)]
pub struct PlayerModel;

pub fn send_player_position(
    player_query: Query<(&Transform, &Player)>,
    network: Res<NetworkResource>,
) {
    for (transform, _) in player_query.iter() {
        let position_message = format!(
            "POSITION {} x={:.2} y={:.2} z={:.2} r={rotation:.2}",
            network.username,
            transform.translation.x,
            transform.translation.y,
            transform.translation.z,
            rotation = transform.rotation.to_euler(EulerRot::YXZ).0
        );

        if let Err(e) = network
            .socket
            .try_send_to(position_message.as_bytes(), network.server_addr)
        {
            eprintln!("Erreur envoi position: {}", e);
        }
    }
}

use std::collections::HashMap;

use crate::{
    shoot::{DeathScreen, Gun, RespawnText},
    window::GameState,
};

#[derive(Resource, Default)]
pub struct OtherPlayers {
    pub players: HashMap<String, Entity>,
    pub positions: HashMap<String, (Vec3, Vec3)>, // Stocke (position actuelle, position cible)
}

#[derive(Component)]
pub struct OtherPlayer {
    pub username: String,
}

// Composant pour marquer l'écran de mort

pub fn receive_player_positions(
    mut commands: Commands,
    network: Res<NetworkResource>,
    mut other_players: ResMut<OtherPlayers>,
    mut player_entities: Query<(&mut Transform, &OtherPlayer)>,
    player_assets: Res<PlayerAssets>,
    spawn_points: Res<SpawnPoints>,
    asset_server: Res<AssetServer>, // Ajouter cette ligne
    windows: Query<&mut Window>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let mut buffer = [0; 4096];

    // Traiter tous les messages disponibles
    while let Ok((size, _)) = network.socket.try_recv_from(&mut buffer) {
        let message = String::from_utf8_lossy(&buffer[..size]).to_string();
        //println!("ggggggggggggggg {}", message);
        if message.starts_with("GAME_OVER") {
            // Traiter le message GAME_OVER
            if let Some(username) = message.split_whitespace().nth(1) {
                println!("Game Over! You have been killed. {}", username);

                // Arrêter l'interface de jeu
                next_state.set(GameState::GameOver);

                // Afficher un écran de game over
                show_game_over_screen();
            }
        } else if message.starts_with("DEATH_PLAYERS") {
            // Traiter le message DEATH_PLAYERS
            let parts: Vec<&str> = message.split_whitespace().collect();
            if parts.len() == 2 {
                let dead_player_username = parts[1];

                if let Some(entity) = other_players.players.remove(dead_player_username) {
                    commands.entity(entity).despawn_recursive();
                    println!("Joueur mort supprimé: {}", dead_player_username);

                    // Supprimer également la position du joueur mort
                    other_players.positions.remove(dead_player_username);
                } else {
                    println!("Joueur mort non trouvé: {}", dead_player_username);
                }
            } else {
                eprintln!("Format de message DEATH invalide: {}", message);
            }
        } else if message.starts_with("POSITION") {
            // Traiter le message POSITION
            let parts: Vec<&str> = message.split_whitespace().collect();

            if parts.len() >= 6 {
                let username = parts[1].to_string();

                if username == network.username {
                    continue; // Ignorer les messages du joueur local
                }

                let rotation = parts[5]
                    .trim_start_matches("r=")
                    .parse::<f32>()
                    .unwrap_or(0.0);

                if !other_players.players.contains_key(&username) {
                    // Nouveau joueur : position aléatoire
                    let mut rng = rand::thread_rng();
                    if let Some(spawn_point) = spawn_points.positions.choose(&mut rng) {
                        println!("Nouveau joueur {} spawn à {:?}", username, spawn_point);
                        let entity = commands
                            .spawn((
                                SceneBundle {
                                    scene: player_assets.soldier_handle.clone(),
                                    transform: Transform::from_xyz(
                                        spawn_point.x,
                                        1.0,
                                        spawn_point.y,
                                    )
                                    .with_rotation(Quat::from_rotation_y(rotation))
                                    .with_scale(Vec3::splat(0.06)),
                                    ..default()
                                },
                                OtherPlayer {
                                    username: username.clone(),
                                },
                                Health { value: 100 },
                            ))
                            .id();

                        other_players.players.insert(username, entity);
                    }
                } else {
                    // Joueur existant : mise à jour de la position
                    let x = parts[2]
                        .trim_start_matches("x=")
                        .parse::<f32>()
                        .unwrap_or(0.0);
                    let z = parts[4]
                        .trim_start_matches("z=")
                        .parse::<f32>()
                        .unwrap_or(0.0);

                    if let Some(&entity) = other_players.players.get(&username) {
                        if let Ok((mut transform, _)) = player_entities.get_mut(entity) {
                            transform.translation = Vec3::new(x, 0.0, z);
                            transform.rotation = Quat::from_rotation_y(rotation);
                        }
                    }
                }
            }
        }
    }
}

pub fn disable_game_interface(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut windows: Query<&mut Window>,
) {
    // Désactiver les contrôles du joueur
    println!("Game interface disabled.");

    // Afficher l'écran de mort
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    position_type: PositionType::Absolute,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                background_color: Color::rgba(0.0, 0.0, 0.0, 0.8).into(),
                ..default()
            },
            DeathScreen, // Marquer cet élément comme écran de mort
        ))
        .with_children(|parent| {
            // Ajouter le texte "VOUS ÊTES MORT"
            parent.spawn(TextBundle::from_section(
                "GAME OVER",
                TextStyle {
                    font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                    font_size: 120.0,
                    color: Color::RED,
                },
            ));

            // Ajouter le texte "Réapparition dans 5 secondes..."
            parent.spawn((
                TextBundle::from_section(
                    "Réapparition dans 5 secondes...",
                    TextStyle {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                        font_size: 40.0,
                        color: Color::WHITE,
                    },
                ),
                RespawnText, // Marquer ce texte comme texte de réapparition
            ));
        });

    // Libérer le curseur
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor.grab_mode = CursorGrabMode::None;
        window.cursor.visible = true;
    }
}

fn show_game_over_screen() {
    // Afficher un écran de game over
    println!("Displaying game over screen...");
}

pub fn setup_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    let weapon_handle: Handle<Scene> = asset_server.load("armes.glb#Scene0");
    let soldier_handle: Handle<Scene> = asset_server.load("Soldier.glb#Scene0");

    commands.insert_resource(PlayerAssets {
        weapon_handle,
        soldier_handle,
    });
}

pub fn setup_maze(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    player_assets: Res<PlayerAssets>,
) {
    const CELL_SIZE: f32 = 5.0;
    const WALL_HEIGHT: f32 = 3.0;

    commands.insert_resource(ClearColor(Color::rgb(0.4, 0.7, 1.0)));

    let stone_light = Color::rgb(0.95, 0.87, 0.75);
    let stone_shadow = Color::rgb(0.85, 0.77, 0.60);
    let stone_gaps = Color::rgb(0.35, 0.35, 0.40);

    let wall_material_light = materials.add(StandardMaterial {
        base_color: stone_light,
        perceptual_roughness: 0.9,
        metallic: 0.0,
        reflectance: 0.2,
        ..default()
    });

    let wall_material_shadow = materials.add(StandardMaterial {
        base_color: stone_shadow,
        perceptual_roughness: 0.9,
        metallic: 0.0,
        reflectance: 0.2,
        ..default()
    });

    commands.spawn(PointLightBundle {
        point_light: PointLight {
            intensity: 1500.0,
            shadows_enabled: true,
            ..default()
        },
        transform: Transform::from_xyz(4.0, 8.0, 4.0),
        ..default()
    });

    let maze_data: Vec<Vec<i32>> = crate::maze::labyrinth()
        .iter()
        .map(|row| row.iter().map(|&cell| cell as i32).collect())
        .collect();
    let grid_width = maze_data[0].len();
    let grid_height = maze_data.len();
    // Initialiser les points de spawn
    let spawn_points = find_valid_spawn_points(&maze_data);
    commands.insert_resource(SpawnPoints {
        positions: spawn_points.clone(),
    });

    let floor_size = CELL_SIZE * grid_width as f32;
    commands.spawn(PbrBundle {
        mesh: meshes.add(Mesh::from(shape::Plane::from_size(floor_size))),
        material: materials.add(StandardMaterial {
            base_color: stone_gaps,
            perceptual_roughness: 0.9,
            metallic: 0.0,
            ..default()
        }),
        transform: Transform::from_xyz(0.0, 0.0, 0.0),
        ..default()
    });

    let mut rng = rand::thread_rng();
    if let Some(spawn_point) = spawn_points.choose(&mut rng) {
        commands.spawn((
            Camera3dBundle {
                transform: Transform::from_xyz(spawn_point.x, 1.5, spawn_point.y),
                ..default()
            },
            Player, // Composant Player
            Gun {
                // Composant Gun
                fire_rate: Timer::from_seconds(0.1, TimerMode::Repeating), // Exemple de cadence de tir
                bullet_speed: 20.0, // Exemple de vitesse de balle
            },
            Health { value: 100 },
        ));

        commands
            .spawn((
                SceneBundle {
                    scene: player_assets.weapon_handle.clone(),
                    transform: Transform::from_xyz(spawn_point.x, 1.0, spawn_point.y)
                        .with_scale(Vec3::splat(0.06)),
                    ..default()
                },
                PlayerModel,
            ))
            .with_children(|parent| {
                // Ajouter un marqueur pour le canon
                parent.spawn((
                    TransformBundle::from(Transform::from_xyz(0.0, 0.0, 1.0)), // Ajustez ce décalage
                    WeaponMuzzle,                                              // Composant marqueur
                ));
            });
    }

    let mut wall_count = 0;

    for y in 0..grid_height {
        for x in 0..grid_width {
            if maze_data[y][x] == 1 {
                let cell_x = (x as f32 - grid_width as f32 / 2.0) * CELL_SIZE;
                let cell_z = (y as f32 - grid_height as f32 / 2.0) * CELL_SIZE;
                commands.spawn((
                    PbrBundle {
                        mesh: meshes.add(Mesh::from(shape::Box::new(
                            CELL_SIZE,
                            WALL_HEIGHT,
                            CELL_SIZE,
                        ))),
                        material: if wall_count % 2 == 0 {
                            wall_material_light.clone()
                        } else {
                            wall_material_shadow.clone()
                        },
                        transform: Transform::from_xyz(cell_x, WALL_HEIGHT / 2.0, cell_z),
                        ..default()
                    },
                    Wall {
                        position: Vec3::new(cell_x, WALL_HEIGHT / 2.0, cell_z),
                        size: Vec3::new(CELL_SIZE, WALL_HEIGHT, CELL_SIZE),
                    },
                ));
                wall_count += 1;
            }
        }
    }
}

pub fn update_player_model(
    camera_query: Query<&Transform, (With<Player>, Without<PlayerModel>)>,
    mut model_query: Query<&mut Transform, (With<PlayerModel>, Without<Player>)>,
) {
    if let Ok(camera_transform) = camera_query.get_single() {
        if let Ok(mut weapon_transform) = model_query.get_single_mut() {
            // Décalage pour positionner l'arme au milieu de la caméra
            let forward_offset = 0.5; // L'arme est légèrement en avant de la caméra
            let down_offset = -0.2; // L'arme est légèrement en bas de la caméra

            // Calculer la position de l'arme
            let forward = camera_transform.forward();
            weapon_transform.translation = camera_transform.translation
                + forward * forward_offset
                + Vec3::new(0.0, down_offset, 0.0);

            // Synchroniser la rotation de l'arme avec la caméra
            weapon_transform.rotation = camera_transform.rotation;
        }
    }
}

pub fn player_movement(
    keyboard_input: Res<Input<KeyCode>>,
    mut mouse_motion: EventReader<MouseMotion>,
    mut player_query: Query<&mut Transform, With<Player>>,
    wall_query: Query<&Wall, Without<Player>>,
    time: Res<Time>,
) {
    let move_speed = 5.0;
    let mouse_sensitivity = 0.001;
    let _collision_distance = 1.2; // Augmenté pour une meilleure détection frontale
    let player_radius = 0.7; // Augmenté pour éviter les collisions frontales
    let front_margin = 0.9; // Marge supplémentaire pour les collisions frontales

    let mouse_delta = mouse_motion
        .iter()
        .fold(Vec2::ZERO, |acc, ev| acc + ev.delta);

    for mut transform in player_query.iter_mut() {
        if mouse_delta.x != 0.0 {
            transform.rotation =
                transform.rotation * Quat::from_rotation_y(-mouse_delta.x * mouse_sensitivity);
        }

        transform.translation.y = 1.5;

        let mut move_direction = Vec3::ZERO;
        let forward = transform.forward();
        let right = transform.right();

        // Détecter si le joueur se déplace vers l'avant
        let mut is_moving_forward = false;

        if keyboard_input.pressed(KeyCode::Up) {
            move_direction += Vec3::new(forward.x, 0.0, forward.z);
            is_moving_forward = true;
        }
        if keyboard_input.pressed(KeyCode::Down) {
            move_direction -= Vec3::new(forward.x, 0.0, forward.z);
        }
        if keyboard_input.pressed(KeyCode::Left) {
            move_direction -= Vec3::new(right.x, 0.0, right.z);
        }
        if keyboard_input.pressed(KeyCode::Right) {
            move_direction += Vec3::new(right.x, 0.0, right.z);
        }

        if move_direction != Vec3::ZERO {
            move_direction = move_direction.normalize();
            let current_pos = transform.translation;
            let move_delta = move_direction * move_speed * time.delta_seconds();
            let mut new_pos = current_pos + move_delta;
            new_pos.y = 1.5;

            let mut final_pos = current_pos;
            let mut can_move = true;

            // Vérification préliminaire des collisions frontales si le joueur avance
            if is_moving_forward {
                let front_check_pos = current_pos + (forward * (player_radius + front_margin));
                for wall in wall_query.iter() {
                    let wall_center = wall.position;
                    let half_size = wall.size / 2.0;

                    let dx = (front_check_pos.x - wall_center.x).abs();
                    let dz = (front_check_pos.z - wall_center.z).abs();

                    if dx < (half_size.x + player_radius) && dz < (half_size.z + player_radius) {
                        can_move = false;
                        break;
                    }
                }
            }

            if can_move {
                // Vérification des collisions pour chaque axe
                let axes = [
                    Vec3::new(move_delta.x, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, move_delta.z),
                ];

                for axis_movement in axes.iter() {
                    let test_pos = final_pos + *axis_movement;
                    let mut collision = false;

                    for wall in wall_query.iter() {
                        let wall_center = wall.position;
                        let half_size = wall.size / 2.0;

                        let dx = (test_pos.x - wall_center.x).abs();
                        let dz = (test_pos.z - wall_center.z).abs();

                        let effective_radius = if is_moving_forward {
                            player_radius + front_margin
                        } else {
                            player_radius
                        };

                        if dx < (half_size.x + effective_radius)
                            && dz < (half_size.z + effective_radius)
                        {
                            collision = true;
                            break;
                        }
                    }

                    if !collision {
                        final_pos = test_pos;
                    } else {
                        // Système de glissement modifié
                        let slide_amount = 0.05; // Réduit pour plus de précision
                        let perpendicular = if axis_movement.x != 0.0 {
                            Vec3::new(0.0, 0.0, move_delta.z.signum() * slide_amount)
                        } else {
                            Vec3::new(move_delta.x.signum() * slide_amount, 0.0, 0.0)
                        };

                        let slide_pos = final_pos + perpendicular;
                        let mut slide_collision = false;

                        for wall in wall_query.iter() {
                            let wall_center = wall.position;
                            let half_size = wall.size / 2.0;
                            let dx = (slide_pos.x - wall_center.x).abs();
                            let dz = (slide_pos.z - wall_center.z).abs();

                            if dx < (half_size.x + player_radius)
                                && dz < (half_size.z + player_radius)
                            {
                                slide_collision = true;
                                break;
                            }
                        }

                        if !slide_collision {
                            final_pos = slide_pos;
                        }
                    }
                }
            }

            transform.translation = final_pos;
        }
    }
}

pub fn toggle_cursor_lock(keyboard_input: Res<Input<KeyCode>>, mut windows: Query<&mut Window>) {
    let mut window = windows.single_mut();

    if keyboard_input.just_pressed(KeyCode::Escape) {
        window.cursor.grab_mode = match window.cursor.grab_mode {
            bevy::window::CursorGrabMode::None => bevy::window::CursorGrabMode::Locked,
            _ => bevy::window::CursorGrabMode::None,
        };
        window.cursor.visible = !window.cursor.visible;
    }
}

pub fn interpolate_player_positions(
    mut player_entities: Query<(&mut Transform, &OtherPlayer)>,
    other_players: Res<OtherPlayers>,
    time: Res<Time>,
) {
    for (mut transform, other_player) in player_entities.iter_mut() {
        if let Some((current_position, target_position)) =
            other_players.positions.get(&other_player.username)
        {
            // Interpoler la position actuelle vers la position cible
            let lerp_factor = 5.0 * time.delta_seconds(); // Ajustez ce facteur pour contrôler la vitesse d'interpolation
            transform.translation = current_position.lerp(*target_position, lerp_factor);
        }
    }
}

#[derive(Component)]
pub struct Health {
    pub value: i32,
}

pub fn check_player_death(
    mut commands: Commands,
    player_query: Query<(Entity, &Health), With<OtherPlayer>>,
) {
    for (entity, health) in player_query.iter() {
        if health.value <= 0 {
            commands.entity(entity).despawn_recursive(); // Retirer le joueur du jeu
            println!("Player died!");
        }
    }
}

fn find_valid_spawn_points(maze_data: &Vec<Vec<i32>>) -> Vec<Vec2> {
    let mut spawn_points = Vec::new();
    let grid_width = maze_data[0].len();
    let grid_height = maze_data.len();
    const CELL_SIZE: f32 = 5.0;

    for y in 0..grid_height {
        for x in 0..grid_width {
            if maze_data[y][x] == 0 {
                // Si c'est un espace vide
                let spawn_x = (x as f32 - grid_width as f32 / 2.0) * CELL_SIZE;
                let spawn_z = (y as f32 - grid_height as f32 / 2.0) * CELL_SIZE;
                spawn_points.push(Vec2::new(spawn_x, spawn_z));
            }
        }
    }
    spawn_points
}

pub fn handle_death_players(
    mut commands: Commands,
    network: Res<NetworkResource>,
    mut other_players: ResMut<OtherPlayers>,
) {
    let mut buffer = [0; 1024];

    // Essayer de recevoir un message du serveur
    if let Ok((size, _)) = network.socket.try_recv_from(&mut buffer) {
        let message = String::from_utf8_lossy(&buffer[..size]).to_string();

        // Vérifier si le message commence par "DEATH_PLAYERS"
        if message.starts_with("DEATH_PLAYERS") {
            print!("deahh players");
            // Extraire le nom du joueur mort
            let parts: Vec<&str> = message.split_whitespace().collect();
            if parts.len() == 2 {
                let dead_player_username = parts[1];

                // Trouver et supprimer l'entité correspondant au joueur mort
                if let Some(entity) = other_players.players.remove(dead_player_username) {
                    commands.entity(entity).despawn_recursive();
                    println!("Joueur mort supprimé: {}", dead_player_username);

                    // Supprimer également la position du joueur mort
                    other_players.positions.remove(dead_player_username);
                } else {
                    println!("Joueur mort non trouvé: {}", dead_player_username);
                }
            } else {
                eprintln!("Format de message DEATH_PLAYERS invalide: {}", message);
            }
        }
    }
}
