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
        println!("Received '{}' from {}", received, addr);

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
/*         msg if msg.starts_with("DISCONNECT") => handle_disconnect(socket, clients, msg).await?,
 */        _ => {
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
    println!("Handling position message: '{}' from {}", message, addr);
    let clients_guard = clients.read().await;
    broadcast_message_to_all(socket, &clients_guard, message, &addr).await?;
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
// Dans process_message, ajoutez:


/* // Puis implémentez cette fonction:
async fn handle_disconnect(
    socket: &Arc<UdpSocket>,
    clients: &Clients,
    message: &str,
) -> Result<(), String> {
    if let Some(username) = message.split_whitespace().nth(1) {
        let mut clients_guard = clients.write().await;
        
        if clients_guard.remove(username).is_some() {
            println!("Client disconnected: {}", username);
            
            // Informer les autres clients
            let disconnect_message = format!("DISCONNECT {}", username);
            for (_, client_addr) in clients_guard.iter() {
                socket
                    .send_to(disconnect_message.as_bytes(), client_addr)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
} */