use std::collections::HashMap;
use tokio::net::UdpSocket;

pub async fn run() {
    let socket = UdpSocket::bind("0.0.0.0:34254")
        .await
        .expect("Failed to bind socket");
    println!("Server running on 0.0.0.0:34254");

    let mut clients: HashMap<String, std::net::SocketAddr> = HashMap::new();
    let mut buffer = [0; 1024];

    loop {
        let (size, addr) = socket
            .recv_from(&mut buffer)
            .await
            .expect("Failed to receive data");

        let received = String::from_utf8_lossy(&buffer[..size]);
        println!("Received '{}' from {}", received, addr);

        if received.starts_with("CONNECT") {
            // Gestion des messages "CONNECT <username>"
            if let Some(username) = received.split_whitespace().nth(1) {
                if !clients.contains_key(username) {
                    println!("New client connected: {}", username);
                    clients.insert(username.to_string(), addr);

                    let welcome_message = format!("Welcome {}! You can now chat with others.", username);
                    socket
                        .send_to(welcome_message.as_bytes(), addr)
                        .await
                        .expect("Failed to send data");
                } else {
                    let error_message = format!("Error: Username '{}' is already in use", username);
                    socket
                        .send_to(error_message.as_bytes(), addr)
                        .await
                        .expect("Failed to send data");
                }
            }
        } else if received.starts_with("MSG") {
            // Gestion des messages "MSG <username>: <message>"
            if let Some((username, message)) = received.strip_prefix("MSG ").and_then(|msg| msg.split_once(": ")) {
                if clients.contains_key(username) {
                    let broadcast_message = format!("{}: {}", username, message);
                    for (client_username, client_addr) in &clients {
                        if client_username != username {
                            socket
                                .send_to(broadcast_message.as_bytes(), client_addr)
                                .await
                                .expect("Failed to send data");
                        }
                    }
                } else {
                    let error_message = format!("Error: You are not connected as '{}'", username);
                    socket
                        .send_to(error_message.as_bytes(), addr)
                        .await
                        .expect("Failed to send data");
                }
            }
        } else {
            let error_message = "Error: Unknown message type";
            socket
                .send_to(error_message.as_bytes(), addr)
                .await
                .expect("Failed to send data");
        }
    }
}
