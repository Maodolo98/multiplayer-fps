// multiplayer_fps/server/src/start.rs

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::UdpSocket;
use tokio::sync::{Notify, RwLock};
use tokio::time::sleep;

type Clients = Arc<RwLock<HashMap<String, std::net::SocketAddr>>>;

const PLAYERS_TO_START: usize = 2; // Nombre minimum de joueurs requis
const WAITING_ROOM_TIMEOUT: u64 = 1; // Temps maximum d'attente en secondes

pub async fn run() {
    let socket = Arc::new(
        UdpSocket::bind("0.0.0.0:8080")
            .await
            .expect("Failed to bind socket"),
    );
    println!("Server running on 0.0.0.0:8080");

    let clients: Clients = Arc::new(RwLock::new(HashMap::new()));
    let game_started = Arc::new(RwLock::new(false));
    let game_notify = Arc::new(Notify::new());
    let mut buffer = [0; 1024];

    // Lancer la vérification de la salle d'attente
    let waiting_room_clients = Arc::clone(&clients);
    let waiting_room_game_started = Arc::clone(&game_started);
    let waiting_room_game_notify = Arc::clone(&game_notify);
    let waiting_room_socket = Arc::clone(&socket);
    tokio::spawn(async move {
        manage_waiting_room(
            waiting_room_clients,
            waiting_room_game_started,
            waiting_room_game_notify,
            waiting_room_socket,
        ).await;
    });

    loop {
        let (size, addr) = socket
            .recv_from(&mut buffer)
            .await
            .expect("Failed to receive data");

        let received = String::from_utf8_lossy(&buffer[..size]).to_string();

        // Clone les références pour les tâches asynchrones
        let socket = Arc::clone(&socket);
        let clients = Arc::clone(&clients);
        let game_started = Arc::clone(&game_started);

        tokio::spawn(async move {
            if let Err(e) = process_message(&socket, &clients, &received, addr, &game_started).await {
                eprintln!("Error processing message: {}", e);
            }
        });
    }
}

async fn manage_waiting_room(
    clients: Clients,
    game_started: Arc<RwLock<bool>>,
    game_notify: Arc<Notify>,
    socket: Arc<UdpSocket>,
) {
    println!("Waiting room started - need {} players to start the game", PLAYERS_TO_START);
    
    let mut countdown_active = false;
    let mut time_remaining = WAITING_ROOM_TIMEOUT;
    
    loop {
        // Vérifier le nombre de joueurs
        let player_count = clients.read().await.len();
        
        if *game_started.read().await {
            // Le jeu a déjà commencé, on peut arrêter la gestion de la salle d'attente
            break;
        }
        
        // Si on atteint le nombre minimum de joueurs, commencer le jeu
        if player_count >= PLAYERS_TO_START && !countdown_active {
            println!("Minimum player count reached! Starting countdown...");
            countdown_active = true;
            
            // Envoyer une notification à tous les clients
            broadcast_waiting_room_status(&socket, &clients, player_count, PLAYERS_TO_START, time_remaining).await;
        } else if player_count < PLAYERS_TO_START && countdown_active {
            // Annuler le compte à rebours si le nombre de joueurs descend en dessous du minimum
            println!("Player count below minimum. Pausing countdown.");
            countdown_active = false;
            time_remaining = WAITING_ROOM_TIMEOUT; // Réinitialiser le compte à rebours
            
            // Informer les clients
            broadcast_waiting_room_status(&socket, &clients, player_count, PLAYERS_TO_START, 0).await;
        } else if player_count < PLAYERS_TO_START {
            // Moins que le minimum, attendre plus de joueurs
            broadcast_waiting_room_status(&socket, &clients, player_count, PLAYERS_TO_START, 0).await;
        }
        
        // Si le compte à rebours est actif, le décrémenter
        if countdown_active {
            if time_remaining <= 0 {
                // Le temps est écoulé, commencer le jeu
                println!("Countdown complete! Starting game with {} players", player_count);
                
                // Marquer le jeu comme démarré
                let mut game_started_guard = game_started.write().await;
                *game_started_guard = true;
                drop(game_started_guard);
                
                // Notifier le démarrage du jeu
                game_notify.notify_waiters();
                
                // Informer tous les clients que le jeu commence
                let start_game_message = "GAME_START";
                let clients_guard = clients.read().await;
                for (username, client_addr) in clients_guard.iter() {
                    if let Err(e) = socket.send_to(start_game_message.as_bytes(), client_addr).await {
                        eprintln!("Error sending game start notification to {}: {}", username, e);
                    }
                }
                
                break;
            }
            
            // Décrémenter le compte à rebours et informer les clients
            broadcast_waiting_room_status(&socket, &clients, player_count, PLAYERS_TO_START, time_remaining).await;
            time_remaining -= 1;
        }
        
        // Attendre une seconde avant la prochaine vérification
        sleep(Duration::from_secs(1)).await;
    }
}

