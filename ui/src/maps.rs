//maps.rs

use bevy::prelude::*;
use rand::seq::SliceRandom;
use rand::thread_rng;

#[derive(Component, Clone)]
pub struct MazeCell {
    walls: [bool; 4], // [haut, droite, bas, gauche]
}

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Wall {
    position: Vec3,
    size: Vec3,
}

pub fn setup_maze(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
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
    mut player_query: Query<&mut Transform, With<Player>>,
    wall_query: Query<&Wall, Without<Player>>,
    time: Res<Time>
) {
    let speed = 5.0;
    let collision_distance = 1.5;

    for mut transform in player_query.iter_mut() {
        let forward = transform.forward();
        let right = transform.right();
        let mut move_speed = Vec3::ZERO;
        
        if keyboard_input.pressed(KeyCode::Z) {
            move_speed += forward;
        }
        if keyboard_input.pressed(KeyCode::S) {
            move_speed -= forward;
        }
        if keyboard_input.pressed(KeyCode::Q) {
            move_speed -= right;
        }
        if keyboard_input.pressed(KeyCode::D) {
            move_speed += right;
        }

        if move_speed != Vec3::ZERO {
            let proposed_position = transform.translation + move_speed.normalize() * speed * time.delta_seconds();
            
            let collision = wall_query.iter().any(|wall| {
                let distance = proposed_position.distance(wall.position);
                distance < collision_distance
            });

            if !collision {
                transform.translation = proposed_position;
            }
        }

        // Rotation
        if keyboard_input.pressed(KeyCode::Left) {
            transform.rotate_y(2.0 * time.delta_seconds());
        }
        if keyboard_input.pressed(KeyCode::Right) {
            transform.rotate_y(-2.0 * time.delta_seconds());
        }
    }
}
