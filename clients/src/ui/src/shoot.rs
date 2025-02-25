// multiplayer_fps/clients/src/ui/shoot.rs

use bevy::ecs::entity;
use bevy::prelude::*;
use bevy::window::CursorGrabMode;
use rand::seq::SliceRandom;
use std::time::Duration;

use crate::maps::*;
use crate::window::*;


#[derive(Component)]
pub struct GameOverMessage {
    pub timer: Timer,
}
#[derive(Component)]
pub struct Bullet {
    pub speed: f32,
    pub lifetime: Timer,
}

#[derive(Component)]
pub struct Gun {
    pub fire_rate: Timer,
    pub bullet_speed: f32,
}

#[derive(Resource)]
pub struct BulletAssets {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

// Configuration des ressources de balles
pub fn setup_bullet_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let bullet_mesh = meshes.add(Mesh::from(shape::UVSphere {
        radius: 0.3,
        sectors: 16,  // Augmenter pour plus de détail
        stacks: 16,   // Augmenter pour plus de détail
    }));

    let bullet_material = materials.add(StandardMaterial {
        base_color: Color::YELLOW,
        emissive: Color::rgba_linear(1.0, 1.0, 0.0, 1.0),  // Augmenter l'intensité
        metallic: 0.8,                                      // Ajouter un effet métallique
        reflectance: 0.5,                                   // Ajouter des reflets
        perceptual_roughness: 0.2,                         // Rendre plus brillant
        ..default()
    });

    commands.insert_resource(BulletAssets {
        mesh: bullet_mesh,
        material: bullet_material,
    });
}

pub fn setup_player_gun(mut commands: Commands, player_query: Query<Entity, With<Player>>) {
    if let Ok(player_entity) = player_query.get_single() {
        info!("Attaching gun to player"); // Debug log
        commands.entity(player_entity).insert(Gun {
            fire_rate: Timer::new(Duration::from_millis(100), TimerMode::Repeating),
            bullet_speed: 50.0,
        });
    }
}
pub fn shooting_system(
    mut commands: Commands,
    mouse_input: Res<Input<MouseButton>>,
    time: Res<Time>,
    bullet_assets: Res<BulletAssets>,
    mut gun_query: Query<&mut Gun, With<Player>>,
    muzzle_query: Query<&GlobalTransform, With<WeaponMuzzle>>,
    windows: Query<&Window>,
    network: Res<NetworkResource>,
) {
    let window = windows.single();
    if window.cursor.grab_mode == bevy::window::CursorGrabMode::None {
        return; // Ne pas tirer si le curseur n'est pas capturé
    }

    // Récupérer le Gun du joueur
    if let Ok(mut gun) = gun_query.get_single_mut() {
        gun.fire_rate.tick(time.delta());

        if mouse_input.pressed(MouseButton::Left) && gun.fire_rate.finished() {
            // Récupérer la position et la rotation du marqueur (canon)
            if let Ok(muzzle_transform) = muzzle_query.get_single() {
                // Extraire la translation et la rotation de GlobalTransform
                let (_, rotation, translation) = muzzle_transform.to_scale_rotation_translation();

                // Calculer la direction droite de l'arme
                let right = rotation * Vec3::X; // Vec3::X est la direction droite dans l'espace local

                // Définir un décalage à droite (par exemple, 0.2 unités)
                let right_offset = right * 0.15;

                // Calculer la position de départ de la balle avec le décalage à droite
                let spawn_position = translation + right_offset;

                info!("Spawning bullet at muzzle position: {:?}", spawn_position);
                

                // Spawner la balle à la position ajustée
                commands.spawn((
                    PbrBundle {
                        mesh: bullet_assets.mesh.clone(),
                        material: bullet_assets.material.clone(),
                        transform: Transform::from_translation(spawn_position)
                            .with_rotation(rotation)
                            .with_scale(Vec3::splat(0.2)),
                        ..default()
                    },
                    Bullet {
                        speed: gun.bullet_speed,
                        lifetime: Timer::new(Duration::from_secs(2), TimerMode::Once),
                    },
                ));

                // Réinitialiser le timer de cadence de tir
                gun.fire_rate.reset();

                // Envoyer le message de tir au serveur
                let shot_message = format!(
                    "SHOT {} x={} y={} z={} rx={} ry={} rz={} rw={}",
                    network.username,
                    spawn_position.x,
                    spawn_position.y,
                    spawn_position.z,
                    rotation.x,
                    rotation.y,
                    rotation.z,
                    rotation.w
                );

                if let Err(e) = network
                    .socket
                    .try_send_to(shot_message.as_bytes(), network.server_addr)
                {
                    eprintln!("Erreur envoi tir: {}", e);
                }
            } else {
                error!("WeaponMuzzle not found");
            }
        }
    } else {
        error!("No player with gun found");
    }
}


