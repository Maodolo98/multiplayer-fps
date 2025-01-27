use std::io::{self, Write};
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::{mpsc, Mutex};
use tokio::spawn;
use ui::window::*;

// Fonction principale pour exécuter le client
pub async fn run() {
    // Demander à l'utilisateur l'adresse du serveur
    print!("Enter server IP address (e.g., 127.0.0.1:34254): ");
    io::stdout().flush().unwrap();
    let mut server_addr = String::new();
    io::stdin().read_line(&mut server_addr).unwrap();
    let server_addr = Arc::new(server_addr.trim().to_string());

    // Demander à l'utilisateur son nom d'utilisateur
    print!("Enter your username: ");
    io::stdout().flush().unwrap();
    let mut username = String::new();
    io::stdin().read_line(&mut username).unwrap();
    let username = Arc::new(username.trim().to_string());

    // Création du socket UDP
    let socket = Arc::new(
        UdpSocket::bind("0.0.0.0:0")
            .await
            .expect("Failed to bind socket"),
    );
    println!("Connected to server at {}", server_addr);

    // Envoyer le message de connexion
    send_connect_message(&socket, &server_addr, &username)
        .await
        .expect("Failed to send connection message");

    // Canal pour la communication entre tâches
    let (tx, mut rx) = mpsc::channel(1);

    // Clonage des arcs pour les tâches
    let socket_recv = Arc::clone(&socket);
    let username_send = Arc::clone(&username);
    let server_addr_recv = Arc::clone(&server_addr);

    // Tâche pour gérer la réception des messages
    spawn(async move {
        let mut buffer = [0; 1024];
        loop {
            let (size, _) = socket_recv
                .recv_from(&mut buffer)
                .await
                .expect("Failed to receive data");
            let received_message = String::from_utf8_lossy(&buffer[..size]);

            // Gérer le message reçu
            if let Err(e) = handle_received_message(&received_message, &tx).await {
                eprintln!("Error handling message: {}", e);
            }
        }
    });

    // Tâche pour envoyer des messages
    spawn(async move {
        let mut input = String::new();
        loop {
            print!("Your message: ");
            io::stdout().flush().unwrap();
            input.clear();
            io::stdin().read_line(&mut input).unwrap();
            let input = input.trim().to_string();

            if let Err(e) = send_message(&socket, &server_addr_recv, &username_send, &input).await {
                eprintln!("Error sending message: {}", e);
            }
        }
    });

    // Attendre un signal du canal
    if rx.recv().await.is_some() {
        println!("Connection successful! Launching the game...");
        launch_game(); // Fonction pour lancer le jeu
    }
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

// Gérer les messages reçus du serveur
async fn handle_received_message(
    message: &str,
    tx: &mpsc::Sender<()>,
) -> Result<(), String> {
    match message {
        msg if msg.starts_with("Welcome") => {
            println!("{}", msg);
            let _ = tx.send(()).await; // Signaler la connexion réussie
        }
        msg if msg.starts_with("Error") => {
            eprintln!("{}", msg);
        }
        msg => {
            println!("Message from server: {}", msg);
        }
    }
    Ok(())
}

