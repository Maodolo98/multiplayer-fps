// multiplayer_fps/server/src/main.rs

use server::start::run; // Importez la fonction `run` définie dans lib.rs

#[tokio::main]
async fn main() {
    // Démarrage du serveur
    println!("Starting the server...");
    run().await; // Appel à la fonction run définie dans lib.rs
}
