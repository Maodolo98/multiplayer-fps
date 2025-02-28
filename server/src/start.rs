// multiplayer_fps/server/src/start.rs

use std::collections::HashMap;
use std::io::{self, Write};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::UdpSocket;
use tokio::sync::{Notify, RwLock};
use tokio::time::sleep;

type Clients = Arc<RwLock<HashMap<String, std::net::SocketAddr>>>;

const WAITING_ROOM_TIMEOUT: u64 = 1; // Temps maximum d'attente en secondes

pub async fn run() {
    let max_players = loop {
        print!("Entrez le nombre maximum de joueurs pour le serveur (supérieur à 0) : ");
        io::stdout()
            .flush()
            .expect("Erreur lors du flush de stdout");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Erreur lors de la lecture de l'entrée utilisateur");
        match input.trim().parse::<usize>() {
            Ok(num) if num > 0 && num <= 10 => break num, // Sortir de la boucle si valide et > 0
            _ => println!("Veuillez entrer un nombre valide supérieur à 0."),
        }
    };
    println!("Nombre maximum de joueurs défini à : {}", max_players);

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

    // Lancer la vérification de la salle d'attente avec max_players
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
            max_players, // Passer max_players
        )
        .await;
    });

    loop {
        let (size, addr) = socket
            .recv_from(&mut buffer)
            .await
            .expect("Failed to receive data");

        let received = String::from_utf8_lossy(&buffer[..size]).to_string();

        let socket = Arc::clone(&socket);
        let clients = Arc::clone(&clients);
        let game_started = Arc::clone(&game_started);

        tokio::spawn(async move {
            if let Err(e) = process_message(
                &socket,
                &clients,
                &received,
                addr,
                &game_started,
                max_players,
            )
            .await
            {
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
    max_players: usize, // Ajout du paramètre
) {
    println!(
        "Waiting room started - need {} players to start the game",
        max_players
    );

    let mut countdown_active = false;
    let mut time_remaining = WAITING_ROOM_TIMEOUT;

    loop {
        let player_count = clients.read().await.len();

        if *game_started.read().await {
            break;
        }

        if player_count >= max_players && !countdown_active {
            println!("Minimum player count reached! Starting countdown...");
            countdown_active = true;
            broadcast_waiting_room_status(
                &socket,
                &clients,
                player_count,
                max_players,
                time_remaining,
            )
            .await;
        } else if player_count < max_players && countdown_active {
            println!("Player count below minimum. Pausing countdown.");
            countdown_active = false;
            time_remaining = WAITING_ROOM_TIMEOUT;
            broadcast_waiting_room_status(&socket, &clients, player_count, max_players, 0).await;
        } else if player_count < max_players {
            broadcast_waiting_room_status(&socket, &clients, player_count, max_players, 0).await;
        }

        if countdown_active {
            if time_remaining <= 0 {
                println!(
                    "Countdown complete! Starting game with {} players",
                    player_count
                );
                let mut game_started_guard = game_started.write().await;
                *game_started_guard = true;
                drop(game_started_guard);
                game_notify.notify_waiters();

                let start_game_message = "GAME_START";
                let clients_guard = clients.read().await;
                for (username, client_addr) in clients_guard.iter() {
                    if let Err(e) = socket
                        .send_to(start_game_message.as_bytes(), client_addr)
                        .await
                    {
                        eprintln!(
                            "Error sending game start notification to {}: {}",
                            username, e
                        );
                    }
                }
                break;
            }

            broadcast_waiting_room_status(
                &socket,
                &clients,
                player_count,
                max_players,
                time_remaining,
            )
            .await;
            time_remaining -= 1;
        }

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
        format!(
            "WAITING_ROOM {}/{} players - Game starts in {} seconds ({}/{} max)",
            current_players, required_players, countdown, current_players, required_players
        )
    } else if current_players < required_players {
        format!(
            "WAITING_ROOM {}/{} players - Waiting for more players... ({}/{} max)",
            current_players, required_players, current_players, required_players
        )
    } else {
        format!(
            "WAITING_ROOM {}/{} players - Ready to start! ({}/{} max)",
            current_players, required_players, current_players, required_players
        )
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
    max_players: usize, // Ajout du paramètre
) -> Result<(), String> {
    match message {
        msg if msg.starts_with("CONNECT") => {
            handle_connect(socket, clients, msg, addr, game_started, max_players).await?
        }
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
    max_players: usize,
) -> Result<(), String> {
    if let Some(username) = message.split_whitespace().nth(1) {
        let mut clients_guard = clients.write().await;
        let game_started_guard = game_started.read().await;

        // Validation du username
        if username.is_empty() {
            let error_message = "Error: Username cannot be empty";
            socket
                .send_to(error_message.as_bytes(), addr)
                .await
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if !username.chars().all(|c| c.is_alphanumeric()) {
            let error_message = "Error: Username must contain only letters and numbers";
            socket
                .send_to(error_message.as_bytes(), addr)
                .await
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        if username.len() > 20 {
            let error_message = "Error: Username must not exceed 20 characters";
            socket
                .send_to(error_message.as_bytes(), addr)
                .await
                .map_err(|e| e.to_string())?;
            return Ok(());
        }

        if clients_guard.contains_key(username) {
            let error_message = format!("Error: Username '{}' is already in use", username);
            socket
                .send_to(error_message.as_bytes(), addr)
                .await
                .map_err(|e| e.to_string())?;
            return Ok(());
        }

        if clients_guard.len() >= max_players {
            let server_full = format!(
                "SERVER_FULL - Le serveur est complet ({}/{}). Veuillez réessayer plus tard.",
                clients_guard.len(),
                max_players
            );
            socket
                .send_to(server_full.as_bytes(), addr)
                .await
                .map_err(|e| e.to_string())?;
            println!("Connexion refusée pour {} : serveur complet", username);
            return Ok(());
        }

        if *game_started_guard {
            if clients_guard.contains_key(username) {
                clients_guard.insert(username.to_string(), addr);
                let welcome_back = format!("RECONNECT {} - Welcome back to the game!", username);
                socket
                    .send_to(welcome_back.as_bytes(), addr)
                    .await
                    .map_err(|e| e.to_string())?;
            } else {
                let game_in_progress =
                    "GAME_IN_PROGRESS - The game has already started. Please try again later.";
                socket
                    .send_to(game_in_progress.as_bytes(), addr)
                    .await
                    .map_err(|e| e.to_string())?;
                return Ok(());
            }
        } else {
            println!("New client connected: {}", username);
            clients_guard.insert(username.to_string(), addr);

            let player_count = clients_guard.len();
            let waiting_room_message = format!(
                "WAITING_ROOM {}/{} players - Waiting for more players to join... ({}/{} max)",
                player_count, max_players, player_count, max_players
            );
            socket
                .send_to(waiting_room_message.as_bytes(), addr)
                .await
                .map_err(|e| e.to_string())?;
        }
    } else {
        let error_message = "Error: No username provided";
        socket
            .send_to(error_message.as_bytes(), addr)
            .await
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

async fn handle_message(
    socket: &Arc<UdpSocket>,
    clients: &Clients,
    message: &str,
) -> Result<(), String> {
    if let Some((username, msg)) = message
        .strip_prefix("MSG ")
        .and_then(|m| m.split_once(": "))
    {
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
    println!(
        "Broadcasting message: '{}' to all clients except {}",
        message, sender_addr
    );
    if clients.len() > 1 {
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
            if let Err(e) = socket
                .send_to(game_over_message.as_bytes(), client_addr)
                .await
            {
                eprintln!("Erreur lors de l'envoi du message GAME_OVER: {}", e);
            }

            // Supprimer le client de la liste des joueurs actifs
            clients_guard.remove(username);
            println!(
                "Player {} has died and been removed from the game.",
                username
            );

            // Informer les autres joueurs de la mort
            let death_notification = format!("DEATH_PLAYERS {}", username);
            for (_, other_client_addr) in clients_guard.iter() {
                if other_client_addr != &client_addr {
                    if let Err(e) = socket
                        .send_to(death_notification.as_bytes(), other_client_addr)
                        .await
                    {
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
                if let Err(e) = socket
                    .send_to(respawn_notification.as_bytes(), client_addr)
                    .await
                {
                    eprintln!(
                        "Erreur lors de l'envoi de la notification de réapparition: {}",
                        e
                    );
                }
            }
        }
    }
    Ok(())
}
