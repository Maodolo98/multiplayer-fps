use bevy::{input::mouse::MouseMotion, pbr::NotShadowCaster, prelude::*};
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
    weapon_handle: Handle<Scene>, // Modèle d'arme pour le joueur local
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

#[derive(Resource, Default)]
pub struct OtherPlayers {
    players: HashMap<String, Entity>,
    positions: HashMap<String, (Vec3, Vec3)>, // Stocke (position actuelle, position cible)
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
) {
    let mut buffer = [0; 1024];

    if let Ok((size, _)) = network.socket.try_recv_from(&mut buffer) {
        let message = String::from_utf8_lossy(&buffer[..size]).to_string();
        println!("Message reçu: {}", message);

        if message.starts_with("POSITION") {
            let parts: Vec<&str> = message.split_whitespace().collect();
            println!("Parts: {:?}", parts);

            if parts.len() >= 6 {
                let username = parts[1].to_string();

                if username == network.username {
                    println!("Message ignoré (propre position)");
                    return;
                }

                let x = parts[2]
                    .trim_start_matches("x=")
                    .parse::<f32>()
                    .unwrap_or(0.0);
                let _y = parts[3]
                    .trim_start_matches("y=")
                    .parse::<f32>()
                    .unwrap_or(0.0);
                let z = parts[4]
                    .trim_start_matches("z=")
                    .parse::<f32>()
                    .unwrap_or(0.0);
                // let rotation = parts[5];
                // Extraire la rotation
                let rotation = parts[5]
                    .trim_start_matches("r=")
                    .parse::<f32>()
                    .unwrap_or(0.0);

                let position = Vec3::new(x, 0.0, z); // Position Y fixée à 0
                let rotation_quat = Quat::from_rotation_y(rotation);

                println!("Position reçue pour {}: {:?}", username, position);
                println!("Rotation reçue pour {}: {:?}", username, rotation_quat);

                if let Some(&entity) = other_players.players.get(&username) {
                    
                    if let Ok((mut transform, _)) = player_entities.get_mut(entity) {

                        if let Some((current_position, _)) = other_players.positions.get_mut(&username) {
                            *current_position = transform.translation; // Garder la position actuelle
                        }
                        other_players.positions.insert(username.clone(), (transform.translation, position));
                        transform.rotation = rotation_quat;
                        println!("Position mise à jour pour {}", username);
                    }
                } else {
                    println!("Création d'un nouveau joueur: {}", username);
                    let entity = commands
                        .spawn((
                            SceneBundle {
                                scene: player_assets.soldier_handle.clone(),
                                transform: Transform::from_translation(position)
                                    .with_rotation(rotation_quat)
                                    .with_scale(Vec3::splat(0.06)),

                                ..default()
                            },
                            OtherPlayer {
                                username: username.clone(),
                            },
                        ))
                        .id();
                    let x =username.clone();
                    other_players.players.insert(username, entity);
                    other_players.positions.insert(x, (position, position)); // Position actuelle et cible identiques au départ
                }
            }
        }
    }
}

// Système de tir
pub fn shooting_system(
    mut commands: Commands,
    keyboard: Res<Input<KeyCode>>,
    weapon_query: Query<&Children, With<PlayerModel>>,
    muzzle_query: Query<&GlobalTransform, With<WeaponMuzzle>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        // Récupérer l'arme du joueur
        for children in weapon_query.iter() {
            for &child in children.iter() {
                // Récupérer le marqueur (WeaponMuzzle)
                if let Ok(muzzle_transform) = muzzle_query.get(child) {
                    // Spawner le projectile à la position du marqueur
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
                            transform: Transform::from_translation(muzzle_transform.translation()),
                            ..default()
                        },
                        Bullet {
                            speed: 20.0,
                            lifetime: Timer::from_seconds(1.0, TimerMode::Once),
                        },
                        NotShadowCaster,
                    ));

                    // Spawner le flash de tir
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
                            transform: Transform::from_translation(muzzle_transform.translation()),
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
    }
}

// Système de mise à jour des projectiles
pub fn update_bullets(
    mut commands: Commands,
    mut bullets: Query<(Entity, &mut Transform, &mut Bullet)>,
    time: Res<Time>,
) {
    for (entity, mut transform, mut bullet) in bullets.iter_mut() {
        // Déplacer le projectile dans la direction de l'arme
        let forward = transform.forward();
        transform.translation += forward * bullet.speed * time.delta_seconds();

        // Détruire le projectile après un certain temps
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

#[derive(Component)]
pub struct WeaponMuzzle; // Marqueur pour le point de spawn des projectiles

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
    let grid_width = maze_data[0].len();
    let grid_height = maze_data.len();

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

    'outer: for (y, row) in maze_data.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == 2 {
                let spawn_x = (x as f32 - grid_width as f32 / 2.0) * CELL_SIZE;
                let spawn_z = (y as f32 - grid_height as f32 / 2.0) * CELL_SIZE;
    
        commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(spawn_x, 1.5, spawn_z),
            ..default()
        },
        Player,
    ));

    commands.spawn((
        SceneBundle {
            scene: player_assets.weapon_handle.clone(), // Utiliser le modèle d'arme
            transform: Transform::from_xyz(spawn_x, 1.0, spawn_z).with_scale(Vec3::splat(0.06)),
            ..default()
        },
        PlayerModel,
    ))
    .with_children(|parent| {
        parent.spawn((
            TransformBundle::from(Transform::from_xyz(0.0, 0.0, 1.0)),
            WeaponMuzzle,
        ));
    });
    break 'outer;
}
        }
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


pub fn interpolate_player_positions(
    mut player_entities: Query<(&mut Transform, &OtherPlayer)>,
    other_players: Res<OtherPlayers>,
    time: Res<Time>,
) {
    for (mut transform, other_player) in player_entities.iter_mut() {
        if let Some((current_position, target_position)) = other_players.positions.get(&other_player.username) {
            // Interpoler la position actuelle vers la position cible
            let lerp_factor = 5.0 * time.delta_seconds(); // Ajustez ce facteur pour contrôler la vitesse d'interpolation
            transform.translation = current_position.lerp(*target_position, lerp_factor);
        }
    }
}