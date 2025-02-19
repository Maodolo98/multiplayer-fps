// multiplayer_fps/clients/src/ui/minimap.rs
use bevy::prelude::*;
use crate::maps::{Player, Wall};

// Nouveaux composants pour la mini-carte
#[derive(Component)]
pub struct Minimap;

#[derive(Component)]
pub struct MinimapPlayerMarker;

// Constantes pour la mini-carte
const MINIMAP_SIZE: f32 = 200.0;
const MINIMAP_PADDING: f32 = 20.0;
const MARKER_SIZE: f32 = 10.0;

// Fonction de configuration de la mini-carte
pub fn setup_minimap(mut commands: Commands) {
    // Conteneur principal de la mini-carte
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    width: Val::Px(MINIMAP_SIZE),
                    height: Val::Px(MINIMAP_SIZE),
                    position_type: PositionType::Absolute,
                    right: Val::Px(MINIMAP_PADDING),
                    top: Val::Px(MINIMAP_PADDING),
                    ..default()
                },
                background_color: Color::rgba(0.0, 0.0, 0.0, 0.5).into(),
                ..default()
            },
            Minimap,
        ))
        // Marqueur du joueur
        .with_children(|parent| {
            parent.spawn((
                NodeBundle {
                    style: Style {
                        width: Val::Px(MARKER_SIZE),
                        height: Val::Px(MARKER_SIZE),
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        ..default()
                    },
                    background_color: Color::RED.into(),
                    ..default()
                },
                MinimapPlayerMarker,
            ));
        });
}

// Système de mise à jour de la position du joueur sur la mini-carte
pub fn update_minimap(
    player_query: Query<&Transform, With<Player>>,
    mut marker_query: Query<&mut Style, With<MinimapPlayerMarker>>,
    minimap_query: Query<&Node, With<Minimap>>,
) {
    let player_transform = if let Ok(transform) = player_query.get_single() {
        transform
    } else {
        return;
    };

    let minimap_size = if let Ok(node) = minimap_query.get_single() {
        node.size()
    } else {
        return;
    };

    // Conversion des coordonnées du monde en coordonnées de la mini-carte
    for mut style in marker_query.iter_mut() {
        // Normalisation de la position du joueur par rapport à la taille du labyrinthe
        let normalized_x = (player_transform.translation.x + 25.0) / 50.0; // Ajuster selon la taille réelle du labyrinthe
        let normalized_z = (player_transform.translation.z + 25.0) / 50.0;

        // Conversion en pixels pour la mini-carte
        style.left = Val::Px((normalized_x * (minimap_size.x - MARKER_SIZE)).max(0.0).min(minimap_size.x - MARKER_SIZE));
        style.top = Val::Px((normalized_z * (minimap_size.y - MARKER_SIZE)).max(0.0).min(minimap_size.y - MARKER_SIZE));
    }
}

// Système pour dessiner les murs sur la mini-carte
pub fn draw_minimap_walls(
    mut commands: Commands,
    wall_query: Query<(&Wall, Entity), Added<Wall>>,
    minimap_query: Query<Entity, With<Minimap>>,
) {
    let minimap_entity = if let Ok(entity) = minimap_query.get_single() {
        entity
    } else {
        return;
    };

    for (wall, _) in wall_query.iter() {
        let normalized_x = (wall.position.x + 25.0) / 50.0;
        let normalized_z = (wall.position.z + 25.0) / 50.0;
        
        // Calcul de la taille du mur sur la mini-carte
        let wall_width = if wall.size.x > wall.size.z { 
            MINIMAP_SIZE * 0.1 
        } else { 
            2.0 
        };
        let wall_height = if wall.size.z > wall.size.x { 
            MINIMAP_SIZE * 0.1 
        } else { 
            2.0 
        };

        commands.entity(minimap_entity).with_children(|parent| {
            parent.spawn(NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Px(normalized_x * MINIMAP_SIZE),
                    top: Val::Px(normalized_z * MINIMAP_SIZE),
                    width: Val::Px(wall_width),
                    height: Val::Px(wall_height),
                    ..default()
                },
                background_color: Color::WHITE.into(),
                ..default()
            });
        });
    }
}