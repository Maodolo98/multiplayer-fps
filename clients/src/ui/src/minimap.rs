use crate::maps::{Player, Wall};
use bevy::prelude::*;
#[derive(Component)]
pub struct Minimap;
#[derive(Component)]
pub struct MinimapPlayerMarker;
const MINIMAP_SIZE: f32 = 150.0;
const MINIMAP_PADDING: f32 = 20.0;
const MARKER_SIZE: f32 = 5.0;
const MAZE_SIZE: f32 = 100.0;

pub fn setup_minimap(mut commands: Commands) {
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

pub fn update_minimap(
    player_query: Query<&Transform, With<Player>>,
    mut marker_query: Query<&mut Style, With<MinimapPlayerMarker>>,
    minimap_query: Query<&Node, With<Minimap>>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };
    let Ok(node) = minimap_query.get_single() else {
        return;
    };
    let minimap_size = node.size();

    // Taille d'une cellule dans la minimap
    let cell_size = MINIMAP_SIZE / (MAZE_SIZE / 1.0); // 5.0 est la taille d'une cellule dans le labyrinthe

    for mut style in marker_query.iter_mut() {
        // Normaliser la position du joueur par rapport à la taille du labyrinthe
        let normalized_x = (player_transform.translation.x + MAZE_SIZE / 2.0) / MAZE_SIZE;
        let normalized_z = (player_transform.translation.z + MAZE_SIZE / 2.0) / MAZE_SIZE;

        // Centrer le marqueur sur les chemins en ajustant la position
        let centered_x = (normalized_x * (minimap_size.x - cell_size))
            .max(0.0)
            .min(minimap_size.x - cell_size);
        let centered_z = (normalized_z * (minimap_size.y - cell_size))
            .max(0.0)
            .min(minimap_size.y - cell_size);

        // Ajuster la position du marqueur pour qu'il soit au centre des chemins
        style.left = Val::Px(centered_x + (cell_size - MARKER_SIZE) / 2.0);
        style.top = Val::Px(centered_z + (cell_size - MARKER_SIZE) / 2.0);
    }
}

pub fn draw_minimap_walls(
    mut commands: Commands,
    wall_query: Query<(&Wall, Entity), Added<Wall>>,
    minimap_query: Query<Entity, With<Minimap>>,
) {
    let Ok(minimap_entity) = minimap_query.get_single() else {
        return;
    };
    for (wall, _) in wall_query.iter() {
        let normalized_x = (wall.position.x + MAZE_SIZE / 2.0) / MAZE_SIZE;
        let normalized_z = (wall.position.z + MAZE_SIZE / 2.0) / MAZE_SIZE;

        // Réduire la taille des murs sur la minimap (par ex. 50% ou une valeur fixe)
        let wall_thickness = 0.5; // Facteur de finesse (ajuste cette valeur : 0.5 = moitié, 0.25 = quart, etc.)
        let wall_size = MINIMAP_SIZE * (5.0 / MAZE_SIZE) * wall_thickness; // Appliquer le facteur

        commands.entity(minimap_entity).with_children(|parent| {
            parent.spawn(NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Px(normalized_x * MINIMAP_SIZE), // Position X inchangée
                    top: Val::Px(normalized_z * MINIMAP_SIZE),  // Position Z inchangée
                    width: Val::Px(wall_size),                  // Largeur réduite
                    height: Val::Px(wall_size),                 // Hauteur réduite
                    ..default()
                },
                background_color: Color::WHITE.into(),
                ..default()
            });
        });
    }
}
