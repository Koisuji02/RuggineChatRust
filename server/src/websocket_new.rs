// ======================
// websocket.rs
// =====================

// Intro: file che gestisce le connessioni WebSocket per la chat in tempo reale

use futures_util::{SinkExt, StreamExt};  // per gestire stream WebSocket
use std::collections::HashMap;           // mappa delle connessioni attive
use std::sync::Arc;                      // smart pointer thread-safe
use std::time::{SystemTime, UNIX_EPOCH}; // per generare ID timestamp semplici
use tokio::sync::{broadcast, Mutex};     // canali async + mutex
use tokio_tungstenite::{accept_async, tungstenite::Message as TungsteniteMessage};
use crate::{models::*, SharedState};
use crate::auth::verify_jwt;

// come spiegato in main.rs, usiamo timestamp-based ID semplici, con l'aggiunta di un random per evitare collisioni nel range dei ms
fn generate_simple_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    
    let random_suffix = (timestamp % 1000) as u32;
    format!("{}{:03}", timestamp, random_suffix)
}


// UserConnection = struttura che rappresenta un utente connesso via WebSocket
#[derive(Clone)]
pub struct UserConnection {
    pub user_id: String,                    // ID univoco utente dal DB
    pub username: String,                   // username per i messaggi
    pub tx: broadcast::Sender<WsMessage>,   // canale broadcast per inviare messaggi a questo utente
}


// HashMap condiviso tra tutti i thread che mantiene tutte le connessioni WebSocket attive
// Chiave: user_id, Valore: UserConnection con canale di comunicazione
// lazy_static! permette di inizializzare strutture dati complesse staticamente
lazy_static::lazy_static! {
    static ref GLOBAL_CONNECTIONS: Arc<Mutex<HashMap<String, UserConnection>>> = 
        Arc::new(Mutex::new(HashMap::new()));
}


// Handler chiamato per ogni nuova connessione WebSocket dal client
pub async fn handle_websocket_connection(stream: tokio::net::TcpStream, state: SharedState) {

    println!("Nuova connessione WebSocket ricevuta");
    
    // WEBSOCKET HANDSHAKE: TCP -> WebSocket protocol
    let ws_stream = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            println!("Errore upgrade WebSocket: {}", e);
            return;
        }
    };
    
    println!("WebSocket upgrade completato");
    

    // SETUP CANALI DI COMUNICAZIONE
    let (mut sender, mut receiver) = ws_stream.split();  // separa lettura/scrittura
    let (tx, mut rx) = broadcast::channel::<WsMessage>(100);  // canale interno per messaggi
    
    
    // imposto lo STATO di CONNESSIONE (inizialmente non autenticato)
    let mut user_id: Option<String> = None;      // ID utente (None = non autenticato)
    let mut username: Option<String> = None;     // Nome utente
    let mut joined_groups: Vec<String> = Vec::new();  // Gruppi attivi per questa connessione
    

    // send_task gestisce messaggi dal server -> client
    let send_task = tokio::spawn(async move {
        
        while let Ok(msg) = rx.recv().await {
            match msg {
                // messaggio = ping
                WsMessage::Ping => {
                    // pong
                    if sender.send(TungsteniteMessage::Text(r#"{"type":"pong"}"#.to_string())).await.is_err() {
                        break;  // Connessione interrotta
                    }
                }
                // messaggio normale
                _ => {
                    let json_msg = match serde_json::to_string(&msg) {
                        Ok(json) => json,
                        Err(e) => {
                            println!("Errore serializzazione messaggio WebSocket: {}", e);
                            continue;  // Salta questo messaggio
                        }
                    };
                    
                    // Invia JSON al client WebSocket
                    if sender.send(TungsteniteMessage::Text(json_msg)).await.is_err() {
                        break;  // Connessione interrotta
                    }
                }
            }
        }
    });
    

    // loop che gestisce messaggi client -> server
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(TungsteniteMessage::Text(text)) => {

                // serde_json converte JSON in un enum WsMessage
                match serde_json::from_str::<WsMessage>(&text) {
                    Ok(ws_message) => {
                        if let Err(e) = handle_ws_message(
                            ws_message,
                            &state,
                            &tx,
                            &mut user_id,
                            &mut username,
                            &mut joined_groups,
                        ).await {
                            println!("Errore gestione messaggio WebSocket: {}", e);
                        }
                    }
                    Err(e) => {
                        println!("Errore parsing messaggio WebSocket: {}", e);
                    }
                }
            }

            Ok(TungsteniteMessage::Ping(_)) => {
                // invia ping
                let _ = tx.send(WsMessage::Ping);
            }

            Ok(TungsteniteMessage::Pong(_)) => {
                // se ricevuto pong dal client, connessione attiva
            }

            Ok(TungsteniteMessage::Close(_)) => {
                println!("WebSocket chiuso dal client");
                break;
            }

            Err(e) => {
                println!("Errore WebSocket: {}", e);
                break;
            }
            _ => {
                // nulla qui
            }
        }
    }
    
    // Connessione terminata - rimuovi dalle connessioni globali SOLO se corrisponde
    if let Some(uid) = &user_id {
        let mut connections = GLOBAL_CONNECTIONS.lock().await;

        if let Some(registered_conn) = connections.get(uid) {
            // confronta i canali per identificare la connessione
            if std::ptr::eq(&registered_conn.tx, &tx) {
                connections.remove(uid);
                println!("WebSocket disconnesso e rimosso dalle connessioni globali per utente: {}", uid);
            } else {
                println!("WebSocket disconnesso ma un'altra connessione per {} è ancora attiva", uid);
            }
        } else {
            println!("WebSocket disconnesso ma {} non era registrato nelle connessioni globali", uid);
        }
    } else {
        println!("WebSocket disconnesso (utente non autenticato)");
    }
    
    send_task.abort();
}