async fn broadcast_waiting_room_status(
    socket: &Arc<UdpSocket>,
    clients: &Clients,
    current_players: usize,
    required_players: usize,
    countdown: u64,
) {
    let clients_guard = clients.read().await;
    
    let status_message = if countdown > 0 {
        format!("WAITING_ROOM {}/{} players - Game starts in {} seconds ({}/{} max)", 
                current_players, required_players, countdown, current_players, PLAYERS_TO_START)
    } else if current_players < required_players {
        format!("WAITING_ROOM {}/{} players - Waiting for more players... ({}/{} max)", 
                current_players, required_players, current_players, PLAYERS_TO_START)
    } else {
        format!("WAITING_ROOM {}/{} players - Ready to start! ({}/{} max)", 
                current_players, required_players, current_players, PLAYERS_TO_START)
    };
    
    for (_, client_addr) in clients_guard.iter() {
        if let Err(e) = socket.send_to(status_message.as_bytes(), client_addr).await {
            eprintln!("Error sending waiting room status: {}", e);
        }
    }
}

async fn process_message(
    socket: &Arc<UdpSocket>,
    clients: &Clients,
    message: &str,
    addr: std::net::SocketAddr,
    game_started: &Arc<RwLock<bool>>,
) -> Result<(), String> {
    match message {
        msg if msg.starts_with("CONNECT") => {
            handle_connect(socket, clients, msg, addr, game_started).await?
        },
        msg if msg.starts_with("MSG") => handle_message(socket, clients, msg).await?,
        msg if msg.starts_with("POSITION") => handle_position(socket, clients, msg, addr).await?,
        msg if msg.starts_with("SHOT") => handle_shot(socket, clients, msg, addr).await?,
        msg if msg.starts_with("DEATH") => handle_death(socket, clients, msg).await?,
        msg if msg.starts_with("RESPAWN") => handle_respawn(socket, clients, msg, addr).await?,
        _ => {
            let error_message = "Error: Unknown message type";
            socket
                .send_to(error_message.as_bytes(), addr)
                .await
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}


async fn handle_position(
    socket: &Arc<UdpSocket>,
    clients: &Clients,
    message: &str,
    addr: std::net::SocketAddr,
) -> Result<(), String> {
    // Envoyer directement sans logging pour maximiser la performance
    let clients_guard = clients.read().await;
    
    // Transmettre immédiatement, sans logging superflu
    for (_, client_addr) in clients_guard.iter() {
        if client_addr != &addr {
            // Envoyer sans attendre de confirmation pour optimiser la vitesse
            let _ = socket.send_to(message.as_bytes(), client_addr).await;
        }
    }
    Ok(())
}

async fn handle_connect(
    socket: &Arc<UdpSocket>,
    clients: &Clients,
    message: &str,
    addr: std::net::SocketAddr,
    game_started: &Arc<RwLock<bool>>,
) -> Result<(), String> {
    if let Some(username) = message.split_whitespace().nth(1) {
        let mut clients_guard = clients.write().await;
        let game_started_guard = game_started.read().await;

        // Vérifier si le serveur est plein avant de continuer
        if clients_guard.len() >= PLAYERS_TO_START && !clients_guard.contains_key(username) {
            let server_full = format!("SERVER_FULL - Le serveur est complet ({}/{}). Veuillez réessayer plus tard.", 
                clients_guard.len(), PLAYERS_TO_START);
            socket
                .send_to(server_full.as_bytes(), addr)
                .await
                .map_err(|e| e.to_string())?;
            println!("Connexion refusée pour {} : serveur complet", username);
            return Ok(());
        }

        if *game_started_guard {
            // Le jeu a déjà commencé
            if clients_guard.contains_key(username) {
                // Reconnexion d'un joueur existant
                clients_guard.insert(username.to_string(), addr);
                let welcome_back = format!("RECONNECT {} - Welcome back to the game!", username);
                socket
                    .send_to(welcome_back.as_bytes(), addr)
                    .await
                    .map_err(|e| e.to_string())?;
            } else {
                // Nouveau joueur essayant de rejoindre un jeu en cours
                let game_in_progress = "GAME_IN_PROGRESS - The game has already started. Please try again later.";
                socket
                    .send_to(game_in_progress.as_bytes(), addr)
                    .await
                    .map_err(|e| e.to_string())?;
                return Ok(());
            }
        } else {
            // Le jeu n'a pas encore commencé
            if !clients_guard.contains_key(username) {
                println!("New client connected: {}", username);
                clients_guard.insert(username.to_string(), addr);

                // Informer le nouveau joueur de la salle d'attente
                let player_count = clients_guard.len();
                let waiting_room_message = format!(
                    "WAITING_ROOM {}/{} players - Waiting for more players to join... ({}/{} max)",
                    player_count, PLAYERS_TO_START, player_count, PLAYERS_TO_START
                );
                socket
                    .send_to(waiting_room_message.as_bytes(), addr)
                    .await
                    .map_err(|e| e.to_string())?;
            } else {
                let error_message = format!("Error: Username '{}' is already in use", username);
                socket
                    .send_to(error_message.as_bytes(), addr)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

async fn handle_message(
    socket: &Arc<UdpSocket>,
    clients: &Clients,
    message: &str,
) -> Result<(), String> {
    if let Some((username, msg)) = message.strip_prefix("MSG ").and_then(|m| m.split_once(": ")) {
        let clients_guard = clients.read().await;

        if let Some(addr) = clients_guard.get(username) {
            let broadcast_message = format!("{}: {}", username, msg);
            broadcast_message_to_all(socket, &clients_guard, &broadcast_message, addr).await?;
        } else {
            return Err(format!("Error: '{}' is not connected", username));
        }
    }
    Ok(())
}

async fn broadcast_message_to_all(
    socket: &Arc<UdpSocket>,
    clients: &HashMap<String, std::net::SocketAddr>,
    message: &str,
    sender_addr: &std::net::SocketAddr,
) -> Result<(), String> {
    println!("Broadcasting message: '{}' to all clients except {}", message, sender_addr);
    if clients.len()>1{

        for (username, client_addr) in clients {
            if client_addr != sender_addr {
                println!("Sending message to {}: {}", username, client_addr);
                socket
                    .send_to(message.as_bytes(), client_addr)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

async fn handle_shot(
    socket: &Arc<UdpSocket>,
    clients: &Clients,
    message: &str,
    sender_addr: std::net::SocketAddr,
) -> Result<(), String> {
    // Éviter le logging inutile qui peut ralentir le traitement
    let clients_guard = clients.read().await;
    
    // Utiliser un buffer pré-alloué pour les données du message
    let message_bytes = message.as_bytes();
    
    // Envoyer en parallèle à tous les clients
    let mut sends = Vec::new();
    for (_, client_addr) in clients_guard.iter() {
        if client_addr != &sender_addr {
            sends.push(socket.send_to(message_bytes, client_addr));
        }
    }
    
    // Attendre que tous les envois soient terminés
    for send in sends {
        if let Err(e) = send.await {
            eprintln!("Erreur d'envoi: {}", e);
        }
    }
    
    Ok(())
}
async fn handle_death(
    socket: &Arc<UdpSocket>,
    clients: &Clients,
    message: &str,
) -> Result<(), String> {
    if let Some(username) = message.split_whitespace().nth(1) {
        let mut clients_guard = clients.write().await;
        
        // Récupérer l'adresse du client tué
        if let Some(client_addr) = clients_guard.get(username).cloned() {
            // Envoyer un message GAME_OVER au client tué
            let game_over_message = format!("GAME_OVER {}", username);
            if let Err(e) = socket.send_to(game_over_message.as_bytes(), client_addr).await {
                eprintln!("Erreur lors de l'envoi du message GAME_OVER: {}", e);
            }
            
            // Supprimer le client de la liste des joueurs actifs
            clients_guard.remove(username);
            println!("Player {} has died and been removed from the game.", username);
            
            // Informer les autres joueurs de la mort
            let death_notification = format!("DEATH_PLAYERS {}", username);
            for (_, other_client_addr) in clients_guard.iter() {
                if other_client_addr != &client_addr {
                    if let Err(e) = socket.send_to(death_notification.as_bytes(), other_client_addr).await {
                        eprintln!("Erreur lors de l'envoi de la notification de mort: {}", e);
                    }
                }
            }
        }
    }
    Ok(())
}
async fn handle_respawn(
    socket: &Arc<UdpSocket>,
    clients: &Clients,
    message: &str,
    addr: std::net::SocketAddr,
) -> Result<(), String> {
    if let Some(username) = message.split_whitespace().nth(1) {
        let mut clients_guard = clients.write().await;
        
        // Réinsérer le joueur dans la liste des clients
        clients_guard.insert(username.to_string(), addr);
        
        // Informer les autres joueurs
        let respawn_notification = format!("RESPAWN {}", username);
        for (_, client_addr) in clients_guard.iter() {
            if client_addr != &addr {
                if let Err(e) = socket.send_to(respawn_notification.as_bytes(), client_addr).await {
                    eprintln!("Erreur lors de l'envoi de la notification de réapparition: {}", e);
                }
            }
        }
    }
    Ok(())
}