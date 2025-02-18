//maps.rs

use bevy::prelude::*;
use bevy::input::mouse::MouseMotion;
use bevy::ui::debug::print_ui_layout_tree;
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::sync::Arc;
use tokio::net::UdpSocket;
use std::net::*;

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
                let x = parts[3].trim_start_matches("x=").parse::<f32>().unwrap_or(0.0);
                let y = parts[4].trim_start_matches("y=").parse::<f32>().unwrap_or(0.0);
                let z = parts[5].trim_start_matches("z=").parse::<f32>().unwrap_or(0.0);
                

                println!("x{} y{} z{}", x,y,z);



                let username = "..."; // Extrait du message
                let position = Vec3::new(x, y, z);
                
                // Vérifier si le joueur existe déjà - SANS modifier les entités ici
               
               // let position = Vec3::new(x, y, z);
                
                // Mettre à jour la position dans notre HashMap
              //  other_players.positions.insert(username.clone(), position);
                
                // Vérifier si le joueur existe déjà dans la scène
               /*  let player_exists = player_entities.iter()
                    .any(|(_, _, player)| player.username == username);
                
                if !player_exists {
                    // Créer une nouvelle entité pour ce joueur
                   // spawn_other_player(&mut commands, &asset_server, &username, position);
                } else {
                    // Mettre à jour la position de l'entité existante
                    for (_, mut transform, player) in player_entities.iter_mut() {
                        if player.username == username {
                            transform.translation = position;
                        }
                    }
                } */
            }
       
        
    }
}

