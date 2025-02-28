use crate::window::launch_game;
use std::io::{self, Write};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tokio::net::UdpSocket;
use tokio::sync::oneshot;

pub async fn run() {
    print!("Enter server IP address (e.g., 127.0.0.1:8080): ");
    io::stdout().flush().unwrap();
    let mut server_addr = String::new();
    io::stdin().read_line(&mut server_addr).unwrap();
    let server_addr = server_addr.trim().to_string();

    let socket = Arc::new(
        UdpSocket::bind("0.0.0.0:0")
            .await
            .expect("Failed to bind socket"),
    );

    // Boucle pour obtenir un username valide et unique
    let username = loop {
        let candidate = get_username_from_user();
        let connect_message = format!("CONNECT {}", candidate);

        // Envoi du message CONNECT au serveur
        if let Err(e) = socket
            .send_to(connect_message.as_bytes(), &server_addr)
            .await
        {
            eprintln!("Erreur lors de l'envoi du message CONNECT: {}", e);
            return;
        }

        // Attendre une réponse du serveur
        let mut buffer = [0; 1024];
        match socket.recv_from(&mut buffer).await {
            Ok((size, _)) => {
                let response = String::from_utf8_lossy(&buffer[..size]).to_string();
                if response.starts_with("WAITING_ROOM") {
                    println!("Username set to: {}", candidate);
                    break candidate; // Username accepté, sortir de la boucle
                } else if response.contains("Error: Username") {
                    println!("{}", response);
                    println!("Please try a different username.");
                    // Redemander un username
                    continue;
                } else {
                    println!("Unexpected response from server: {}", response);
                    return;
                }
            }
            Err(e) => {
                eprintln!(
                    "Erreur lors de la réception de la réponse du serveur: {}",
                    e
                );
                return;
            }
        }
    };

    println!("Connected to server at {}", &server_addr);
    println!("Waiting for the game to start...");

    // Canal pour signaler que le jeu a commencé ou qu'une erreur s'est produite
    let (game_start_tx, game_start_rx) = oneshot::channel();
    let socket_clone = Arc::clone(&socket);

    // Tâche tokio pour recevoir les messages et gérer la salle d'attente
    tokio::spawn(async move {
        let mut buffer = [0; 1024];
        let mut animation_counter = 0;

        loop {
            let result = socket_clone.recv_from(&mut buffer).await;

            match result {
                Ok((size, _)) => {
                    let message = String::from_utf8_lossy(&buffer[..size]).to_string();

                    if message.starts_with("WAITING_ROOM") {
                        print!("\r\x1B[K");
                        animation_counter = (animation_counter + 1) % 4;
                        let dots = ".".repeat(animation_counter);
                        print!("{}{}", message, dots);
                        io::stdout().flush().unwrap();
                    } else if message.starts_with("GAME_START") {
                        println!("\nGame is starting now! Good luck!");
                        let _ = game_start_tx.send(Ok(()));
                        break;
                    } else if message.starts_with("GAME_IN_PROGRESS") {
                        println!("\n{}", message);
                        println!("The server will be available for new games soon.");
                        let _ = game_start_tx.send(Err("Game already in progress".to_string()));
                        break;
                    } else if message.starts_with("SERVER_FULL") {
                        println!("\n{}", message);
                        println!("Le serveur est complet. Veuillez réessayer plus tard.");
                        let _ = game_start_tx.send(Err("Server is full".to_string()));
                        break;
                    } else {
                        println!("\nMessage reçu: {}", message);
                    }
                }
                Err(e) => {
                    eprintln!("Erreur réception données: {}", e);
                    let _ = game_start_tx.send(Err("Connection error".to_string()));
                    break;
                }
            }

            thread::sleep(Duration::from_millis(250));
        }
    });

    // Attendre que le jeu commence ou qu'une erreur se produise
    match game_start_rx.await {
        Ok(Ok(())) => {
            println!("Launching game...");
            launch_game(socket, server_addr, username);
        }
        Ok(Err(error_message)) => {
            println!("{}", error_message);
            println!("Exiting...");
        }
        Err(_) => {
            println!("Connection to server lost. Exiting...");
        }
    }
}

// Fonction pour obtenir un username valide de l'utilisateur
fn get_username_from_user() -> String {
    loop {
        print!("Enter your username : ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let trimmed = input.trim().to_string();

        if trimmed.is_empty() {
            println!("Username cannot be empty. Please try again.");
        } else if !trimmed.chars().all(|c| c.is_alphanumeric()) {
            println!("Username must contain only letters and numbers. Please try again.");
        } else if trimmed.len() > 20 {
            println!("Username must not exceed 20 characters. Please try again.");
        } else {
            return trimmed;
        }
    }
}