pub fn update_bullets(
    mut commands: Commands,
    time: Res<Time>,
    mut bullet_query: Query<(Entity, &mut Transform, &mut Bullet)>,
    mut player_query: Query<(&mut Health, &Transform, &OtherPlayer), Without<Bullet>>,
    wall_query: Query<&Wall>,
    network: Res<NetworkResource>,
) {
    for (bullet_entity, mut bullet_transform, mut bullet) in bullet_query.iter_mut() {
        bullet.lifetime.tick(time.delta());

        if bullet.lifetime.finished() {
            commands.entity(bullet_entity).despawn();
            continue;
        }

        let movement = bullet_transform.forward() * bullet.speed * time.delta_seconds();
        let new_position = bullet_transform.translation + movement;

        //println!("Bullet position: {:?}", new_position); // Debug avec println! au lieu de info!

        let mut hit_something = false;

        // Vérifier d'abord les collisions avec les joueurs avec une hitbox plus grande
        for (mut health, player_transform, other_player) in player_query.iter_mut() {
            let player_hitbox = Vec3::new(2.0, 3.0, 2.0); // Hitbox plus grande pour faciliter les touches
            let player_min = player_transform.translation - (player_hitbox / 2.0);
            let player_max = player_transform.translation + (player_hitbox / 2.0);

            //println!("Checking player: {} at position: {:?}", other_player.username, player_transform.translation);

            if is_point_in_box(new_position, player_min, player_max) {
                //println!("🎯 Hit player: {} ! Current health: {}", other_player.username, health.value);
                health.value -= 25;
                hit_something = true;

                if health.value <= 0 {
                    println!("💀 Player {} has been eliminated!", other_player.username);
                    let death_message = format!("DEATH {}", other_player.username);
                    if let Err(e) = network.socket.try_send_to(death_message.as_bytes(), network.server_addr) {
                        eprintln!("Erreur envoi message de mort: {}", e);
                    }
                }
                break;
            }
        }

        // Vérifier les murs seulement si on n'a pas touché de joueur
        if !hit_something {
            for wall in wall_query.iter() {
                // Réduire la marge des murs pour une détection plus précise
                let wall_margin = Vec3::new(0.05, 0.05, 0.05);
                let wall_min = wall.position - (wall.size / 2.0) - wall_margin;
                let wall_max = wall.position + (wall.size / 2.0) + wall_margin;

                if is_point_in_box(new_position, wall_min, wall_max) {
                    //println!("🧱 Bullet hit wall at position: {:?}", new_position);
                    hit_something = true;
                    break;
                }
            }
        }

        if hit_something {
            commands.entity(bullet_entity).despawn();
        } else {
            bullet_transform.translation = new_position;
        }
    }
}


pub fn receive_shots(
    mut commands: Commands,
    network: Res<NetworkResource>,
    bullet_assets: Res<BulletAssets>,
) {
    let mut buffer = [0; 1024];
    
    while let Ok((size, _)) = network.socket.try_recv_from(&mut buffer) {
        let message = String::from_utf8_lossy(&buffer[..size]);
        
        if message.starts_with("SHOT") {
            let parts: Vec<&str> = message.split_whitespace().collect();
            
            if parts.len() >= 9 {
                let username = parts[1];
                if username == network.username {
                    continue;
                }
                
                let parse_coord = |s: &str| -> f32 {
                    s.split('=').nth(1).unwrap_or("0").parse().unwrap_or(0.0)
                };
                
                let position = Vec3::new(
                    parse_coord(parts[2]),
                    parse_coord(parts[3]),
                    parse_coord(parts[4])
                );
                
                let rotation = Quat::from_xyzw(
                    parse_coord(parts[5]),
                    parse_coord(parts[6]),
                    parse_coord(parts[7]),
                    parse_coord(parts[8])
                );
                
                commands.spawn((
                    PbrBundle {
                        mesh: bullet_assets.mesh.clone(),
                        material: bullet_assets.material.clone(),
                        transform: Transform::from_translation(position)
                            .with_rotation(rotation)
                            .with_scale(Vec3::splat(0.2)),
                        ..default()
                    },
                    Bullet {
                        speed: 50.0,
                        lifetime: Timer::new(Duration::from_secs(2), TimerMode::Once),
                    },
                ));
            }
        }
    }
}

