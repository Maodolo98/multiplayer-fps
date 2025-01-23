use std::io::{self, Write};
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::{mpsc, Mutex};
use tokio::spawn;
use ui::window::*;

pub async fn run() {
    print!("Enter server IP address (e.g., 127.0.0.1:34254): ");
    io::stdout().flush().unwrap();
    let mut server_addr = String::new();
    io::stdin().read_line(&mut server_addr).unwrap();
    let server_addr = Arc::new(server_addr.trim().to_string()); // Encapsulation dans Arc

    print!("Enter your username: ");
    io::stdout().flush().unwrap();
    let mut username = String::new();
    io::stdin().read_line(&mut username).unwrap();
    let username = Arc::new(username.trim().to_string()); // Encapsulation dans Arc

    // Création du socket UDP
    let socket = Arc::new(UdpSocket::bind("0.0.0.0:0")
        .await
        .expect("Failed to bind socket"));
    println!("Connected to server at {}", server_addr);

    // Envoi du message de connexion au serveur
    let connect_message = format!("CONNECT {}", username);
    socket
        .send_to(connect_message.as_bytes(), &*server_addr)
        .await
        .expect("Failed to send data");

    // Cloner les arcs pour les partager entre les tâches
    let socket_recv = Arc::clone(&socket);
    let server_addr_recv = Arc::clone(&server_addr);
    let username_send = Arc::clone(&username);

    // Création d'un canal pour signaler l'événement de démarrage du jeu
    let (tx, mut rx) = mpsc::channel(1);

    // Tâche pour recevoir les messages
    spawn(async move {
        let mut buffer = [0; 1024];
        loop {
            let (size, _) = socket_recv
                .recv_from(&mut buffer)
                .await
                .expect("Failed to receive data");
            let received_message = String::from_utf8_lossy(&buffer[..size]);
            println!("\n{}", received_message);

            // Si le message contient "Welcome", signaler au canal
            if received_message.starts_with("Welcome") {
                let _ = tx.send(()).await; // Envoyer un signal
                break;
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
            let input = input.trim().to_string(); // Convertir en `String`

            let message = format!("MSG {}: {}", username_send, input);
            socket
                .send_to(message.as_bytes(), &*server_addr_recv)
                .await
                .expect("Failed to send data");
        }
    });

    // Attendre le signal pour démarrer le jeu
    if rx.recv().await.is_some() {
        println!("Connection successful! Launching the game...");
        launch_game(); // Appeler la fonction dans le thread principal
    }
}
