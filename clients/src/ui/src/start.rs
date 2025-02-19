// multiplayer_fps/clients/src/ui/start.rs

use crate::window::launch_game;
use std::io::{self, Write};
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::mpsc;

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

    let socket = Arc::new(
        UdpSocket::bind("0.0.0.0:0")
            .await
            .expect("Failed to bind socket"),
    );

    // Envoi du message CONNECT au serveur
    let connect_message = format!("CONNECT {}", username);
    if let Err(e) = socket
        .send_to(connect_message.as_bytes(), &server_addr)
        .await
    {
        eprintln!("Erreur lors de l'envoi du message CONNECT: {}", e);
    }

    println!("Connected to server at {}", &server_addr);

    // Créer un canal pour signaler à la tâche tokio de s'arrêter
    let (tx, mut rx) = mpsc::channel(1);
    let socket_clone = Arc::clone(&socket);
    // Tâche tokio pour recevoir les messages initiaux (avant le lancement du jeu)
    let _handle = tokio::spawn(async move {
        let mut buffer = [0; 1024];
        loop {
            tokio::select! {
                // Vérifier si on doit s'arrêter
                _ = rx.recv() => {
                    println!("Arrêt de la réception tokio et passage à Bevy");
                    break;
                },
                // Recevoir des messages
                result = socket_clone.recv_from(&mut buffer) => {
                    match result {
                        Ok((size, _)) => {
                            let message = String::from_utf8_lossy(&buffer[..size]);
                            println!("Message reçu (avant lancement du jeu): {}", message);
                        }
                        Err(e) => eprintln!("Erreur réception données: {}", e),
                    }
                }
            }
        }
    });

    // Signal d'arrêt à la tâche tokio
    tx.send(()).await.ok();
    // Lancer le jeu avec le socket et l'adresse du serveur
    launch_game(socket, server_addr, username);
}