// Système d'interpolation amélioré utilisant le facteur d'interpolation
pub fn interpolate_bullets(
    time: Res<Time>,
    mut bullet_query: Query<(&Bullet, &mut Transform)>,
) {
    let delta = time.delta_seconds();
    
    for (bullet, mut transform) in bullet_query.iter_mut() {
        let current_pos = transform.translation;
        let target_pos = current_pos + transform.forward() * bullet.speed * delta;
        
        // Utiliser un facteur d'interpolation basé sur la vitesse et le delta time
        let interpolation_factor = (bullet.speed * delta).min(1.0);
        transform.translation = current_pos.lerp(target_pos, interpolation_factor);
    }
}


#[derive(Component)]
pub struct HealthText;

pub fn setup_health_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        TextBundle::from_section(
            "Health: 100",
            TextStyle {
                font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                font_size: 30.0,
                color: Color::WHITE,
            },
        )
        .with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            right: Val::Px(10.0),
            ..default()
        }),
        HealthText, // Marqueur pour identifier le texte de santé
    ));
}

pub fn update_health_ui(
    player_query: Query<&Health, With<Player>>,
    mut health_text_query: Query<&mut Text, With<HealthText>>,
) {
    if let Ok(health) = player_query.get_single() {
        if let Ok(mut text) = health_text_query.get_single_mut() {
            text.sections[0].value = format!("Health: {}", health.value);
        }
    }
}
// Système modifié pour la gestion de la mort des joueurs
pub fn check_player_death(
    mut commands: Commands,
    player_query: Query<(Entity, &Health, &OtherPlayer), With<OtherPlayer>>,
    asset_server: Res<AssetServer>,
    mut other_players: ResMut<OtherPlayers>,
) {
    for (entity, health, other_player) in player_query.iter() {
        if health.value <= 0 {
            // Retirer le joueur de la carte et de la liste des joueurs
            commands.entity(entity).despawn_recursive();
            other_players.players.remove(&other_player.username);
            other_players.positions.remove(&other_player.username);
            
            println!("Joueur {} éliminé!", other_player.username);

            // Afficher un message "Ennemi éliminé!"
            commands.spawn((
                TextBundle::from_section(
                    format!("Ennemi {} éliminé!", other_player.username),
                    TextStyle {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                        font_size: 40.0,
                        color: Color::GREEN,
                    },
                )
                .with_style(Style {
                    position_type: PositionType::Absolute,
                    top: Val::Px(100.0),
                    left: Val::Percent(50.0),
                    margin: UiRect::new(Val::Px(-200.0), Val::Px(0.0), Val::Px(0.0), Val::Px(0.0)),
                    ..default()
                }),
                GameOverMessage {
                    timer: Timer::new(std::time::Duration::from_secs(3), TimerMode::Once),
                },
            ));
        }
    }
}

// Système pour gérer la propre mort du joueur
pub fn check_own_death(
    mut commands: Commands,
    mut player_query: Query<(Entity, &Health, &mut PlayerState), With<Player>>,
    asset_server: Res<AssetServer>,
    mut windows: Query<&mut Window>,
    spawn_points: Res<SpawnPoints>,
) {
    let _ = spawn_points;
    if let Ok((_entity, health, mut player_state)) = player_query.get_single_mut() {
        if health.value <= 0 && player_state.is_alive {
            player_state.is_alive = false;
            player_state.respawn_timer = Some(Timer::new(Duration::from_secs(5), TimerMode::Once));
            
            // Afficher l'écran de mort
            commands.spawn(NodeBundle {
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
            })
            .insert(DeathScreen)
            .with_children(|parent| {
                parent.spawn(TextBundle::from_section(
                    "VOUS ÊTES MORT",
                    TextStyle {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                        font_size: 120.0,
                        color: Color::RED,
                    },
                ));
                
                parent.spawn(TextBundle::from_section(
                    "Réapparition dans 5 secondes...",
                    TextStyle {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                        font_size: 40.0,
                        color: Color::WHITE,
                    },
                ))
                .insert(RespawnText);
            });

            // Libérer le curseur
            let mut window = windows.single_mut();
            window.cursor.grab_mode = CursorGrabMode::None;
            window.cursor.visible = true;
        }
    }
}