// ====================================
// FUNZIONE BROADCAST (CUORE DEL SISTEMA REAL-TIME)
// ======================================

// invia un messaggio a tutti i membri connessi di un gruppo specifico
async fn broadcast_to_group(
    group_id: &str,              // ID del gruppo destinatario
    message: WsMessage,          // msg
    state: &SharedState,         // DB per recuperare membri
    exclude_user: Option<&str>   // Opzionale [escludi questo utente (es. mittente) perchè broadcast]
) -> Result<(), String> {

    let db = state.lock().await;
    
    // trova membri del gruppo dal database
    let group_members = match db.get_group_members(group_id) {
        Ok(members) => {
            for member in &members {
                println!("Membro: {} ({})", member.username, member.id);
            }
            members
        },
        Err(e) => {
            println!("Errore recupero membri gruppo: {}", e);
            return Err(format!("Errore DB: {}", e));
        }
    };
    
    drop(db);  // Rilascia lock database (importante per performance!)
    

    // accedi alle connessioni WebSocket attive (ed elencale per i log)
    let connections = GLOBAL_CONNECTIONS.lock().await;
    let mut sent_count = 0;
    
    println!("Connessioni globali attive: {}", connections.len());
    for (user_id, connection) in &*connections {
        println!("Connessione attiva: {} ({})", connection.username, user_id);
    }
    

    // itera sui membri e invia il messaggio (escludo mittente per broadcast)
    for member in group_members {
        if let Some(exclude) = exclude_user {
            if member.id == exclude {
                continue;  // salta questo utente
            }
        }
        
        // se utente è connesso, invia messaggio
        if let Some(connection) = connections.get(&member.id) {

            if let Err(e) = connection.tx.send(message.clone()) {
                println!("Errore invio messaggio broadcast a {}: {}", member.username, e);
            } else {
                sent_count += 1;
                println!("Messaggio inviato a {}", member.username);
            }

        } else {
            // utente è membro del gruppo ma non è connesso WebSocket
            println!("Connessione non trovata per {}", member.username);
        }
    }
    
    println!("Broadcast completato: {} destinatari", sent_count);
    Ok(())
}


