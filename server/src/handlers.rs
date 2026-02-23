// ======================
// handlers.rs
// =====================

// Intro: file che contiene gli handlers per le richieste HTTP API REST


use axum::{
    extract::{Extension, Path, Query},  // estrarre dati dalle richieste HTTP
    http::StatusCode,                   // codici di risposta HTTP
    response::IntoResponse,             // trait per convertire in risposta HTTP
    Json,                              // gestire JSON
};
use serde::Deserialize;               // Per deserializzare JSON in struct
use serde_json::Value;                // Per JSON generic
use crate::{
    models::*,      // Le nostre strutture dati
    SharedState,    // Tipo per condividere database tra handler
};
use crate::auth::{hash_password, verify_password, generate_jwt, verify_jwt};


// ----- HANDLERS UTENTI ---

// POST /api/register - Registrazione nuovo utente
pub async fn register_user(
    Extension(state): Extension<SharedState>,  // DB
    Json(req): Json<RegisterRequest>,          // Body
) -> impl IntoResponse {

    let username = req.username.trim();
    let password = req.password.trim();
    
    // VALIDAZIONE INPUT
    if username.is_empty() || username.len() > 50 || password.len() < 6 {
        return (
            StatusCode::BAD_REQUEST,  // 400 Bad Request
            Json(serde_json::json!({"error": "Username/password non validi"})),
        );
    }
    

    let mut db = state.lock().await;  // accesso DB
    
    // controlla se username già esiste
    match db.get_user_by_username(username) {

        Ok(Some(_)) => { // Username già in uso
            return (
                StatusCode::CONFLICT,  // 409 Conflict
                Json(serde_json::json!({"error": "Username già in uso"})),
            );
        }

        Ok(None) => {// Username libero, procediamo
        }

        Err(e) => { // Errore DB
            println!("Errore database durante verifica username: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,  // 500 Internal Server Error
                Json(serde_json::json!({"error": "Errore interno del server"})),
            );
        }
    }
    

    // CREAZIONE NUOVO UTENTE
    let pw_hash = match hash_password(password) {
        Ok(h) => h,
        Err(e) => {
            println!("Errore hash password: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore interno del server"})),
            );
        }
    };

    let user = User::new_with_hash(username.to_string(), pw_hash);
    
    match db.create_user(&user) {

        Ok(_) => { // successo
            println!("Nuovo utente registrato: {} ({})", user.username, user.id);
            
            // Genera JWT per login immediato
            let token = match generate_jwt(&user.id, &user.username, 24) {
                Ok(t) => t,
                Err(e) => {
                    println!("Errore generazione JWT: {}", e);
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({"error": "Errore generazione token"})),
                    );
                }
            };

            let response = serde_json::json!({
                "user_id": user.id,
                "token": token,
                "message": format!("Benvenuto in Ruggine, {}!", user.username)
            });
            
            (StatusCode::CREATED, Json(response))  // 201 Created
        }

        Err(e) => { // errore DB
            println!("Errore creazione utente: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,  // 500 Internal Server Error
                Json(serde_json::json!({"error": "Errore registrazione utente"})),
            )
        }
    }
}


// POST /api/login - Login utente esistente
pub async fn login_user(
    Extension(state): Extension<SharedState>,
    Json(req): Json<LoginRequest>
) -> impl IntoResponse {

    let db = state.lock().await;  //accesso DB read-only
    
    // ricerca utente per username
    match db.get_user_by_username(&req.username) {

        Ok(Some(user)) => { // trovato
            println!("Login utente: {}", user.username);
            // verifica password
            match verify_password(&user.password_hash, &req.password) {
                Ok(true) => {},
                Ok(false) => {
                    return (
                        StatusCode::UNAUTHORIZED,
                        Json(serde_json::json!({"error": "Password non valida"})),
                    );
                }
                Err(e) => {
                    println!("Errore verifica password: {}", e);
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({"error": "Errore interno del server"})),
                    );
                }
            }

            let token = match generate_jwt(&user.id, &user.username, 24) {
                Ok(t) => t,
                Err(e) => {
                    println!("Errore generazione JWT: {}", e);
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({"error": "Errore generazione token"})),
                    );
                }
            };

            let response = serde_json::json!({
                "user_id": user.id,
                "token": token
            });
            
            (StatusCode::OK, Json(response))  // 200 OK
        }

        Ok(None) => { // non trovato
            (
                StatusCode::NOT_FOUND,  // 404 Not Found
                Json(serde_json::json!({"error": "Utente non trovato"})),
            )
        }

        Err(e) => { // errore DB
            println!("Errore database durante login: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,  // 500 Internal Server Error
                Json(serde_json::json!({"error": "Errore interno del server"})),
            )
        }
    }
}


