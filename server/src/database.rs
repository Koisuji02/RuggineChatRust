// ======================
// database.rs
// =====================

// Intro: file per la gestione del database SQLite

use rusqlite::{params, Connection, Result};  // SQLite Rust
use crate::models::*;  // i nostri models
use chrono::{DateTime, Utc};   // date
use std::time::{SystemTime, UNIX_EPOCH};    // ID timestamp
use serde_json;  // per JSON objects

// solito generatore di ID basato su timestamp
fn generate_simple_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    
    let random_suffix = (timestamp % 1000) as u32;
    format!("{}{:03}", timestamp, random_suffix)
}

// Database = struct wrapper per SQLite
pub struct Database {
    conn: Connection  // Connessione SQLite
}

impl Database {
    // costruttore semplice (apre o crea il DB)
    pub async fn new(db_path: &str) -> Result<Self, String> {
        // apre file SQLite (lo crea se non esiste)
        let conn = Connection::open(db_path).map_err(|e| format!("Errore apertura database: {}", e))?;
        let db = Self { conn };
        
        // crea tutte le tabelle se non esistono già
        db.init_tables().map_err(|e| format!("Errore creazione tabelle: {}", e))?;
        
        Ok(db)
    }
    
    // crea tabelle se non esistono già
    fn init_tables(&self) -> Result<()> {

        // TABELLA USERS
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY,
                username TEXT UNIQUE NOT NULL,
                password_hash TEXT NOT NULL,
                created_at TEXT NOT NULL
            )",
            [],
        )?;

        // MIGRAZIONE: aggiungi colonna password_hash se manca (DB esistente)
        self.conn.execute(
            "ALTER TABLE users ADD COLUMN password_hash TEXT",
            [],
        ).ok();
        
        // TABELLA GROUPS
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS groups (
                id TEXT PRIMARY KEY,                        -- ID univoco gruppo
                name TEXT NOT NULL,                         -- Nome del gruppo
                creator_id TEXT NOT NULL,                   -- Chi ha creato il gruppo
                created_at TEXT NOT NULL,                   -- Quando è stato creato
                FOREIGN KEY(creator_id) REFERENCES users(id) -- Collegamento alla tabella users
            )",
            [],
        )?;
        
        // TABELLA MESSAGES
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS messages (
                id TEXT PRIMARY KEY,                       -- ID univoco messaggio
                group_id TEXT NOT NULL,                    -- A quale gruppo appartiene
                user_id TEXT NOT NULL,                    -- Chi ha scritto il messaggio
                content TEXT NOT NULL,                     -- Testo del messaggio
                timestamp TEXT NOT NULL,                   -- Quando è stato scritto
                FOREIGN KEY(group_id) REFERENCES groups(id), -- Collegamento al gruppo
                FOREIGN KEY(user_id) REFERENCES users(id)    -- Collegamento all'utente
            )",
            [],
        )?;
        
        // TABELLA MEMBERSHIPS
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS memberships (
                group_id TEXT NOT NULL,                       -- ID del gruppo
                user_id TEXT NOT NULL,                        -- ID dell'utente
                joined_at TEXT NOT NULL,                      -- Quando si è unito
                PRIMARY KEY(group_id, user_id),               -- Chiave primaria combinata
                FOREIGN KEY(group_id) REFERENCES groups(id),
                FOREIGN KEY(user_id) REFERENCES users(id)
            )",
            [],
        )?;
        
        // TABELLA INVITATIONS
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS invitations (
                id TEXT PRIMARY KEY,                          -- ID univoco invito
                group_id TEXT NOT NULL,                       -- A quale gruppo
                invited_user_id TEXT NOT NULL,                -- Chi è stato invitato
                inviter_id TEXT NOT NULL,                     -- Chi ha mandato l'invito
                created_at TEXT NOT NULL,                     -- Quando è stato creato
                status TEXT NOT NULL,                         -- pending/accepted/declined
                FOREIGN KEY(group_id) REFERENCES groups(id),
                FOREIGN KEY(invited_user_id) REFERENCES users(id),
                FOREIGN KEY(inviter_id) REFERENCES users(id)
            )",
            [],
        )?;
        
        Ok(())
    }
    

    // ----- OPERAZIONI UTENTI (CRUD) -----
    
    // INSERT
    pub fn create_user(&mut self, user: &User) -> Result<()> {
        self.conn.execute(
            "INSERT INTO users (id, username, password_hash, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                user.id,
                user.username,
                user.password_hash,
                user.created_at.to_rfc3339()
            ],
        )?;
        Ok(())
    }
    
    // SELECT (by username)
    pub fn get_user_by_username(&self, username: &str) -> Result<Option<User>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, username, password_hash, created_at FROM users WHERE username = ?1"
        )?;
        
        // mapping row -> User
        let user_iter = stmt.query_map([username], |row| {
            Ok(User {
                id: row.get(0)?,
                username: row.get(1)?,
                password_hash: row.get(2)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(3)?)
                    .unwrap()
                    .with_timezone(&Utc),
            })
        })?;
        
        for user in user_iter {
            return Ok(Some(user?));
        }

        Ok(None)
    }
    
    // SELECT (by token)
    // get_user_by_token rimosso: si usa JWT lato server
    
    // SELECT (by id)
    pub fn get_user_by_id(&self, user_id: &str) -> Result<Option<User>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, username, password_hash, created_at FROM users WHERE id = ?1"
        )?;
        
        let user_iter = stmt.query_map([user_id], |row| {
            Ok(User {
                id: row.get(0)?,
                username: row.get(1)?,
                password_hash: row.get(2)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(3)?)
                    .unwrap()
                    .with_timezone(&Utc),
            })
        })?;
        
        for user in user_iter {
            return Ok(Some(user?));
        }

        Ok(None)
    }
    


    // ----- OPERAZIONI GRUPPI (CRUD) -----
    
    // INSERT
    pub fn create_group(&mut self, group: &Group) -> Result<()> {
        self.conn.execute(
            "INSERT INTO groups (id, name, creator_id, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                group.id,
                group.name,
                group.creator_id,
                group.created_at.to_rfc3339()
            ],
        )?;
        
        // Aggiungi creatore come membro
        self.add_user_to_group(&group.id, &group.creator_id)?;
        Ok(())
    }
    
    // SELECT (by user_id)
    pub fn get_user_groups(&self, user_id: &str) -> Result<Vec<Group>> {
        let mut stmt = self.conn.prepare(
            "SELECT g.id, g.name, g.creator_id, g.created_at 
             FROM groups g 
             JOIN memberships m ON g.id = m.group_id 
             WHERE m.user_id = ?1"
        )?;
        
        let group_iter = stmt.query_map([user_id], |row| {
            Ok(Group {
                id: row.get(0)?,
                name: row.get(1)?,
                creator_id: row.get(2)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(3)?)
                    .unwrap()
                    .with_timezone(&Utc),
            })
        })?;
        
        let mut groups = Vec::new();
        for group in group_iter {
            groups.push(group?);
        }
        Ok(groups)
    }
    
    // INSERT (user in group)
    pub fn add_user_to_group(&mut self, group_id: &str, user_id: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO memberships (group_id, user_id, joined_at) VALUES (?1, ?2, ?3)",
            params![group_id, user_id, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }
    

    // ----- OPERAZIONI MESSAGGI (CRUD) -----
    
    // INSERT
    pub fn create_message(&self, group_id: &str, user_id: &str, content: &str) -> Result<(Message, String)> {
        let message_id = generate_simple_id();
        let timestamp = chrono::Utc::now();
        
        // get username dell'utente
        let username = match self.get_user_by_id(user_id)? {
            Some(user) => user.username,
            None => return Err(rusqlite::Error::QueryReturnedNoRows),
        };
        
        self.conn.execute(
            "INSERT INTO messages (id, group_id, user_id, content, timestamp) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                message_id,
                group_id,
                user_id,
                content,
                timestamp.to_rfc3339()
            ],
        )?;
        
        // response con il messaggio creato e username (separati)
        let message = Message {
            id: message_id,
            group_id: group_id.to_string(),
            user_id: user_id.to_string(),
            content: content.to_string(),
            timestamp,
        };
        
        Ok((message, username))

    }
    
    /*pub fn save_message(&mut self, message: &Message) -> Result<()> {
        self.conn.execute(
            "INSERT INTO messages (id, group_id, user_id, content, timestamp) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                message.id,
                message.group_id,
                message.user_id,
                message.content,
                message.timestamp.to_rfc3339()
            ],
        )?;
        Ok(())
    }*/
    
    // SELECT (by group_id) - with username JOIN
    pub fn get_group_messages(&self, group_id: &str, limit: i64) -> Result<Vec<serde_json::Value>> {
        let mut stmt = self.conn.prepare(
            "SELECT m.id, m.group_id, m.user_id, m.content, m.timestamp, u.username 
             FROM messages m
             JOIN users u ON m.user_id = u.id 
             WHERE m.group_id = ?1 
             ORDER BY m.timestamp DESC 
             LIMIT ?2"
        )?;
        
        let message_iter = stmt.query_map(params![group_id, limit], |row| {
            let message_json = serde_json::json!({
                "id": row.get::<_, String>(0)?,
                "group_id": row.get::<_, String>(1)?,
                "user_id": row.get::<_, String>(2)?,
                "content": row.get::<_, String>(3)?,
                "timestamp": DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                    .unwrap()
                    .with_timezone(&Utc),
                "username": row.get::<_, String>(5)?
            });
            Ok(message_json)
        })?;
        
        let mut messages = Vec::new();
        for message in message_iter {
            messages.push(message?);
        }
        
        // Inverti ordine per cronologico
        messages.reverse();
        Ok(messages)
    }
    


    // ----- OPERAZIONI INVITATIONS (CRUD) -----
    
    // INSERT
    pub fn create_invitation(&mut self, invitation: &Invitation) -> Result<()> {
        self.conn.execute(
            "INSERT INTO invitations (id, group_id, invited_user_id, inviter_id, created_at, status) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                invitation.id,
                invitation.group_id,
                invitation.invited_user_id,
                invitation.inviter_id,
                invitation.created_at.to_rfc3339(),
                "Pending"
            ],
        )?;
        Ok(())
    }
    
    // SELECT (by id)
    pub fn get_invitation(&self, invitation_id: &str) -> Result<Option<Invitation>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, group_id, invited_user_id, inviter_id, created_at, status 
             FROM invitations WHERE id = ?1"
        )?;
        
        let invitation_iter = stmt.query_map([invitation_id], |row| {
            let status = match row.get::<_, String>(5)?.as_str() {
                "Accepted" => InvitationStatus::Accepted,
                "Declined" => InvitationStatus::Declined,
                _ => InvitationStatus::Pending,
            };
            
            Ok(Invitation {
                id: row.get(0)?,
                group_id: row.get(1)?,
                invited_user_id: row.get(2)?,
                inviter_id: row.get(3)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                    .unwrap()
                    .with_timezone(&Utc),
                status,
            })
        })?;
        
        for invitation in invitation_iter {
            return Ok(Some(invitation?));
        }

        Ok(None)
    }
    
    // UPDATE (accepted)
    pub fn accept_invitation(&mut self, invitation_id: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE invitations SET status = 'Accepted' WHERE id = ?1",
            [invitation_id],
        )?;
        Ok(())
    }

    // UPDATE (declined)
    pub fn decline_invitation(&mut self, invitation_id: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE invitations SET status = 'Declined' WHERE id = ?1",
            [invitation_id],
        )?;
        Ok(())
    }

    /*/// Ottiene tutti gli inviti pendenti per un utente
    pub fn get_pending_invitations(&self, user_id: &str) -> Result<Vec<Invitation>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, group_id, invited_user_id, inviter_id, created_at, status 
             FROM invitations 
             WHERE invited_user_id = ?1 AND status = 'Pending'
             ORDER BY created_at DESC"
        )?;

        let invitation_iter = stmt.query_map([user_id], |row| {
            let status = match row.get::<_, String>(5)?.as_str() {
                "Accepted" => InvitationStatus::Accepted,
                "Declined" => InvitationStatus::Declined,
                _ => InvitationStatus::Pending,
            };

            Ok(Invitation {
                id: row.get(0)?,
                group_id: row.get(1)?,
                invited_user_id: row.get(2)?,
                inviter_id: row.get(3)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                    .unwrap()
                    .with_timezone(&Utc),
                status,
            })
        })?;

        let mut invitations = Vec::new();
        for invitation in invitation_iter {
            invitations.push(invitation?);
        }

        Ok(invitations)
    }*/

    // SELECT informazioni su invitations per un utente
    pub fn get_pending_invitations_with_details(&self, user_id: &str) -> Result<Vec<crate::models::InvitationInfo>> {
        let mut stmt = self.conn.prepare(
            "SELECT i.id, i.group_id, g.name as group_name, u.username as inviter_username, i.created_at
             FROM invitations i
             INNER JOIN groups g ON i.group_id = g.id  
             INNER JOIN users u ON i.inviter_id = u.id
             WHERE i.invited_user_id = ?1 AND i.status = 'Pending'
             ORDER BY i.created_at DESC"
        )?;

        let invitation_iter = stmt.query_map([user_id], |row| {
            Ok(crate::models::InvitationInfo {
                id: row.get(0)?,
                group_id: row.get(1)?,
                group_name: row.get(2)?,
                inviter_username: row.get(3)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                    .unwrap()
                    .with_timezone(&Utc),
            })
        })?;

        let mut invitations = Vec::new();
        for invitation in invitation_iter {
            invitations.push(invitation?);
        }

        Ok(invitations)
    }
    
    // SELECT (membri di un gruppo, by group_id)
    pub fn get_group_members(&self, group_id: &str) -> Result<Vec<User>> {
        let mut stmt = self.conn.prepare(
            "SELECT u.id, u.username, u.password_hash, u.created_at 
             FROM users u 
             INNER JOIN memberships m ON u.id = m.user_id 
             WHERE m.group_id = ?1"
        )?;
        
        let user_iter = stmt.query_map([group_id], |row| {
            Ok(User {
                id: row.get(0)?,
                username: row.get(1)?,
                password_hash: row.get(2)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(3)?)
                    .unwrap()
                    .with_timezone(&Utc),
            })
        })?;
        
        let mut users = Vec::new();
        for user in user_iter {
            users.push(user?);
        }
        
        Ok(users)
    }

    // SELECT group (by id)
    pub fn get_group_by_id(&self, group_id: &str) -> Result<Option<Group>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, creator_id, created_at FROM groups WHERE id = ?1"
        )?;
        
        let group_iter = stmt.query_map([group_id], |row| {
            Ok(Group {
                id: row.get(0)?,
                name: row.get(1)?,
                creator_id: row.get(2)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(3)?)
                    .unwrap()
                    .with_timezone(&Utc),
            })
        })?;
        
        for group in group_iter {
            return Ok(Some(group?));
        }
        Ok(None)
    }

    // CHECK se un utente è già membro di un gruppo
    pub fn is_user_member(&self, group_id: &str, user_id: &str) -> Result<bool> {
        let mut stmt = self.conn.prepare(
            "SELECT COUNT(*) FROM memberships WHERE group_id = ?1 AND user_id = ?2"
        )?;
        
        let count: i64 = stmt.query_row([group_id, user_id], |row| row.get(0))?;
        Ok(count > 0)
    }
}