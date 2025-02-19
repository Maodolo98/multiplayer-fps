// multiplayer_fps/clients/src/ui/maps.rs

use bevy::{ecs::entity, input::mouse::MouseMotion, pbr::NotShadowCaster, prelude::*};
use std::{net::SocketAddr, sync::Arc};
use tokio::net::UdpSocket;

/* #[derive(Component, Clone)]
pub struct MazeCell {
    walls: [bool; 4], // [haut, droite, bas, gauche]
} */

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Wall {
    pub position: Vec3,
    pub size: Vec3,
}

// Nouveaux composants pour le système de tir
#[derive(Component)]
pub struct Bullet {
    speed: f32,
    lifetime: Timer,
}

#[derive(Component)]
pub struct MuzzleFlash {
    lifetime: Timer,
}

#[derive(Resource)]
pub struct NetworkResource {
    pub socket: Arc<UdpSocket>,
    pub server_addr: SocketAddr,
    pub username: String,
}

#[derive(Resource)]
pub struct PlayerAssets {
    scene_handle: Handle<Scene>,
}

#[derive(Component)]
pub struct PlayerModel;

#[derive(Resource)]
pub struct NetworkUpdateTimer(pub Timer);

pub fn send_player_position(
    player_query: Query<(&Transform, &Player)>,
    network: Res<NetworkResource>,
    time: Res<Time>,
    mut timer: ResMut<NetworkUpdateTimer>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    for (transform, _) in player_query.iter() {
        let position_message = format!(
            "POSITION {} x={:.2} y={:.2} z={:.2} ry={:.2}",
            network.username,
            transform.translation.x,
            transform.translation.y,
            transform.translation.z,
            transform.rotation.to_euler(EulerRot::YXZ).0 // Add rotation Y
        );
                // In send_player_position
    println!("Sending: {}", position_message);
        
        if let Err(e) = network
        .socket
        .try_send_to(position_message.as_bytes(), network.server_addr)
        {
            eprintln!("Erreur envoi position: {}", e);
        }

    }
}

use std::collections::HashMap;

#[derive(Resource, Default)]
pub struct OtherPlayers {
    players: HashMap<String, Entity>,
}

#[derive(Component)]
pub struct OtherPlayer {
    username: String,
}

pub fn receive_player_positions(
    mut commands: Commands,
    network: Res<NetworkResource>,
    mut other_players: ResMut<OtherPlayers>,
    mut player_entities: Query<(&mut Transform, &OtherPlayer)>,
    player_assets: Res<PlayerAssets>,
    mut spawn_positions: ResMut<SpawnPositions>,
) {
    let mut buffer = [0; 1024];

    if let Ok((size, _)) = network.socket.try_recv_from(&mut buffer) {
        let message = String::from_utf8_lossy(&buffer[..size]).to_string();

        if message.starts_with("POSITION") {
            let parts: Vec<&str> = message.split_whitespace().collect();

            if parts.len() >= 6 { // Now expecting at least 6 parts including rotation
                let username = parts[1].to_string();

                if username == network.username {
                    return;
                }

                // Nouveau joueur
                if !other_players.players.contains_key(&username) {
                    // Obtenir une position libre pour ce joueur
                    if let Some((spawn_x, spawn_z)) = spawn_positions.get_free_position(&username) {
                        println!(
                            "Spawning new player {} at position ({}, {})",
                            username, spawn_x, spawn_z
                        );

                        let entity = commands
                            .spawn((
                                SceneBundle {
                                    scene: player_assets.scene_handle.clone(),
                                    transform: Transform::from_translation(Vec3::new(
                                        spawn_x, 1.0, spawn_z,
                                    ))
                                    .with_scale(Vec3::splat(0.06)),
                                    ..default()
                                },
                                OtherPlayer {
                                    username: username.clone(),
                                },
                            ))
                            .id();

                        other_players.players.insert(username, entity);
                    } else {
                        println!("No free spawn positions available for player {}", username);
                        // Vous pourriez implémenter une file d'attente ou une solution alternative ici
                    }
                } else {
                    // Mise à jour normale de la position pour les joueurs existants
                    let x = parts[2].trim_start_matches("x=").parse::<f32>().unwrap_or(0.0);
                    let y = parts[3].trim_start_matches("y=").parse::<f32>().unwrap_or(0.0);
                    let z = parts[4].trim_start_matches("z=").parse::<f32>().unwrap_or(0.0);
                    let ry = parts[5].trim_start_matches("ry=").parse::<f32>().unwrap_or(0.0);
                    let position = Vec3::new(x, y, z);

                    if let Some(&entity) = other_players.players.get(&username) {
                        if let Ok((mut transform, _)) = player_entities.get_mut(entity) {
                            transform.translation = position;
                            transform.rotation = Quat::from_rotation_y(ry);
                        }
                    }
                }
            }
        } else if message.starts_with("DISCONNECT") {
            // Gérer la déconnexion des joueurs
            if let Some(username) = message.split_whitespace().nth(1) {
                if let Some(&entity) = other_players.players.get(username) {
                    commands.entity(entity).despawn_recursive();
                    other_players.players.remove(username);
                    spawn_positions.release_position(username);
                    println!("Player {} disconnected, freed spawn position", username);
                }
            }
            // In receive_player_positions
println!("Received: {}", message);
        }
    }
}
// Système de tir
pub fn shooting_system(
    mut commands: Commands,
    keyboard: Res<Input<KeyCode>>,
    player_query: Query<&Transform, With<Player>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    _time: Res<Time>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        if let Ok(player_transform) = player_query.get_single() {
            let bullet_direction = player_transform.forward();
            let spawn_position = player_transform.translation + (bullet_direction * 1.0);

            // Spawn du projectile
            commands.spawn((
                PbrBundle {
                    mesh: meshes.add(Mesh::from(shape::UVSphere {
                        radius: 0.1,
                        ..default()
                    })),
                    material: materials.add(StandardMaterial {
                        base_color: Color::YELLOW,
                        emissive: Color::rgb_linear(5.0, 5.0, 0.0),
                        ..default()
                    }),
                    transform: Transform::from_translation(spawn_position),
                    ..default()
                },
                Bullet {
                    speed: 20.0,
                    lifetime: Timer::from_seconds(1.0, TimerMode::Once),
                },
                NotShadowCaster,
            ));

            // Spawn du flash de tir
            commands.spawn((
                PbrBundle {
                    mesh: meshes.add(Mesh::from(shape::UVSphere {
                        radius: 0.2,
                        ..default()
                    })),
                    material: materials.add(StandardMaterial {
                        base_color: Color::ORANGE,
                        emissive: Color::rgb_linear(10.0, 5.0, 0.0),
                        alpha_mode: AlphaMode::Blend,
                        ..default()
                    }),
                    transform: Transform::from_translation(spawn_position),
                    ..default()
                },
                MuzzleFlash {
                    lifetime: Timer::from_seconds(0.1, TimerMode::Once),
                },
                NotShadowCaster,
            ));
        }
    }
}