pub fn setup_maze(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    const GRID_WIDTH: usize = 10;
    const GRID_HEIGHT: usize = 10;
    const CELL_SIZE: f32 = 5.0;
    const WALL_THICKNESS: f32 = 0.5;
    const WALL_HEIGHT: f32 = 5.0;

    // Configurer le ciel bleu
    commands.insert_resource(ClearColor(Color::rgb(0.4, 0.7, 1.0)));
    
    
     // Définir les couleurs des pierres
     let stone_light = Color::rgb(0.95, 0.87, 0.75);  // Beige clair pour les pierres
     let stone_shadow = Color::rgb(0.85, 0.77, 0.60); // Beige foncé pour les ombres
     let stone_gaps = Color::rgb(0.35, 0.35, 0.40);   // Gris foncé pour les jointures
 
    // Créer les matériaux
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

  // Ajouter le sol de couleur pierre
    let floor_size = CELL_SIZE * GRID_WIDTH as f32;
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

    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(0.0, 1.5, 0.0),
            ..default()
        },
        Player
    ));

    let mut maze_grid = vec![vec![MazeCell { 
        walls: [true; 4] 
    }; GRID_WIDTH]; GRID_HEIGHT];

    fn generate_maze(
        grid: &mut Vec<Vec<MazeCell>>, 
        x: usize, 
        y: usize
    ) {
        let mut rng = thread_rng();
        let directions = [(0, -1), (1, 0), (0, 1), (-1, 0)];
        let mut dir_indices: Vec<usize> = (0..4).collect();
        dir_indices.shuffle(&mut rng);

        for &idx in &dir_indices {
            let (dx, dy) = directions[idx];
            let new_x = x as i32 + dx;
            let new_y = y as i32 + dy;

            if new_x >= 0 && new_x < grid[0].len() as i32 && 
               new_y >= 0 && new_y < grid.len() as i32 {
                let new_x = new_x as usize;
                let new_y = new_y as usize;

                if grid[new_y][new_x].walls.iter().all(|&w| w) {
                    match idx {
                        0 => { 
                            grid[y][x].walls[0] = false; 
                            grid[new_y][new_x].walls[2] = false; 
                        }
                        1 => { 
                            grid[y][x].walls[1] = false; 
                            grid[new_y][new_x].walls[3] = false; 
                        }
                        2 => { 
                            grid[y][x].walls[2] = false; 
                            grid[new_y][new_x].walls[0] = false; 
                        }
                        3 => { 
                            grid[y][x].walls[3] = false; 
                            grid[new_y][new_x].walls[1] = false; 
                        }
                        _ => {}
                    }

                    generate_maze(grid, new_x, new_y);
                }
            }
        }
    }

    generate_maze(&mut maze_grid, 0, 0);

    // Créer les matériaux pour les murs rouges et blancs
    // let red_material = materials.add(Color::RED.into());
    // let white_material = materials.add(Color::WHITE.into());
    let mut wall_count = 0;

    // Spawn des murs externes du labyrinthe
    let half_size = (GRID_WIDTH as f32 * CELL_SIZE) / 2.0;
    
    // Mur du haut
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Mesh::from(shape::Box::new(
                GRID_WIDTH as f32 * CELL_SIZE, 
                WALL_HEIGHT, 
                WALL_THICKNESS
            ))),
            material: wall_material_light.clone(),
            transform: Transform::from_xyz(0.0, WALL_HEIGHT / 2.0, -half_size),
            ..default()
        },
        Wall {
            position: Vec3::new(0.0, WALL_HEIGHT / 2.0, -half_size),
            size: Vec3::new(GRID_WIDTH as f32 * CELL_SIZE, WALL_HEIGHT, WALL_THICKNESS)
        }
    ));

    // Mur du bas
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Mesh::from(shape::Box::new(
                GRID_WIDTH as f32 * CELL_SIZE, 
                WALL_HEIGHT, 
                WALL_THICKNESS
            ))),
            material: wall_material_shadow.clone(),
            transform: Transform::from_xyz(0.0, WALL_HEIGHT / 2.0, half_size),
            ..default()
        },
        Wall {
            position: Vec3::new(0.0, WALL_HEIGHT / 2.0, half_size),
            size: Vec3::new(GRID_WIDTH as f32 * CELL_SIZE, WALL_HEIGHT, WALL_THICKNESS)
        }
    ));

    // Mur gauche
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Mesh::from(shape::Box::new(
                WALL_THICKNESS, 
                WALL_HEIGHT, 
                GRID_HEIGHT as f32 * CELL_SIZE
            ))),
            material: wall_material_light.clone(),
            transform: Transform::from_xyz(-half_size, WALL_HEIGHT / 2.0, 0.0),
            ..default()
        },
        Wall {
            position: Vec3::new(-half_size, WALL_HEIGHT / 2.0, 0.0),
            size: Vec3::new(WALL_THICKNESS, WALL_HEIGHT, GRID_HEIGHT as f32 * CELL_SIZE)
        }
    ));

    // Mur droit
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Mesh::from(shape::Box::new(
                WALL_THICKNESS, 
                WALL_HEIGHT, 
                GRID_HEIGHT as f32 * CELL_SIZE
            ))),
            material: wall_material_shadow.clone(),
            transform: Transform::from_xyz(half_size, WALL_HEIGHT / 2.0, 0.0),
            ..default()
        },
        Wall {
            position: Vec3::new(half_size, WALL_HEIGHT / 2.0, 0.0),
            size: Vec3::new(WALL_THICKNESS, WALL_HEIGHT, GRID_HEIGHT as f32 * CELL_SIZE)
        }
    ));

    // Spawn des murs internes du labyrinthe
    for y in 0..GRID_HEIGHT {
        for x in 0..GRID_WIDTH {
            let cell = &maze_grid[y][x];
            
            let cell_x = (x as f32 - GRID_WIDTH as f32 / 2.0) * CELL_SIZE;
            let cell_y = (y as f32 - GRID_HEIGHT as f32 / 2.0) * CELL_SIZE;

            if cell.walls[0] { 
                let wall_pos = Vec3::new(cell_x, WALL_HEIGHT / 2.0, cell_y + CELL_SIZE / 2.0);
                commands.spawn((
                    PbrBundle {
                        mesh: meshes.add(Mesh::from(shape::Box::new(
                            CELL_SIZE, WALL_HEIGHT, WALL_THICKNESS
                        ))),
                        material: if wall_count % 2 == 0 { wall_material_light.clone() } else { wall_material_shadow.clone() },
                        transform: Transform::from_translation(wall_pos),
                        ..default()
                    },
                    Wall { 
                        position: wall_pos, 
                        size: Vec3::new(CELL_SIZE, WALL_HEIGHT, WALL_THICKNESS) 
                    }
                ));
                wall_count += 1;
            }
            
            if cell.walls[1] {
                let wall_pos = Vec3::new(cell_x + CELL_SIZE / 2.0, WALL_HEIGHT / 2.0, cell_y);
                commands.spawn((
                    PbrBundle {
                        mesh: meshes.add(Mesh::from(shape::Box::new(
                            WALL_THICKNESS, WALL_HEIGHT, CELL_SIZE
                        ))),
                        material: if wall_count % 2 == 0 { wall_material_light.clone() } else { wall_material_shadow.clone() },
                        transform: Transform::from_translation(wall_pos),
                        ..default()
                    },
                    Wall { 
                        position: wall_pos, 
                        size: Vec3::new(WALL_THICKNESS, WALL_HEIGHT, CELL_SIZE) 
                    }
                ));
                wall_count += 1;
            }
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
    let move_speed = 5.0;      // Vitesse de déplacement
    let mouse_sensitivity = 0.001; // Sensibilité de la souris
    let collision_distance = 0.5; // Distance de détection des murs

    // Récupérer uniquement le mouvement horizontal de la souris
    let mouse_delta = mouse_motion.iter().fold(Vec2::ZERO, |acc, ev| acc + ev.delta);

    for mut transform in player_query.iter_mut() {
        let mut move_direction = Vec3::ZERO;

        // Rotation de la caméra uniquement sur l'axe Y (horizontal)
        if mouse_delta.x != 0.0 {
            transform.rotation = transform.rotation * Quat::from_rotation_y(-mouse_delta.x * mouse_sensitivity);
        }

        // S'assurer que la hauteur reste constante
        transform.translation.y = 1.5; // Hauteur fixe du joueur

        // Déplacement vers l'avant/arrière selon la rotation actuelle
        if keyboard_input.pressed(KeyCode::Up) {
            // Calculer le déplacement en ignorant le composant vertical
            let forward = transform.forward();
            move_direction += Vec3::new(forward.x, 0.0, forward.z);
        }
        if keyboard_input.pressed(KeyCode::Down) {
            let forward = transform.forward();
            move_direction -= Vec3::new(forward.x, 0.0, forward.z);
        }
        
        // Déplacement latéral (strafing)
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
            // S'assurer que la hauteur reste constante même après le déplacement
            proposed_position.y = 1.5;

            // Vérification des collisions avec les murs
            let mut collision_detected = false;
            for wall in wall_query.iter() {
                let wall_min = wall.position - (wall.size / 2.0);
                let wall_max = wall.position + (wall.size / 2.0);

                if proposed_position.x > wall_min.x - collision_distance &&
                   proposed_position.x < wall_max.x + collision_distance &&
                   proposed_position.z > wall_min.z - collision_distance &&
                   proposed_position.z < wall_max.z + collision_distance {
                    collision_detected = true;
                    break;
                }
            }

            // Appliquer le déplacement si aucune collision n'est détectée
            if !collision_detected {
                transform.translation = proposed_position;
            }
        }
    }
}

// Système pour capturer/libérer le curseur de la souris
pub fn toggle_cursor_lock(
    keyboard_input: Res<Input<KeyCode>>,
    mut windows: Query<&mut Window>,
) {
    let mut window = windows.single_mut();
    
    if keyboard_input.just_pressed(KeyCode::Escape) {
        window.cursor.grab_mode = match window.cursor.grab_mode {
            bevy::window::CursorGrabMode::None => bevy::window::CursorGrabMode::Locked,
            _ => bevy::window::CursorGrabMode::None,
        };
        window.cursor.visible = !window.cursor.visible;
    }
}
