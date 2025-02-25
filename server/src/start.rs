// multiplayer_fps/server/src/start.rs

use std::collections::HashMap;
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::RwLock;

type Clients = Arc<RwLock<HashMap<String, std::net::SocketAddr>>>;

pub async fn run() {
    let socket = Arc::new(
        UdpSocket::bind("0.0.0.0:34254")
            .await
            .expect("Failed to bind socket"),
    );
    println!("Server running on 0.0.0.0:34254");

    let clients: Clients = Arc::new(RwLock::new(HashMap::new()));
    let mut buffer = [0; 1024];

    loop {
        let (size, addr) = socket
            .recv_from(&mut buffer)
            .await
            .expect("Failed to receive data");

        let received = String::from_utf8_lossy(&buffer[..size]).to_string();
        //println!("Received '{}' from {}", received, addr);

        // Cloner les références pour les tâches asynchrones
        let socket = Arc::clone(&socket);
        let clients = Arc::clone(&clients);

        tokio::spawn(async move {
            if let Err(e) = process_message(&socket, &clients, &received, addr).await {
                eprintln!("Error processing message: {}", e);
            }
        });
    }
}

async fn process_message(
    socket: &Arc<UdpSocket>,
    clients: &Clients,
    message: &str,
    addr: std::net::SocketAddr,
) -> Result<(), String> {
    match message {
        msg if msg.starts_with("CONNECT") => handle_connect(socket, clients, msg, addr).await?,
        msg if msg.starts_with("MSG") => handle_message(socket, clients, msg).await?,
        msg if msg.starts_with("POSITION") => handle_position(socket, clients, msg, addr).await?,
        msg if msg.starts_with("SHOT") => handle_shot(socket, clients, msg, addr).await?,
        msg if msg.starts_with("DEATH") => handle_death(socket, clients, msg).await?,
        msg if msg.starts_with("RESPAWN") => handle_respawn(socket, clients, msg, addr).await?,
      //  msg if msg.starts_with("PLAYER_KILLED") => handle_Death(socket, clients, msg, addr).await?,
 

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
) -> Result<(), String> {
    if let Some(username) = message.split_whitespace().nth(1) {
        let mut clients_guard = clients.write().await;

        if !clients_guard.contains_key(username) {
            println!("New client connected: {}", username);
            clients_guard.insert(username.to_string(), addr);

            let welcome_message = format!("Welcome {}! You can now chat with others.", username);
            socket
                .send_to(welcome_message.as_bytes(), addr)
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