// Système de mise à jour des projectiles
pub fn update_bullets(
    mut commands: Commands,
    mut bullets: Query<(Entity, &mut Transform, &mut Bullet)>,
    time: Res<Time>,
) {
    for (entity, mut transform, mut bullet) in bullets.iter_mut() {
        // Stocker le vecteur forward dans une variable locale
        let forward = transform.forward();

        // Utiliser la variable locale pour la mise à jour
        transform.translation += forward * bullet.speed * time.delta_seconds();

        bullet.lifetime.tick(time.delta());
        if bullet.lifetime.finished() {
            commands.entity(entity).despawn();
        }
    }
}

// Système de mise à jour des effets de flash
pub fn update_muzzle_flash(
    mut commands: Commands,
    mut flashes: Query<(Entity, &mut Transform, &mut MuzzleFlash)>,
    time: Res<Time>,
) {
    for (entity, mut transform, mut flash) in flashes.iter_mut() {
        flash.lifetime.tick(time.delta());
        if flash.lifetime.finished() {
            commands.entity(entity).despawn();
        } else {
            let scale = 1.0 - flash.lifetime.percent();
            transform.scale = Vec3::splat(scale);
        }
    }
}

pub fn setup_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    let scene_handle: Handle<Scene> = asset_server.load("Soldier.glb#Scene0");
    commands.insert_resource(PlayerAssets { scene_handle });
}