// smista i diversi tipi di messaggio ricevuti dal client
async fn handle_ws_message(
    message: WsMessage,      // msg
    state: &SharedState,     // DB
    tx: &broadcast::Sender<WsMessage>,  // canale per inviare risposte al client
    user_id: &mut Option<String>,       // Stato autenticazione
    username: &mut Option<String>,      // Nome utente
    joined_groups: &mut Vec<String>,    // gruppi attivi
) -> Result<(), String> {

    match message {

        // AUTENTICAZIONE -> Verifica token e registra connessione
        WsMessage::Auth { token } => {
            let db = state.lock().await;
            // Verifica JWT
            match verify_jwt(&token).ok().and_then(|c| db.get_user_by_id(&c.sub).ok().flatten()) {
                Some(user) => {
                    // Token valido - autenticazione riuscita
                    *user_id = Some(user.id.clone());
                    *username = Some(user.username.clone());

                    // aggiungi alle connessioni attive
                    {
                        let mut connections = GLOBAL_CONNECTIONS.lock().await;
                        connections.insert(user.id.clone(), UserConnection {
                            user_id: user.id.clone(),
                            username: user.username.clone(),
                            tx: tx.clone(),  // Canale per inviare messaggi a questo utente
                        });
                    }
                    

                    // AUTO-JOIN ai tuoi gruppi
                    if let Ok(user_groups) = db.get_user_groups(&user.id) {

                        for group in user_groups {
                            joined_groups.push(group.id.clone());
                            println!("Utente {} si è unito al gruppo {}", user.id, group.id);
                        }
                    }
                    
                    // invia conferma autenticazione al client
                    let _ = tx.send(WsMessage::AuthSuccess { 
                        user_id: user.id.clone(),
                        username: user.username.clone(),
                    });

                }

                None => {
                    // token non valido o scaduto
                    println!("Token WebSocket non valido");

                    let _ = tx.send(WsMessage::AuthError {
                        message: "Token non valido".to_string(),
                    });
                }
            }
        }
        

        // INVIO MESSAGGIO -> gestisce nuovi messaggi chat
        WsMessage::SendMessage { group_id, content } => {
            if let Some(uid) = user_id {
                let db = state.lock().await;
                
                // verifica membership del gruppo
                if joined_groups.contains(&group_id) {
                    match db.create_message(&group_id, uid, &content) {
                        Ok((message, sender_username)) => {
                            println!("Nuovo messaggio nel gruppo {}: {}", group_id, content);
                            
                            // BROADCAST: Invia a TUTTI i membri del gruppo (incluso mittente, perchè deve vedersi in chat scritto da lui)
                            let broadcast_msg = WsMessage::NewMessage {
                                message_id: message.id,
                                group_id: message.group_id,
                                user_id: message.user_id,
                                username: sender_username,
                                content: message.content,
                                timestamp: message.timestamp,
                            };
                            
                            drop(db); // Rilascia lock DB prima del broadcast
                            
                            if let Err(e) = broadcast_to_group(
                                &group_id,
                                broadcast_msg,
                                state,
                                None // NESSUNA ESCLUSIONE (guarda sopra)
                            ).await {
                                println!("Errore broadcast messaggio: {}", e);
                            }
                        }

                        Err(e) => {
                            println!("Errore creazione messaggio: {}", e);

                            let _ = tx.send(WsMessage::Error {
                                message: "Errore invio messaggio".to_string(),
                            });
                        }
                    }
                
                } else { // utente non passa la verifica membership
                    println!("Utente {} non autorizzato per gruppo {}", uid, group_id);

                    let _ = tx.send(WsMessage::Error {
                        message: "Non autorizzato per questo gruppo".to_string(),
                    });
                }

            } else { // utente non autenticato
                println!("Tentativo invio messaggio senza autenticazione");

                let _ = tx.send(WsMessage::Error {
                    message: "Autenticazione richiesta".to_string(),
                });
            }
        }
        
        // JOIN GROUP
        WsMessage::JoinGroup { group_id } => {
            if let Some(uid) = user_id {

                // se non è già membro, aggiungi (altrimenti ignora)
                if !joined_groups.contains(&group_id) {
                    joined_groups.push(group_id.clone());
                    println!("Utente {} si è unito al gruppo {}", uid, group_id);
                }
                
                // conferma di join
                let _ = tx.send(WsMessage::GroupJoined { group_id });
            }
        }
        
        // INVITE UTENTE
        WsMessage::InviteUser { group_id, username: target_username } => {

            if let Some(uid) = user_id {
                // se l'utente è membro del gruppo (solo se fai parte di un gruppo puoi invitare altri nel gruppo)
                if joined_groups.contains(&group_id) {
                    let mut db = state.lock().await;
                    
                    // cerca l'utente da invitare
                    match db.get_user_by_username(&target_username) {

                        Ok(Some(target_user)) => { // utente esiste

                            // Controlla se l'utente è già membro del gruppo
                            match db.is_user_member(&group_id, &target_user.id) {
                                Ok(true) => { // utente già membro
                                    let _ = tx.send(WsMessage::Error {
                                        message: format!("{} è già membro di questo gruppo", target_username),
                                    });
                                    return Ok(());
                                }
                                Ok(false) => { // utente non è membro, procedi con l'invito
                                    // Crea l'oggetto invito
                                    let invitation = crate::models::Invitation {
                                        id: generate_simple_id(),
                                        group_id: group_id.clone(),
                                        invited_user_id: target_user.id.clone(),
                                        inviter_id: uid.clone(),
                                        created_at: chrono::Utc::now(),
                                        status: crate::models::InvitationStatus::Pending,
                                    };
                                    
                                    // crea l'invito nel database
                                    match db.create_invitation(&invitation) {

                                        Ok(_) => { // invito creato
                                            println!("Invito creato: {} invita {} al gruppo {}", 
                                                  username.as_ref().unwrap_or(&"unknown".to_string()), 
                                                  target_username, group_id);
                                            
                                            let _ = tx.send(WsMessage::InviteSent {
                                                message: format!("Invito inviato a {}", target_username),
                                            });   
                                        }

                                        Err(e) => { // invito non creato
                                            println!("Errore creazione invito: {}", e);

                                            let _ = tx.send(WsMessage::Error {
                                                message: "Errore creazione invito".to_string(),
                                            });
                                        }
                                    }
                                }
                                Err(e) => { // errore controllo membership
                                    println!("Errore controllo membership: {}", e);
                                    let _ = tx.send(WsMessage::Error {
                                        message: "Errore verifica membership".to_string(),
                                    });
                                }
                            }
                        }

                        Ok(None) => { // utente non trovato, ma ricerca tutto ok
                            let _ = tx.send(WsMessage::Error {
                                message: "Utente non trovato".to_string(),
                            });
                        }

                        Err(e) => { // ricerca non ok
                            println!("Errore ricerca utente: {}", e);

                            let _ = tx.send(WsMessage::Error {
                                message: "Errore ricerca utente".to_string(),
                            });
                        }
                    }

                } else { // se utente non membro del gruppo
                    let _ = tx.send(WsMessage::Error {
                        message: "Non autorizzato per questo gruppo".to_string(),
                    });
                }
            }
        }
        
        // GET GRUPPi
        WsMessage::GetGroups => {

            if let Some(uid) = user_id {
                let db = state.lock().await;

                match db.get_user_groups(uid) {

                    Ok(groups) => { // gruppi dell'utente trovati
                        println!("Lista gruppi per {}: {} gruppi", username.as_ref().unwrap_or(&"unknown".to_string()), groups.len());

                        let _ = tx.send(WsMessage::GroupsList { groups });
                    }

                    Err(e) => { // non trovati
                        println!("Errore recupero gruppi: {}", e);

                        let _ = tx.send(WsMessage::Error {
                            message: "Errore recupero gruppi".to_string(),
                        });
                    }
                }
            }
        }

        // GET inviti (come sopra, ma per inviti pendenti)
        WsMessage::GetPendingInvitations => {

            if let Some(uid) = user_id {
                let db = state.lock().await;

                match db.get_pending_invitations_with_details(uid) {

                    Ok(invitations) => {
                        println!("Lista inviti pendenti per {}: {} inviti", 
                              username.as_ref().unwrap_or(&"unknown".to_string()), 
                              invitations.len());
                        let _ = tx.send(WsMessage::PendingInvitations { invitations });
                    }

                    Err(e) => {
                        println!("Errore recupero inviti: {}", e);
                        let _ = tx.send(WsMessage::Error {
                            message: "Errore recupero inviti".to_string(),
                        });
                    }
                }

            } else { // utente non autenticato
                let _ = tx.send(WsMessage::Error {
                    message: "Autenticazione richiesta".to_string(),
                });
            }
        }

        // ACCETTA INVITO
        WsMessage::AcceptInvitation { invitation_id } => {
            if let Some(uid) = user_id {
                let mut db = state.lock().await;
                
                match db.get_invitation(&invitation_id) {

                    Ok(Some(invitation)) => {
                        // Verifica che l'invito sia per questo utente
                        if invitation.invited_user_id == *uid {
                            // accetta l'invito
                            if let Err(e) = db.accept_invitation(&invitation_id) {
                                println!("Errore accettazione invito: {}", e);

                                let _ = tx.send(WsMessage::Error {
                                    message: "Errore accettazione invito".to_string(),
                                });

                                return Ok(());
                            }
                            
                            // aggiunta utente a gruppo
                            if let Err(e) = db.add_user_to_group(&invitation.group_id, uid) {
                                println!("Errore aggiunta utente al gruppo: {}", e);

                                let _ = tx.send(WsMessage::Error {
                                    message: "Errore aggiunta al gruppo".to_string(),
                                });

                                return Ok(());
                            }
                            
                            // get group
                            let group_name = match db.get_group_by_id(&invitation.group_id) {
                                Ok(Some(group)) => group.name,
                                _ => "Gruppo sconosciuto".to_string(),
                            };
                            
                            // aggiungo gruppo ai gruppi dell'utente
                            if !joined_groups.contains(&invitation.group_id) {
                                joined_groups.push(invitation.group_id.clone());
                            }
                            
                            println!("Invito accettato: {} si è unito al gruppo {}", 
                                  username.as_ref().unwrap_or(&"unknown".to_string()), 
                                  group_name);
                            
                            let _ = tx.send(WsMessage::InvitationAccepted { 
                                group_id: invitation.group_id.clone(),
                                group_name,
                            });
                            
                            // notifica agli altri membri del gruppo che un nuovo utente si è unito
                            let user_joined_msg = WsMessage::UserJoined { 
                                group_id: invitation.group_id.clone(),
                                username: username.as_ref().unwrap_or(&"unknown".to_string()).clone(),
                            };
                            
                            drop(db); // rilascia il lock prima del broadcast
                            
                            if let Err(e) = broadcast_to_group(
                                &invitation.group_id,
                                user_joined_msg,
                                state,
                                Some(uid) // escludi il nuovo membro dalla notifica
                            ).await {
                                println!("Errore broadcast user joined: {}", e);
                            }
                        } else {
                            let _ = tx.send(WsMessage::Error {
                                message: "Invito non autorizzato".to_string(),
                            });
                        }
                    }

                    Ok(None) => {
                        let _ = tx.send(WsMessage::Error {
                            message: "Invito non trovato".to_string(),
                        });
                    }

                    Err(e) => {
                        println!("Errore recupero invito: {}", e);
                        let _ = tx.send(WsMessage::Error {
                            message: "Errore recupero invito".to_string(),
                        });
                    }
                }

            } else {
                let _ = tx.send(WsMessage::Error {
                    message: "Autenticazione richiesta".to_string(),
                });
            }
        }

        // RIFIUTA INVITO (come sopra, ma per rifiutare, quindi più semplice)
        WsMessage::DeclineInvitation { invitation_id } => {
            if let Some(uid) = user_id {
                let mut db = state.lock().await;
                
                // ottieni i dettagli dell'invito per verificare
                match db.get_invitation(&invitation_id) {

                    Ok(Some(invitation)) => {
                        // Verifica che l'invito sia per questo utente
                        if invitation.invited_user_id == *uid {

                            // rifiuta invito
                            match db.decline_invitation(&invitation_id) {

                                Ok(_) => {
                                    println!("Invito rifiutato: {} ha rifiutato l'invito al gruppo {}", 
                                          username.as_ref().unwrap_or(&"unknown".to_string()), 
                                          invitation.group_id);
                                    
                                    let _ = tx.send(WsMessage::InvitationDeclined { 
                                        invitation_id: invitation_id.clone(),
                                    });
                                }

                                Err(e) => {
                                    println!("Rifiuto non riuscito: {}", e);

                                    let _ = tx.send(WsMessage::Error {
                                        message: "Rifiuto non riuscito".to_string(),
                                    });
                                }
                            }

                        } else {
                            let _ = tx.send(WsMessage::Error {
                                message: "Invito non autorizzato".to_string(),
                            });
                        }
                    }

                    Ok(None) => {
                        let _ = tx.send(WsMessage::Error {
                            message: "Invito non trovato".to_string(),
                        });
                    }

                    Err(e) => {
                        println!("Errore recupero invito: {}", e);
                        let _ = tx.send(WsMessage::Error {
                            message: "Errore recupero invito".to_string(),
                        });
                    }
                }

            } else {
                let _ = tx.send(WsMessage::Error {
                    message: "Autenticazione richiesta".to_string(),
                });
            }
        }
        
        // PING
        WsMessage::Ping => {
            // PONG
            let _ = tx.send(WsMessage::Pong);
        }
        
        _ => {
            // Altri tipi di messaggio non gestiti
            println!("Tipo messaggio WebSocket non gestito: {:?}", message);
        }
    }
    
    Ok(())
}
