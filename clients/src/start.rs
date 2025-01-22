

use std::io::{self, Write};
use tokio::net::UdpSocket;
use ui::window::*;


pub async fn run() {
    // Demande à l'utilisateur d'entrer l'adresse IP du serveur
    print!("Enter server IP address (e.g., 127.0.0.1:34254): ");
    io::stdout().flush().unwrap(); // Force l'affichage immédiat du texte
    let mut server_addr = String::new();
    io::stdin().read_line(&mut server_addr).unwrap();
    let server_addr = server_addr.trim(); // Supprime les espaces superflus

    // Demande à l'utilisateur d'entrer son nom
    print!("Enter your username: ");
    io::stdout().flush().unwrap(); // Force l'affichage immédiat du texte
    let mut username = String::new();
    io::stdin().read_line(&mut username).unwrap();
    let username = username.trim(); // Supprime les espaces superflus

    // Création du socket UDP
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .expect("Failed to bind socket");
    println!("Connected to server at {}", server_addr);

    // Envoie un message de connexion au serveur
    let message = format!("CONNECT {}", username);
    socket
        .send_to(message.as_bytes(), server_addr)
        .await
        .expect("Failed to send data");

    // Boucle pour gérer les messages du serveur
    let mut buffer = [0; 1024];
    loop {
        let (size, _) = socket
            .recv_from(&mut buffer)
            .await
            .expect("Failed to receive data");
        let received_message = String::from_utf8_lossy(&buffer[..size]);
        println!("Received: {}", received_message);

        if received_message.starts_with("Welcome") {
            println!("Connection successful! Launching the game...");
            launch_game(); // Démarre Bevy
            break;
        } else if received_message.starts_with("Error") {
            println!("Error from server: {}", received_message);
            break;
        }
    }
}