pub fn setup_maze(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    player_assets: Res<PlayerAssets>,
    network: Res<NetworkResource>,
) {
    const CELL_SIZE: f32 = 5.0;
    const WALL_HEIGHT: f32 = 5.0;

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

    let maze_data = crate::maze::labyrinth();
    let spawn_positions_vec = get_spawn_positions(&maze_data, CELL_SIZE);
    let grid_width = maze_data[0].len();
    let grid_height = maze_data.len();

    // Créer et insérer la ressource SpawnPositions
    let mut spawn_positions = SpawnPositions::new(spawn_positions_vec.clone());

    // Réserver une position pour le joueur local
    let spawn_pos = spawn_positions
        .get_free_position(&network.username)
        .unwrap_or_else(|| {
            println!("Warning: No free spawn positions, using default");
            (0.0, 0.0)
        });

    // Insérer la ressource SpawnPositions
    commands.insert_resource(spawn_positions);
    commands.insert_resource(OtherPlayers::default());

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

    let (spawn_x, spawn_z) = spawn_pos;

    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(spawn_x, 1.5, spawn_z),
            ..default()
        },
        Player,
    ));

    commands.spawn((
        SceneBundle {
            scene: player_assets.scene_handle.clone(),
            transform: Transform::from_xyz(spawn_x, 1.0, spawn_z).with_scale(Vec3::splat(0.06)),
            ..default()
        },
        PlayerModel,
    ));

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
        if let Ok(mut model_transform) = model_query.get_single_mut() {
            let forward_offset = 2.0;
            let forward = camera_transform.forward();
            let offset = forward * forward_offset;
            model_transform.translation =
                camera_transform.translation + Vec3::new(offset.x, -1.5, offset.z);
            let current_scale = model_transform.scale;
            model_transform.rotation =
                Quat::from_rotation_y(camera_transform.rotation.to_euler(EulerRot::YXZ).0);
            model_transform.scale = current_scale;
        }
    }
}

#[derive(Resource)]
pub struct SpawnPositions {
    positions: Vec<(f32, f32)>,
    occupied: HashMap<usize, String>, // Index -> Username
}

impl SpawnPositions {
    pub fn new(positions: Vec<(f32, f32)>) -> Self {
        Self {
            positions,
            occupied: HashMap::new(),
        }
    }

    pub fn get_free_position(&mut self, username: &str) -> Option<(f32, f32)> {
        // Trouver une position libre par son index
        for (index, pos) in self.positions.iter().enumerate() {
            if !self.occupied.contains_key(&index) {
                // Marquer cette position comme occupée
                self.occupied.insert(index, username.to_string());
                return Some(*pos);
            }
        }
        None // Aucune position libre
    }

    pub fn release_position(&mut self, username: &str) {
        // Trouver et libérer la position occupée par ce joueur
        let indices_to_free: Vec<usize> = self
            .occupied
            .iter()
            .filter_map(|(index, user)| if user == username { Some(*index) } else { None })
            .collect();

        for index in indices_to_free {
            self.occupied.remove(&index);
        }
    }
}

pub fn get_spawn_positions(maze_data: &Vec<Vec<u8>>, cell_size: f32) -> Vec<(f32, f32)> {
    let grid_width = maze_data[0].len();
    let grid_height = maze_data.len();
    let mut spawn_positions = Vec::new();

    for (y, row) in maze_data.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == 2 {
                let spawn_x = (x as f32 - grid_width as f32 / 2.0) * cell_size;
                let spawn_z = (y as f32 - grid_height as f32 / 2.0) * cell_size;
                spawn_positions.push((spawn_x, spawn_z));
            }
        }
    }
    spawn_positions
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
    let collision_distance = 0.5;

    let mouse_delta = mouse_motion
        .iter()
        .fold(Vec2::ZERO, |acc, ev| acc + ev.delta);

    for mut transform in player_query.iter_mut() {
        let mut move_direction = Vec3::ZERO;

        if mouse_delta.x != 0.0 {
            transform.rotation =
                transform.rotation * Quat::from_rotation_y(-mouse_delta.x * mouse_sensitivity);
        }

        transform.translation.y = 1.5;

        if keyboard_input.pressed(KeyCode::Up) {
            let forward = transform.forward();
            move_direction += Vec3::new(forward.x, 0.0, forward.z);
        }
        if keyboard_input.pressed(KeyCode::Down) {
            let forward = transform.forward();
            move_direction -= Vec3::new(forward.x, 0.0, forward.z);
        }
        if keyboard_input.pressed(KeyCode::Left) {
            let right = transform.right();
            move_direction -= Vec3::new(right.x, 0.0, right.z);
        }
        if keyboard_input.pressed(KeyCode::Right) {
            let right = transform.right();
            move_direction += Vec3::new(right.x, 0.0, right.z);
        }

        if move_direction != Vec3::ZERO {
            let move_offset = move_direction.normalize() * move_speed * time.delta_seconds();
            let mut proposed_position = transform.translation + move_offset;
            proposed_position.y = 1.5;

            let mut collision_detected = false;
            for wall in wall_query.iter() {
                let wall_min = wall.position - (wall.size / 2.0);
                let wall_max = wall.position + (wall.size / 2.0);

                if proposed_position.x > wall_min.x - collision_distance
                    && proposed_position.x < wall_max.x + collision_distance
                    && proposed_position.z > wall_min.z - collision_distance
                    && proposed_position.z < wall_max.z + collision_distance
                {
                    collision_detected = true;
                    break;
                }
            }

            if !collision_detected {
                transform.translation = proposed_position;
            }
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