// ----- HANDLERS GRUPPI ------

// struct per query parameter nelle richieste GET
#[derive(Deserialize)]
pub struct ListGroupsQuery {
    token: String,  // token di autenticazione nell'URL
}

// GET /api/groups?token=xxx - Lista gruppi dell'utente
pub async fn list_groups(
    Extension(state): Extension<SharedState>,
    Query(query): Query<ListGroupsQuery>
) -> impl IntoResponse {

    let db = state.lock().await;  //accesso DB read-only
    
    // AUTENTICAZIONE VIA TOKEN
    // Verifica JWT e carica utente
    let claims = match verify_jwt(&query.token) {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": format!("Token non valido: {}", e)})),
            );
        }
    };
    let user = match db.get_user_by_id(&claims.sub) {
        Ok(Some(u)) => u,
        _ => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Utente non trovato"})),
            );
        }
    };
    
    // trova gruppi dell'utente
    match db.get_user_groups(&user.id) {

        Ok(groups) => { // trovati
            println!("Lista gruppi per {}: {} gruppi", user.username, groups.len());

            let groups_json: Value = serde_json::to_value(groups).unwrap_or_default();
            (StatusCode::OK, Json(groups_json))
        }

        Err(e) => { // errore DB
            println!("Errore recupero gruppi: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore recupero gruppi"})),
            )
        }
    }
}


// POST /api/groups - Crea nuovo gruppo
pub async fn create_group(
    Extension(state): Extension<SharedState>,
    Json(req): Json<CreateGroupRequest>
) -> impl IntoResponse {

    let mut db = state.lock().await;
    
    // come sopra
    let claims = match verify_jwt(&req.user_token) {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": format!("Token non valido: {}", e)})),
            );
        }
    };
    let user = match db.get_user_by_id(&claims.sub) {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Token non valido"})),
            );
        }
        Err(e) => {
            println!("Errore verifica token: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore interno del server"})),
            );
        }
    };
    
    // VALIDAZIONE -> nome gruppo non vuoto || non troppo lungo
    let group_name = req.name.trim();
    if group_name.is_empty() || group_name.len() > 100 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Nome gruppo non valido"})),
        );
    }
    

    // crea nuovo gruppo con ID auto-generato
    let group = Group::new(group_name.to_string(), user.id.clone());
    
    match db.create_group(&group) {

        Ok(_) => { // successo
            println!("Nuovo gruppo creato: '{}' da {}", group.name, user.username);
            
            let response = serde_json::json!({
                "group_id": group.id,
                "name": group.name
            });
            
            (StatusCode::CREATED, Json(response))
        }

        Err(e) => { // errore DB
            println!("Errore creazione gruppo: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore creazione gruppo"})),
            )
        }
    }
}


// ----- HANDLER INVITI ------

// POST /api/groups/{group_id}/invite - Invita utente a gruppo
pub async fn invite_to_group(
    Extension(state): Extension<SharedState>,
    Path(group_id): Path<String>,              // ID gruppo dall'URL
    Json(req): Json<InviteRequest>            // Body: invited_username + inviter_token
) -> impl IntoResponse {

    let mut db = state.lock().await;  // accesso DB in write (bisogna creare invito)
    
    // auth COME SOPRA
    let claims = match verify_jwt(&req.inviter_token) {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": format!("Token non valido: {}", e)})),
            );
        }
    };
    let inviter = match db.get_user_by_id(&claims.sub) {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Token non valido"})),
            );
        }
        Err(e) => {
            println!("Errore verifica token inviter: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore interno del server"})),
            );
        }
    };
    
    // cerca utente da invitare
    let invited_user = match db.get_user_by_username(&req.invited_username) {
        Ok(Some(user)) => user, // trovato

        Ok(None) => { // non trovato
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({"error": "Utente da invitare non trovato"})),
            );
        }

        Err(e) => { // errore DB
            println!("Errore ricerca utente da invitare: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore interno del server"})),
            );
        }
    };
    
    
    // Controlla se l'utente è già membro del gruppo
    match db.is_user_member(&group_id, &invited_user.id) {
        Ok(true) => { // utente già membro
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": format!("{} è già membro di questo gruppo", invited_user.username)
                })),
            );
        }
        Ok(false) => { // utente non è membro, procedi con l'invito
            // crea nuovo invito con ID auto-generato
            let invitation = Invitation::new(group_id, invited_user.id, inviter.id.clone());
    
            match db.create_invitation(&invitation) {
                
                Ok(_) => { // successo
                    println!(
                        "Invito creato: {} invita {} al gruppo",
                        inviter.username, invited_user.username
                    );
                    
                    let response = serde_json::json!({
                        "invitation_id": invitation.id,
                        "status": "Invito inviato"
                    });
                    
                    (StatusCode::CREATED, Json(response))
                }

                Err(e) => { // errore DB
                    println!("Errore creazione invito: {}", e);
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({"error": "Errore invio invito"})),
                    )
                }
            }
        }
        Err(e) => { // errore controllo membership
            println!("Errore controllo membership: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore verifica membership"})),
            )
        }
    }
}


