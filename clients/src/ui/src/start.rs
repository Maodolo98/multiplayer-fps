use std::io::{self, Write};
use std::sync::{Arc, RwLockReadGuard};
use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tokio::spawn;

use crate::window::launch_game;



pub async fn run() {
    print!("Enter server IP address (e.g., 127.0.0.1:34254): ");
    io::stdout().flush().unwrap();
    let mut server_addr = String::new();
    io::stdin().read_line(&mut server_addr).unwrap();
    let server_addr = server_addr.trim().to_string();

    print!("Enter your username: ");
    io::stdout().flush().unwrap();
    let mut username = String::new();
    io::stdin().read_line(&mut username).unwrap();
    username = username.trim().to_string();
 
   // let player = Clients { username };

    let socket = Arc::new(
        UdpSocket::bind("0.0.0.0:0")
            .await
            .expect("Failed to bind socket"),
    );
    println!("Connected to server at {}", &server_addr);

    let socket_clone = Arc::clone(&socket);
    let _server_addr_clone = server_addr.clone();

    // Tâche pour la réception des messages
    spawn(async move {
        let mut buffer = [0; 1024];
        loop {
            match socket_clone.recv_from(&mut buffer).await {
                Ok((size, _)) => {
                    let message = String::from_utf8_lossy(&buffer[..size]);
                    if message.starts_with("POSITION") {
                        println!("Position update received: {}", message);
                    }
                }
                Err(e) => eprintln!("Error receiving data: {}", e),
            }
        }
    });

    // Lancer le jeu avec le socket et l'adresse du serveur
    launch_game(socket, server_addr,username);
}


// Envoyer le message de connexion au serveur
async fn send_connect_message(
    socket: &Arc<UdpSocket>,
    server_addr: &Arc<String>,
    username: &Arc<String>,
) -> Result<(), String> {
    let connect_message = format!("CONNECT {}", username);
    socket
        .send_to(connect_message.as_bytes(), &**server_addr)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

// Envoyer un message utilisateur au serveur
async fn send_message(
    socket: &Arc<UdpSocket>,
    server_addr: &Arc<String>,
    username: &Arc<String>,
    message: &str,
) -> Result<(), String> {
    let formatted_message = format!("MSG {}: {}", username, message);
    socket
        .send_to(formatted_message.as_bytes(), &**server_addr)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())

    
}

async fn handle_received_message(
    message: &str,
    tx: &mpsc::Sender<()>,
) -> Result<(), String> {
    match message {
        msg if msg.starts_with("Welcome") => {
            println!("{}", msg);
            let _ = tx.send(()).await;
        }
        msg if msg.starts_with("Error") => {
            eprintln!("{}", msg);
        }
        msg if msg.starts_with("POSITION") => {
            println!("Mise à jour de position reçue: {}", msg);
        }
        msg => {
            println!("Message du serveur: {}", msg);
        }
    }
    Ok(())
}
