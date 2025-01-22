/* pub mod connexion;
pub mod game;
 */
use std::collections::HashSet;
use tokio::net::UdpSocket;

pub async fn run() {
    // Création du socket UDP
    let socket = UdpSocket::bind("0.0.0.0:34254")
        .await
        .expect("Failed to bind socket");
    println!("Server running on 0.0.0.0:34254");

    // Ensemble pour suivre les clients connectés
    let mut clients: HashSet<String> = HashSet::new();

    let mut buffer = [0; 1024];
    loop {
        // Réception d'un message d'un client
        let (size, addr) = socket
            .recv_from(&mut buffer)
            .await
            .expect("Failed to receive data");

        let received = String::from_utf8_lossy(&buffer[..size]);
        println!("Received '{}' from {}", received, addr);

        if received.starts_with("CONNECT") {
            // Gestion des messages "CONNECT <username>"
            if let Some(username) = received.split_whitespace().nth(1) {
                if clients.insert(username.to_string()) {
                    println!("New client connected: {}", username);

                    // Envoi du message de bienvenue
                    let welcome_message = format!("Welcome {}!", username);
                    socket
                        .send_to(welcome_message.as_bytes(), addr)
                        .await
                        .expect("Failed to send data");
                } else {
                    println!("Username '{}' is already connected", username);

                    // Envoi d'un message d'erreur si le nom est déjà utilisé
                    let error_message = format!("Error: Username '{}' is already in use", username);
                    socket
                        .send_to(error_message.as_bytes(), addr)
                        .await
                        .expect("Failed to send data");
                }
            } else {
                println!("Invalid CONNECT message received");

                // Envoi d'un message d'erreur pour un message mal formé
                let error_message = "Error: Invalid CONNECT message format";
                socket
                    .send_to(error_message.as_bytes(), addr)
                    .await
                    .expect("Failed to send data");
            }
        } else {
            println!("Unknown message type received");

            // Envoi d'un message d'erreur pour un type de message inconnu
            let error_message = "Error: Unknown message type";
            socket
                .send_to(error_message.as_bytes(), addr)
                .await
                .expect("Failed to send data");
        }
    }
}
