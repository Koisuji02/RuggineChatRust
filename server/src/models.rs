// ======================
// models.rs
// ======================

// Intro:
// File che definisce le strutture dati; contiene i "modelli" (types/structs) per rappresentare:
// 1. Utenti, Gruppi, Messaggi nel database
// 2. Richieste HTTP in arrivo dal client React
// 3. Messaggi WebSocket per chat real-time
// 4. Risposte JSON da inviare al frontend


// ======================
// Import delle librerie
// ======================
use serde::{Deserialize, Serialize};  // per convertire struct in JSON (e viceversa)
use chrono::{DateTime, Utc};          // per gestire date e orari
use std::time::{SystemTime, UNIX_EPOCH}; // per generare ID timestamp

// GENERATORE ID SEMPLIFICATO (timestamp + random)
fn generate_simple_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();

    // aggiungiamo un numero random per evitare collisioni nello stesso ms
    let random_suffix = (timestamp % 1000) as u32;
    format!("{}{:03}", timestamp, random_suffix)
}


// ========================
// STRUTTURE DATI del DB
// ========================

// TABELLA USERS
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,               // ID univoco dell'utente
    pub username: String,         // Nome utente scelto (deve essere unico)
    pub password_hash: String,    // Hash della password
    pub created_at: DateTime<Utc>, // Quando si è registrato
}

// TABELLA GROUPS
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Group {
    pub id: String,               // ID univoco del gruppo
    pub name: String,             // Nome del gruppo scelto dal creatore
    pub creator_id: String,       // ID dell'utente che ha creato il gruppo
    pub created_at: DateTime<Utc>, // Quando è stato creato il gruppo
}

// TABELLA MESSAGES
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,               // ID univoco del messaggio
    pub group_id: String,         // A quale gruppo appartiene il messaggio
    pub user_id: String,          // Chi ha scritto il messaggio
    pub content: String,          // Testo del messaggio
    pub timestamp: DateTime<Utc>, // Quando è stato scritto
}

// TABELLA MEMBERSHIPS (chi fa parte di quale gruppo)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Membership {
    pub group_id: String,         // ID del gruppo
    pub user_id: String,          // ID dell'utente membro
    pub joined_at: DateTime<Utc>, // Quando si è unito al gruppo
}

// TABELLA INVITATIONS
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invitation {
    pub id: String,               // ID univoco dell'invito
    pub group_id: String,         // A quale gruppo si riferisce l'invito
    pub invited_user_id: String,  // Chi è stato invitato
    pub inviter_id: String,       // Chi ha inviato l'invito
    pub created_at: DateTime<Utc>, // Quando è stato creato l'invito
    pub status: InvitationStatus,  // Stato dell'invito (pending/accepted/declined)
}

// ENUM PER LO STATO DEGLI INVITI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InvitationStatus {
    Pending,   // In attesa di risposta
    Accepted,  // Accettato (utente si unisce al gruppo)
    Declined,  // Rifiutato
}


// ==========================================
// DTO [DATA TRANSFER OBJECTS] (per comunicare con il frontend via HTTP)
// ==========================================

// --- REGISTRAZIONE UTENTE ---
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct RegisterResponse {
    pub user_id: String,   // backend risponde con ID, token e messaggio
    pub token: String,      // JWT
    pub message: String,
}

// --- LOGIN UTENTE ---
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub user_id: String,   // backend risponde con ID e token
    pub token: String,     // JWT
}

// --- CREAZIONE GRUPPO ---
#[derive(Debug, Deserialize)]
pub struct CreateGroupRequest {
    pub name: String,        // nome del nuovo gruppo
    pub user_token: String,  // Token per autenticazione
}

#[derive(Debug, Serialize)]
pub struct CreateGroupResponse {
    pub group_id: String,    // ID del gruppo creato
    pub name: String,        // nome confermato
}

// --- INVITO AL GRUPPO ---
#[derive(Debug, Deserialize)]
pub struct InviteRequest {
    pub invited_username: String,  // Username di chi invitare
    pub inviter_token: String,     // Token di chi sta invitando
}

#[derive(Debug, Serialize)]
pub struct InviteResponse {
    pub invitation_id: String,     // ID dell'invito creato
    pub status: String,            // Messaggio di conferma
}

// --- PARTECIPAZIONE AL GRUPPO ---
#[derive(Debug, Deserialize)]
pub struct JoinGroupRequest {
    pub invitation_id: String,    // ID dell'invito da accettare
    pub user_token: String,       // Token per autenticazione
}


// ==========================================
// MESSAGGI WEBSOCKET (per chat in tempo reale)
// ==========================================