// POST /api/groups/{group_id}/join - Accetta invito e unisciti al gruppo
pub async fn join_group(
    Extension(state): Extension<SharedState>,
    Path(group_id): Path<String>, // come sopra
    Json(req): Json<JoinGroupRequest>,         // Body: invitation_id + user_token
) -> impl IntoResponse {

    let mut db = state.lock().await;  // come sopra (write)
    
    // auth COME SOPRA
    let claims = match verify_jwt(&req.user_token) {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": format!("Token non valido: {}", e)})),
            );
        }
    };
    let user = match db.get_user_by_id(&claims.sub) {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Token non valido"})),
            );
        }
        Err(e) => {
            println!("Errore verifica token: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore interno del server"})),
            );
        }
    };
    
    // controlla che invito esista
    let invitation = match db.get_invitation(&req.invitation_id) {

        Ok(Some(inv)) => inv, // trovato

        Ok(None) => { // non trovato
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({"error": "Invito non trovato"})),
            );
        }

        Err(e) => { // errore DB
            println!("Errore verifica invito: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore interno del server"})),
            );
        }
    };
    
    // CHECK -> verifico che invito sia per questo utente/gruppo
    if invitation.invited_user_id != user.id || invitation.group_id != group_id {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({"error": "Invito non valido per questo utente/gruppo"})),
        );
    }
    
    // accetta invito + aggiungi utente al gruppo (sotto)
    match db.accept_invitation(&invitation.id) {

        Ok(_) => {} // successo

        Err(e) => { // errore
            println!("Errore accettazione invito: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore accettazione invito"})),
            );
        }
    }
    
    match db.add_user_to_group(&group_id, &user.id) {

        Ok(_) => { // successo
            println!("{} si è unito al gruppo {}", user.username, group_id);
            (
                StatusCode::OK,
                Json(serde_json::json!({"status": "Sei entrato nel gruppo!"})),
            )
        }

        Err(e) => { // errore  DB
            println!("Errore aggiunta utente al gruppo: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore ingresso nel gruppo"})),
            )
        }
    }
}


// ---- HANDLER MESSAGGI ---

#[derive(Deserialize)]
pub struct GetMessagesQuery {
    token: String,        // token autenticazione
    limit: Option<i64>,   // n° max di messaggi da recuperare
}

// GET /api/groups/{group_id}/messages?token=xxx&limit=50 - Carica messaggi gruppo
pub async fn get_messages(
    Extension(state): Extension<SharedState>,
    Path(group_id): Path<String>,              // ID gruppo dall'URL
    Query(query): Query<GetMessagesQuery>

) -> impl IntoResponse {

    let db = state.lock().await;  // accesso read-only
    
    // auth come sopra
    let claims = match verify_jwt(&query.token) {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": format!("Token non valido: {}", e)})),
            );
        }
    };
    let _user = match db.get_user_by_id(&claims.sub) {

        Ok(Some(_user)) => _user,  // token valido, accesso consentito

        Ok(None) => { // token non valido
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Token non valido"})),
            );
        }

        Err(e) => { // errore
            println!("Errore verifica token: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore interno del server"})),
            );
        }
    };
    
    // PAGINAZIONE: Limite numero messaggi (default 50, max 100)
    let limit = query.limit.unwrap_or(50).min(100);
    
    // recupera gli ultimi N messaggi del gruppo dal DB
    match db.get_group_messages(&group_id, limit) {

        Ok(messages) => { // successo
            println!("💬 Recuperati {} messaggi per gruppo {}", messages.len(), group_id);
            (StatusCode::OK, Json(serde_json::Value::Array(messages)))
        }

        Err(e) => { // errore
            println!("Errore recupero messaggi: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Errore recupero messaggi"})),
            )
        }
    }
}
