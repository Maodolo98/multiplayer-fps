//maps.rs
use std::{net::SocketAddr, sync::Arc};
use bevy::{input::mouse::MouseMotion, prelude::*};
use tokio::net::UdpSocket;

#[derive(Component, Clone)]
pub struct MazeCell {
    walls: [bool; 4], // [haut, droite, bas, gauche]
}

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Wall {
    pub position: Vec3,
    pub size: Vec3,
}

#[derive(Resource)]
pub struct NetworkResource {
    pub socket: Arc<UdpSocket>,
    pub server_addr: SocketAddr,
    pub username: String,
    // pub position: Vec3,
}

#[derive(Resource)]
pub struct PlayerAssets {
    scene_handle: Handle<Scene>,
}

#[derive(Component)]
pub struct PlayerModel;

pub fn send_player_position(
    player_query: Query<(&Transform, &Player)>,
    network: Res<NetworkResource>,
) {
    for (transform, _) in player_query.iter() {
        let position_message = format!(
            "POSITION {} x= {}  y={} z={}",
            network.username,
            transform.translation.x,
            transform.translation.y,
            transform.translation.z
        );

        if let Err(e) = network.socket.try_send_to(
            position_message.as_bytes(),
            network.server_addr, // Ajout de l'adresse de destination
        ) {
            eprintln!("Erreur envoi position: {}", e);
        }
    }
}

// Fonction pour recevoir et traiter les positions des joueurs
pub fn receive_player_positions(
    //mut commands: Commands,
    network: Res<NetworkResource>,
    //mut other_players: ResMut<OtherPlayers>,
    /*  mut player_entities: Query<(Entity, &mut Transform, &Player)>,
    asset_server: Res<AssetServer>, */
) {
    let mut buffer = [0; 1024];

    // Vérifier si des données sont disponibles sur le socket
    if let Ok((size, _)) = network.socket.try_recv_from(&mut buffer) {
        let message = String::from_utf8_lossy(&buffer[..size]).to_string();

        // Traiter uniquement les messages de position
        if message.starts_with("POSITION") {
            // Analyser le message de position
            // Format attendu: "POSITION username x= 123.4 y=56.7 z=89.0"
            let parts: Vec<&str> = message.split_whitespace().collect();
            println!("hvjk {:?}", parts);

            // Extraire les coordonnées x, y, z
            let username = parts[2]; // Extrait du message
            let x = parts[3]
                .trim_start_matches("x=")
                .parse::<f32>()
                .unwrap_or(0.0);
            let y = parts[4]
                .trim_start_matches("y=")
                .parse::<f32>()
                .unwrap_or(0.0);
            let z = parts[5]
                .trim_start_matches("z=")
                .parse::<f32>()
                .unwrap_or(0.0);

            println!("    {} rrrrrrrrrrrrrrrrx{} y{} z{}", username, x, y, z);

            let position = Vec3::new(x, y, z);

            //********* CREARTION ENNEMY ***************** */

            //********* ---------------- ***************** */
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

    // Spawn du joueur à la première position de départ trouvée
    'outer: for (y, row) in maze_data.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == 2 {
                let spawn_x = (x as f32 - grid_width as f32 / 2.0) * CELL_SIZE;
                let spawn_z = (y as f32 - grid_height as f32 / 2.0) * CELL_SIZE;
                commands.spawn((
                    Camera3dBundle {
                        transform: Transform::from_xyz(0.04, 1.5, 0.25),
                        ..default()
                    },
                    Player,
                ));
                // Spawn du modèle GLB du joueur
                let forward_offset = 400.0; // Distance devant la caméra
                commands.spawn((
                    SceneBundle {
                        scene: player_assets.scene_handle.clone(),
                        transform: Transform::from_xyz(spawn_x, 1.0, spawn_z - forward_offset)
                            .with_scale(Vec3::splat(0.06)), // Ajustez l'échelle selon votre modèle
                        ..default()
                    },
                    PlayerModel,
                ));
                break 'outer;
            }
        }
    }

    let mut wall_count = 0;

    // Spawn des murs selon la grille du labyrinthe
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

// Système mis à jour pour positionner le modèle devant la caméra
pub fn update_player_model(
    camera_query: Query<&Transform, (With<Player>, Without<PlayerModel>)>,
    mut model_query: Query<&mut Transform, (With<PlayerModel>, Without<Player>)>,
) {
    if let Ok(camera_transform) = camera_query.get_single() {
        if let Ok(mut model_transform) = model_query.get_single_mut() {
            // Distance à laquelle le modèle doit se trouver devant la caméra
            let forward_offset = 2.0;
            
            // Calcul de la position devant la caméra
            let forward = camera_transform.forward();
            let offset = forward * forward_offset;
            
            // Mise à jour de la position du modèle
            model_transform.translation = camera_transform.translation + Vec3::new(offset.x, -1.5, offset.z);
            
            // Gardez l'échelle actuelle
            let current_scale = model_transform.scale;
            // Rotation pour que le modèle regarde dans la même direction que la caméra
            model_transform.rotation = Quat::from_rotation_y(camera_transform.rotation.to_euler(EulerRot::YXZ).0);
            model_transform.scale = current_scale;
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