// Enum che definisce tutti i tipi di messaggio WebSocket
// #[serde(tag = "type")] significa che il JSON avrà sempre un campo "type"
// Esempio: { "type": "auth", "token": "abc123" }
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WsMessage {
    // AUTENTICAZIONE
    #[serde(rename = "auth")]
    Auth { token: String },                    // Client -> Server: "voglio autenticarmi"
    
    #[serde(rename = "auth_success")]
    AuthSuccess { user_id: String, username: String }, // Server -> Client: "autenticazione ok"

    #[serde(rename = "auth_error")]
    AuthError { message: String },            // Server -> Client: "autenticazione fallita"

    // GESTIONE GRUPPI
    #[serde(rename = "join_group")]
    JoinGroup { group_id: String },           // Client -> Server: "entra nel gruppo X"

    #[serde(rename = "group_joined")]
    GroupJoined { group_id: String },         // Server -> Client: "sei entrato nel gruppo X"

    // MESSAGGI DI CHAT
    #[serde(rename = "send_message")]
    SendMessage { group_id: String, content: String }, // Client -> Server: "invia messaggio"

    #[serde(rename = "new_message")]
    NewMessage {                              // Server -> Client: "nuovo messaggio ricevuto"
        message_id: String,
        group_id: String,
        user_id: String,
        username: String, 
        content: String, 
        timestamp: DateTime<Utc> 
    },
    
    /*
    #[serde(rename = "message")]
    Message { 
        id: String,
        group_id: String, 
        username: String, 
        content: String, 
        timestamp: DateTime<Utc> 
    },*/

    // EVENTI GRUPPO
    #[serde(rename = "user_joined")]
    UserJoined { group_id: String, username: String }, // "Un utente si è unito"
    
    // INVITI
    #[serde(rename = "invite_user")]
    InviteUser { group_id: String, username: String }, // Client -> Server: "invita utente"
    
    #[serde(rename = "invite_sent")]
    InviteSent { message: String },           // Server -> Client: "invito inviato"

    // LISTA GRUPPI
    #[serde(rename = "get_groups")]
    GetGroups,                                // Client -> Server: "get i miei gruppi"

    #[serde(rename = "groups_list")]
    GroupsList { groups: Vec<Group> },        // Server -> Client: "tuoi gruppi"

    // INVITI PENDENTI
    #[serde(rename = "get_pending_invitations")]
    GetPendingInvitations,                    // Client -> Server: "dammi inviti pendenti"

    #[serde(rename = "pending_invitations")]
    PendingInvitations { invitations: Vec<InvitationInfo> }, // Server -> Client: "ecco inviti"

    // GESTIONE INVITI
    #[serde(rename = "accept_invitation")]
    AcceptInvitation { invitation_id: String }, // Client -> Server: "accetto invito"

    #[serde(rename = "invitation_accepted")]
    InvitationAccepted { group_id: String, group_name: String }, // Server -> Client: "invito accettato"

    #[serde(rename = "decline_invitation")]
    DeclineInvitation { invitation_id: String }, // Client -> Server: "rifiuto invito"

    #[serde(rename = "invitation_declined")]
    InvitationDeclined { invitation_id: String }, // Server -> Client: "invito rifiutato"

    // UTILITÀ
    #[serde(rename = "error")]
    Error { message: String },                // Server -> Client: "errore generico"

    #[serde(rename = "ping")]
    Ping,                                     // Client -> Server: "sei ancora vivo?"

    #[serde(rename = "pong")]
    Pong,                                     // Server -> Client: "sì, sono vivo"
}

// Struttura per informazioni dettagliate sugli inviti
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvitationInfo {
    pub id: String,                   // ID dell'invito
    pub group_id: String,             // ID del gruppo
    pub group_name: String,           // Nome del gruppo (per mostrare all'utente)
    pub inviter_username: String,     // Chi ha mandato l'invito
    pub created_at: DateTime<Utc>,    // Quando è stato creato
}


// ===========
// METODI
// ===========

impl User {
    // Crea un nuovo utente con ID e hash password già calcolato
    pub fn new_with_hash(username: String, password_hash: String) -> Self {
        let id = generate_simple_id();        // Genera ID timestamp semplice
        
        Self {
            id,
            username,
            password_hash,
            created_at: Utc::now(),  // Timestamp corrente
        }
    }
}


impl Group {
    // Crea un nuovo gruppo
    pub fn new(name: String, creator_id: String) -> Self {
        Self {
            id: generate_simple_id(),  // Genera ID timestamp semplice
            name,
            creator_id,
            created_at: Utc::now(),
        }
    }
}


impl Message {
    // Crea un nuovo messaggio
    pub fn new(group_id: String, user_id: String, content: String) -> Self {
        Self {
            id: generate_simple_id(),  // Genera ID timestamp semplice
            group_id,
            user_id,
            content,
            timestamp: Utc::now(),
        }
    }
}


impl Invitation {
    // Crea un nuovo invito (sempre con status "Pending")
    pub fn new(group_id: String, invited_user_id: String, inviter_id: String) -> Self {
        Self {
            id: generate_simple_id(),  // Genera ID timestamp semplice
            group_id,
            invited_user_id,
            inviter_id,
            created_at: Utc::now(),
            status: InvitationStatus::Pending,  // Sempre "in attesa" all'inizio
        }
    }
}

// (Token semplice rimosso in favore di JWT gestito in auth.rs)