// Resource pour l'état du curseur
#[derive(Resource)]
pub enum CursorState {
    Visible,
    Hidden,
}

// Composant pour le bouton de retour au menu
#[derive(Component)]
pub struct ReturnToMenuButton;

// Système pour traiter les clics sur le bouton de retour au menu
pub fn handle_return_to_menu_button(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<ReturnToMenuButton>)>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    for interaction in interaction_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            next_state.set(GameState::Menu);
        }
    }
}

// Système pour mettre à jour l'état du curseur
pub fn update_cursor_visibility(
    cursor_state: Option<Res<CursorState>>,
    mut windows: Query<&mut Window>,
) {
    if let Some(cursor_state) = cursor_state {
        let mut window = windows.single_mut();
        match *cursor_state {
            CursorState::Visible => {
                window.cursor.grab_mode = bevy::window::CursorGrabMode::None;
                window.cursor.visible = true;
            },
            CursorState::Hidden => {
                window.cursor.grab_mode = bevy::window::CursorGrabMode::Locked;
                window.cursor.visible = false;
            },
        }
    }
}

// Système pour les messages temporaires comme "Ennemi éliminé"
pub fn update_game_over_messages(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut GameOverMessage)>,
) {
    for (entity, mut message) in query.iter_mut() {
        message.timer.tick(time.delta());
        if message.timer.finished() {
            commands.entity(entity).despawn();
        }
    }
}

#[derive(Component)]
pub struct PlayerState {
    pub is_alive: bool,
    pub respawn_timer: Option<Timer>,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            is_alive: true,
            respawn_timer: None,
        }
    }
}
pub fn setup_player(mut commands: Commands, player_query: Query<Entity, With<Player>>) {
    if let Ok(player_entity) = player_query.get_single() {
        commands.entity(player_entity).insert((
            PlayerState::default(),
            Health { value: 100 },
        ));
    }
}

#[derive(Component)]
pub struct DeathScreen;

#[derive(Component)]
pub struct RespawnText;

pub fn handle_respawn(
    mut commands: Commands,
    time: Res<Time>,
    mut player_query: Query<(&mut Health, &mut PlayerState, &mut Transform), With<Player>>,
    death_screen_query: Query<Entity, With<DeathScreen>>,
    mut respawn_text_query: Query<&mut Text, With<RespawnText>>,
    spawn_points: Res<SpawnPoints>,
    mut windows: Query<&mut Window>,
    network: Res<NetworkResource>,
) {
    if let Ok((mut health, mut player_state, mut transform)) = player_query.get_single_mut() {
        if let Some(ref mut timer) = player_state.respawn_timer {
            timer.tick(time.delta());
            
            // Update countdown text
            if let Ok(mut text) = respawn_text_query.get_single_mut() {
                let remaining = (timer.duration().as_secs_f32() - timer.elapsed_secs()).ceil() as i32;
                text.sections[0].value = format!("Réapparition dans {} secondes...", remaining);
            }
            
            if timer.finished() {
                // Réinitialiser le joueur
                player_state.is_alive = true;
                player_state.respawn_timer = None;
                health.value = 100;

                // Choisir un point de spawn aléatoire
                let mut rng = rand::thread_rng();
                if let Some(spawn_point) = spawn_points.positions.choose(&mut rng) {
                    transform.translation = Vec3::new(spawn_point.x, 1.5, spawn_point.y);
                }

                // Envoyer un message de réapparition au serveur
                let respawn_message = format!("RESPAWN {}", network.username);
                if let Err(e) = network.socket.try_send_to(respawn_message.as_bytes(), network.server_addr) {
                    eprintln!("Erreur envoi message de réapparition: {}", e);
                }

                // Nettoyer l'écran de mort
                if let Ok(death_screen) = death_screen_query.get_single() {
                    commands.entity(death_screen).despawn_recursive();
                }

                // Recapturer le curseur
                let mut window = windows.single_mut();
                window.cursor.grab_mode = CursorGrabMode::Locked;
                window.cursor.visible = false;
            }
        }
    }
}


// Modifier la fonction is_point_in_box pour être plus précise
fn is_point_in_box(point: Vec3, min: Vec3, max: Vec3) -> bool {
    // Supprimons la marge qui cause des problèmes
    point.x >= min.x && point.x <= max.x &&
    point.y >= min.y && point.y <= max.y &&
    point.z >= min.z && point.z <= max.z
}