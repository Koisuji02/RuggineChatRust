// ======================
// main.rs
// ======================

// Intro:
// File principale del server Ruggine; offre 2 modalità di comunicazione:
// 1. HTTP API (porta 3001) - per operazioni statiche: registrazione, login, gestione gruppi
// 2. WebSocket (porta 3002) - per chat in tempo reale tra utenti

// ARCHITETTURA SEMPLIFICATA:
// - DB condiviso tra entrambi i server
// - Logging con println!
// - Error handling facile con Result<T, String>
// - ID generation timestamp-based


// ======================
// Import delle librerie
// ======================

// AXUM (framework web moderno per Rust)
use axum::{
    extract::Extension,           // per condividere DB tra tutte le routes
    routing::{get, post},        // metodi HTTP
    Router                      // per definire la tabella di routing API
};

// STANDARD LIBRARY e TOKIO (asincrono)
use std::{net::SocketAddr, sync::Arc};
use tokio::sync::Mutex;

// CORS (comunicazione tra server React e server Rust)
use tower_http::cors::CorsLayer;


// ===================================================
// MODULI (ovvero i file Rust)
// ===================================================

mod cpu_logger;        // logging CPU periodico (multipiattaforma)
mod auth;             // autenticazione: JWT + password hashing
mod database;        // DB SQLite per utenti, gruppi, messaggi
mod handlers;        // handlers per richieste HTTP API REST  
mod models;          // models per definire strutture dati e tipi
mod websocket_new;   // gestisce WebSocket per chat real-time

use database::Database;
// Arc<Mutex<Database>> significa:
// - Arc -> per condivisione sicura tra thread multipli
// - Mutex -> solo un thread alla volta può scrivere sul database
// Questo permette a HTTP server e WebSocket server di condividere lo stesso database senza conflitti di accesso concorrente
type SharedState = Arc<Mutex<Database>>;


// ======================
// Entry Point del Server
// ======================
//
// #[tokio::main] = Configura il runtime asincrono di Rust
// async fn = Funzione che può "aspettare" operazioni (in questo caso, network e DB)
// Result<(), String> = Può restituire successo () o errore String [error handling base]

#[tokio::main]  
async fn main() -> Result<(), String> {
    // Avvia logging CPU ogni 2 minuti (NON blocca la chat)
    let _cpu_log_handle = cpu_logger::start_logging("server_cpu.log".into()).await;

    // INIZIALIZZAZIONE DATABASE:
    // - connessione a SQLite (crea ruggine.db se non esiste)
    // - creazione tabelle (users, groups, group_members, messages, invitations)
    // - verifica integrità schema database
    let db = Database::new("ruggine.db").await.map_err(|e| format!("Errore database: {}", e))?;
    
    // CONDIVISIONE STATO (come detto sopra questo permette a HTTP server e WebSocket server di usare lo stesso database)
    let shared_state: SharedState = Arc::new(Mutex::new(db));

    // CONFIGURAZIONE CORS (solo per sviluppo, perchè troppo permissiva):
    // - allow_origin(Any): Accetta richieste da qualsiasi dominio
    // - allow_methods(Any): Accetta GET, POST, PUT, DELETE, etc.
    // - allow_headers(Any): Accetta qualsiasi header HTTP
    let cors = CorsLayer::permissive()
        .allow_origin(tower_http::cors::Any)     
        .allow_methods(tower_http::cors::Any)    
        .allow_headers(tower_http::cors::Any);

    // Router::new() crea una "tabella di routing" che mappa -> "Se arriva richiesta HTTP X, chiama funzione Y"
    let app = Router::new()
        
        // AUTENTICAZIONE
        .route("/api/register", post(handlers::register_user))  // crea nuovo account
        .route("/api/login", post(handlers::login_user))        // autentica e ricevi token
        
        // GESTIONE GRUPPI
        .route("/api/groups", get(handlers::list_groups))                    // lista i miei gruppi
        .route("/api/groups", post(handlers::create_group))                  // crea nuovo gruppo
        .route("/api/groups/:group_id/invite", post(handlers::invite_to_group)) // invita utente
        .route("/api/groups/:group_id/join", post(handlers::join_group))      // accetta invito
        .route("/api/groups/:group_id/messages", get(handlers::get_messages)) // carica chat

        // Health check: verifica che il server sia operativo
        .route("/health", get(|| async { "Ruggine Server OK" }))
        
        // MIDDLEWARE
        .layer(cors)                              // abilita CORS su tutto
        .layer(Extension(shared_state.clone()));  // condivide DB con tutte le routes

    
    // CONFIGURAZIONE INDIRIZZI RETE (Dual-Server Architecture)
    
    // HTTP SERVER (porta 3001) [per operazioni request-response]
    let http_addr = SocketAddr::from(([0, 0, 0, 0], 3001));

    // WEBSOCKET SERVER (porta 3002) [per comunicazione real-time]
    let ws_addr = SocketAddr::from(([0, 0, 0, 0], 3002));
    
    println!("Server HTTP in ascolto su http://{}", http_addr);
    println!("Server WebSocket in ascolto su ws://{}", ws_addr);

    // SETUP HTTP SERVER:
    // - TcpListener.bind(): ascolta sulla porta 3001
    // - axum::serve(): collega il router alle richieste in arrivo
    let http_server = {
        let listener = tokio::net::TcpListener::bind(http_addr).await
            .map_err(|e| format!("Errore bind HTTP: {}", e))?;
        axum::serve(listener, app)  // Axum gestisce tutto automaticamente (gestione automatica di: parsing JSON, routing, CORS, error responses)
    };

    // SETUP WEBSOCKET SERVER [a differenza del HTTP server (che usa Axum), WebSocket richiede gestione manuale delle connessioni perché: ogni utente mantiene una connessione persistente, dobbiamo gestire stato per utente (autenticazione, gruppi), broadcast di messaggi a gruppi di utenti specifici]
    let ws_server = {
        let listener = tokio::net::TcpListener::bind(ws_addr).await
            .map_err(|e| format!("Errore bind WebSocket: {}", e))?;
        async move {
            // LOOP INFINITO (ascolta nuove connessioni WebSocket)
            while let Ok((stream, _)) = listener.accept().await {
                let state = shared_state.clone();  // ogni connessione ha accesso al DB condiviso
                // spawn perchè ogni utente connesso ha un task dedicato (permette gestione simultanea di più utenti)
                tokio::spawn(async move {
                    websocket_new::handle_websocket_connection(stream, state).await;
                });
            }
        }
    };

    // tokio::select! esegue entrambi i server in parallelo (esecuzione simultanea) così che:
    // - se uno termina/crasha, l'altro può continuare
    // - gestione graceful shutdown
    // - uso ottimale della CPU (single-threaded async)
    tokio::select! {

        // caso http_server -> gestione richieste HTTP
        result = http_server => {
            if let Err(e) = result {
                return Err(format!("Errore HTTP server: {}", e));
            }
        }
        // caso ws_server -> gestione WebSocket
        _ = ws_server => {
            println!("Server WebSocket terminato");
        }
    }

    Ok(())  
}