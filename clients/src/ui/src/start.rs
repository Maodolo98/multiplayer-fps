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
        return;
    }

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
                        // Afficher le message de la salle d'attente avec une animation
                        print!("\r\x1B[K"); // Effacer la ligne courante
                        animation_counter = (animation_counter + 1) % 4;
                        let dots = ".".repeat(animation_counter);
                        print!("{}{}", message, dots);
                        io::stdout().flush().unwrap();
                    } else if message.starts_with("GAME_START") {
                        // Le jeu commence
                        println!("\nGame is starting now! Good luck!");

                        // Signaler que le jeu a commencé
                        let _ = game_start_tx.send(Ok(()));
                        break;
                    } else if message.starts_with("GAME_IN_PROGRESS") {
                        // Jeu déjà en cours
                        println!("\n{}", message);
                        println!("The server will be available for new games soon.");

                        // Signaler une erreur pour arrêter le client
                        let _ = game_start_tx.send(Err("Game already in progress".to_string()));
                        break;
                    } else if message.starts_with("SERVER_FULL") {
                        // Serveur plein
                        println!("\n{}", message);
                        println!("Le serveur est complet. Veuillez réessayer plus tard.");

                        // Signaler une erreur pour arrêter le client
                        let _ = game_start_tx.send(Err("Server is full".to_string()));
                        break;
                    } else {
                        // Autres messages
                        println!("\nMessage reçu: {}", message);
                    }
                }
                Err(e) => {
                    eprintln!("Erreur réception données: {}", e);
                    // En cas d'erreur, signaler pour arrêter le client
                    let _ = game_start_tx.send(Err("Connection error".to_string()));
                    break;
                }
            }

            // Petit délai pour éviter de consommer trop de CPU avec l'animation
            thread::sleep(Duration::from_millis(250));
        }
    });

    // Attendre que le jeu commence ou qu'une erreur se produise
    match game_start_rx.await {
        Ok(Ok(())) => {
            // Le jeu a commencé normalement
            println!("Launching game...");
            // Lancer le jeu avec le socket et l'adresse du serveur
            launch_game(socket, server_addr, username);
        }
        Ok(Err(error_message)) => {
            // Une erreur s'est produite (serveur plein ou jeu en cours)
            println!("{}", error_message);
            println!("Exiting...");
        }
        Err(_) => {
            // Le canal a été fermé sans qu'on reçoive de signal
            println!("Connection to server lost. Exiting...");
        }
    }
}
