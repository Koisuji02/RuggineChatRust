# Ruggine (G47) — Dev Manual (Manuale per sviluppatore/progettista)
Questo documento illustra l'intera architettura del progetto Ruggine: moduli backend (Rust), componenti frontend (React/Vite), database, flussi funzionali e tutte le librerie/crate utilizzate. L'obiettivo è spiegare come funziona il sistema nel suo insieme, in modo preciso e comprensibile.

---

## 1. Informazioni generali

Ruggine è una chat con gruppi privati, inviti e cronologia, composta da:
- backend in Rust che espone API REST e un server WebSocket per eventi in tempo reale
- frontend React (bundling con Vite) che gestisce authN, gruppi, chat e inviti
- database SQLite che persiste utenti, gruppi, membership, inviti e messaggi
- logger CPU periodico (per monitoring)

Obiettivi principali:
- Autenticazione sicura con password hashed (Argon2) e token JWT
- Messaggistica in tempo reale con WebSocket e cronologia (persistente con DB)
- Gestione gruppi, inviti e membership
- UI moderna e responsive
- Portabilità e interoperabilità (tutte le piattaforme su cui Rust è supportato, quindi Windows, Linux, MacOS in modo nativo + browser; Android, IOS, ChromeOS via browser)

---

## 2. Architettura generale

- "Doppio server":
  - HTTP (porta 3001) -> API REST (login/register, gruppi, messaggi storici, inviti)
  - WebSocket (porta 3002) -> autenticazione via JWT, join gruppi, invio e ricezione messaggi, gestione inviti in tempo reale
- Database SQLite accessibile tramite istanza condivisa (`Arc<Mutex<Database>>`)
- Routing eventi WebSocket e broadcast basati sulle membership nel DB e su una mappa di connessioni attive
- Frontend single-page app che comunica sia via HTTP (fetch) che via WebSocket

---

## 3. Backend (Rust)

### 3.1 Moduli principali

- `server/src/main.rs`
  - Avvia il server HTTP Axum su 3001 (router e CORS) e il server WebSocket (WS) su 3002 (listener TCP + handshake)
  - Inizializza il database SQLite e lo condivide come stato globale (`SharedState = Arc<Mutex<Database>>`)
  - Avvia il logger CPU periodico (`cpu_logger::start_logging`)

- `server/src/models.rs`
  - Definizione dei modelli (DAO + DTO) e dei messaggi WS:
    - User: `id`, `username`, `password_hash`, `created_at`
    - Group: `id`, `name`, `creator_id`, `created_at`
    - Message: `id`, `group_id`, `user_id`, `content`, `timestamp`
    - Membership: `group_id`, `user_id`, `joined_at`
    - Invitation: `id`, `group_id`, `invited_user_id`, `inviter_id`, `created_at`, `status`
    - Enum `InvitationStatus`: Pending, Accepted, Declined
    - DTO HTTP per register/login, create group, invite, join, fetch messages
    - Enum `WsMessage` per i tipi di messaggi WS (auth, gruppi, inviti, chat, ping/pong, error)

- `server/src/auth.rs`
  - Fa password hashing, usando Argon2 con salt generato (sicuro) (funzioni `hash_password` e `verify_password`)
  - JWT: struct `Claims` (user_id, username, exp), `generate_jwt` e `verify_jwt` con secret da env (`RUGGINE_JWT_SECRET`)
  - Fa quindi autenticazione stateless tra HTTP e WS

- `server/src/database.rs`
  - Fa il setup delle tabelle e CRUD con `rusqlite` (libreria sqlite in rust):
    - Users (con `password_hash`)
    - Groups
    - Messages (cronologia con JOIN per ottenere gli username mittenti)
    - Memberships (appartenenza utente->gruppo; base per autorizzazioni e broadcast)
    - Invitations (stato e dettagli, con query per pendenti)
  - Metodi chiave:
    - `create_user`, `get_user_by_username`, `get_user_by_id`
    - `create_group`, `get_user_groups`, `add_user_to_group`, `is_user_member`, `get_group_members`, `get_group_by_id`
    - `create_message` (persiste e restituisce anche l'username del mittente), `get_group_messages` (cronologia + join)
    - `create_invitation`, `get_invitation`, `accept_invitation`, `decline_invitation`, `get_pending_invitations_with_details`

- `server/src/handlers.rs`
  - Handler HTTP (Axum):
    - Registrazione: valida input, verifica unicità username, hash password, crea utente, emette JWT
    - Login: verifica password e genera JWT
    - Lista gruppi: valida JWT e restituisce i gruppi dell'utente
    - Crea gruppo: autentica, valida nome, crea record + membership del creatore
    - Invita utente: autentica l'inviter, risolve username invitato, crea invito (evita duplicati tramite membership/check)
    - Join su invito: valida invito, aggiorna stato, aggiunge membership
    - Messaggi storici: cronologia gruppo con username (join), limiti e autenticazione

- `server/src/websocket_new.rs`
  - Accetta connessioni WS, le autentica via JWT e gestisce il ciclo di vita
  - Mantiene `GLOBAL_CONNECTIONS` (mappa `user_id -> UserConnection`) dove `UserConnection` include un canale broadcast per inviare eventi
  - Flussi gestiti:
    - Auth: verify JWT, registra connessione, invia `auth_success`
    - Join gruppo: aggiorna gruppi attivi della connessione, feedback e broadcast `user_joined` agli altri
    - Chat: su `send_message` persiste messaggio e invia `new_message` ai membri del gruppo (eccetto il mittente, se richiesto, come in un vero broadcast)
    - Inviti: ciclo completo via WS (`invite_user`, `get_pending_invitations`, `accept_invitation`, `decline_invitation`)
    - Ping/Pong: keepalive e pulizia
  - Broadcast: legge membership dal DB e recapita a tutti gli utenti connessi del gruppo

- `server/src/cpu_logger.rs`
  - Task periodico (ogni 2 minuti) che scrive `server_cpu.log` con timestamp, uso CPU, memoria, numero processi; usato per monitoraggio e analisi prestazioni

### 3.2 Scelte tecniche e librerie (con motivazioni)

Backend (Rust):

- `axum`: scelto per la sua ergonomia e tipizzazione forte degli estrattori (Query/Path/Json/State). Ci offre routing semplice, risposte JSON e integrazione con tower. Lo usiamo per definire gli handler REST (registrazione/login, gruppi, cronologia messaggi), per condividere lo stato (`State`/`Extension`) e per applicare CORS

- `tokio`: runtime asincrono stabile e diffusissimo in Rust. Garantisce I/O non bloccante, task concorrenti e temporizzatori. Lo usiamo per: avvio server, gestione WebSocket, canale `broadcast` tra task, `time::interval` nel logger CPU e sincronizzazione (`tokio::sync::Mutex`)

- `tokio-tungstenite` + `tungstenite`: stack WebSocket maturo e integrato con Tokio. Fornisce `accept_async`, gestione frame (`Message::Text/Ping/Pong`) e stream split (sink/stream). Lo usiamo per autenticare la connessione, smistare i messaggi WS e mantenere il keepalive (ping/pong)

- `rusqlite`: driver leggero per SQLite, ideale per ambiente demo/accademico (zero-config, file unico). Lo usiamo con query parametrizzate e JOIN per: utenti, gruppi, membership, inviti e messaggi (incluso recupero username del mittente). La semplicità di `rusqlite` evita l’overhead di ORM più complessi

- `serde` + `serde_json`: standard Rust per serializzazione. Deriviamo `Serialize/Deserialize` per tutti i DTO/WebSocket message e usiamo un enum per `WsMessage`

- `jsonwebtoken`: libreria per JWT hash 256. La usiamo per firmare (encoding) e validare (decoding/validation) i token con `exp` e secret preso da env (`RUGGINE_JWT_SECRET`)

- `argon2` + `rand_core`: Argon2 è memory-hard (resistente a GPU/ASIC), best practice per password hashing. Usiamo `SaltString::generate(OsRng)` e `PasswordHasher/PasswordVerifier` per hash/verify in modo sicuro

- `chrono`: gestione delle date. Usiamo `Utc::now()` e formati RFC3339 per timestamp di messaggi e log

- `sysinfo`: metriche di sistema cross‑platform (senza dipendenze OS‑specifiche, quindi interoperabilità e portabilità). Usiamo snapshot periodici (CPU%, memoria, processi) per scrivere su `server_cpu.log`

- `tracing`: logging strutturato e filtrabile, utile per diagnosi. Usiamo `info!/warn!/error!` per le principali fasi (connessioni WS, eventi, errori DB)

- `tower_http::cors` (CORS): soluzione veloce per sbloccare lo sviluppo locale tra porte diverse. In produzione può essere ristretto a origini/headers/metodi specifici, ma serve per la comunicazione tra server/porte diverse

Frontend (React + Vite):

- React: component model dichiarativo e hooks (`useState`, `useEffect`, `useCallback`, `useRef`) per stato locale e side‑effect. Lo usiamo per comporre UI (Auth, Chat, modali, liste) e coordinare le chiamate REST/WebSocket

- Vite (+ plugin React): dev server rapidissimo. Riduce drasticamente il tempo di log in sviluppo

- WebSocket API (browser): canale full‑duplex a bassa latenza per eventi real‑time. Lo usiamo per autenticazione, join, messaggi chat, inviti e ping/pong (necessario in un app di chat real-time)

- Fetch API: HTTP semplice e standard per le operazioni CRUD

- Bootstrap / Bootstrap Icons / React‑Bootstrap: toolkit UI consistente, accessibile e veloce da stilare. Li usiamo per layout, componenti e icone, personalizzati con `index.css`

Motivazioni:
- Semplicità e chiarezza
- Sicurezza: Argon2 per password, JWT stateless per coerenza tra REST e WS
- Portabilità: Rust + React + SQLite e stack web standard rendono l’app eseguibile ovunque con effort minimo

---

## 4. Frontend (React + Vite)

### 4.1 Struttura e entrypoint

- `client/src/main.jsx`: bootstrap dell'app, mount su `#root`, import stili CSS
- `client/index.html`: base HTML semplice per single-page app (SPA)
- `client/vite.config.js`: configurazione Vite

### 4.2 App e stato

- `client/src/App.jsx`:
  - Gestione stato utente, gruppi attivi, caricamenti, errori
  - Carica i gruppi via API quando è presente un JWT (GET `/api/groups`)
  - Ridireziona tra autenticazione e chat

### 4.3 Componenti UI principali

- `client/src/components/Auth.jsx`:
  - Form login/registrazione con validazioni (username, password)
  - POST verso `/api/register` e `/api/login`; salva JWT e user info

- `client/src/components/Chat.jsx`:
  - Layout chat: sidebar gruppi, area messaggi, input invio
  - Integra hook WebSocket per autenticarsi e scambiare messaggi/eventi
  - Bottoni/Modali (sotto scritti più esplicitamente):
    - `CreateGroupModal.jsx`: crea gruppo via API
    - `InviteUserModal.jsx`: invia inviti via API
    - `MessageList.jsx`: visualizza cronologia e nuovi messaggi

- `client/src/components/GroupList.jsx`:
  - Lista dei gruppi dell'utente; selezione attiva

- `client/src/components/MessageList.jsx`:
  - Rendering messaggi con differenziazione mittente (“Tu” vs altri), formattazione timestamp + auto-scroll

- `client/src/components/CreateGroupModal.jsx` e `InviteUserModal.jsx`:
  - Raccolta input e chiamata alle API; feedback success/error

### 4.4 Hooks e util

- `client/src/hooks/useWebSocket.js`:
  - Gestisce la connessione WS (`ws://localhost:3002`), autenticazione (messaggio `auth` col JWT), ping periodico, e riconnessioni limitate
  - Fornisce `sendMessage`, `connect`, `disconnect`, `isConnected` e colleziona `messages` ricevuti
  - Riceve e aggiunge tutti i messaggi WS (eccetto ping/pong), che la UI filtra

- `client/src/hooks/useInvitePolling.js`:
  - invia periodicamente via WS `get_pending_invitations` ogni `intervalMs` (default 1 secondo) per evitare la perdita di notifiche in situazioni di race condition/riconnessone

- `client/src/utils/storage.js`:
  - Gestione storage locale per token e dati utente (salva, legge, elimina)

### 4.5 API Client

- `client/API/API.js`:
  - contiene le funzioni fetch verso il backend (base URL `http://localhost:3001/api`) [operazioni: login, invito, creazione gruppo, caricamento messaggi...]

### 4.6 Stili

- `client/src/index.css`:
  - Tema custom, override Bootstrap, design delle bolle chat, sidebar e modali
  - Transizioni/animazioni e attenzione alla leggibilità + responsive

---

## 5. Flussi funzionali (end-to-end)

### 5.1 Autenticazione
- Registrazione: client invia username+password -> server hash + save -> JWT -> client salva
- Login: client invia credenziali -> server verifica -> JWT -> client salva
- WS: alla connessione, il client invia `{"type":"auth","token":JWT}`; il server valida e risponde `auth_success`

### 5.2 Gruppi e membership
- Lista gruppi: GET `/api/groups?token=...` -> restituisce gruppi dell’utente (via membership)
- Creazione: POST `/api/create_group` -> crea gruppo e membership del creatore
- Join via invito: invito `Accepted` -> server aggiunge membership

### 5.3 Inviti
- Creazione invito: API server autentica l’inviter, risolve l’invited (username -> user_id), salva invito (+evita duplicati se già membro)
- Pendenti: recuperati via WS (`get_pending_invitations`) o endpoint REST; mostrati in UI
- Accetta/rifiuta: WS/REST -> server aggiorna stato; su `accept`, aggiunge membership

### 5.4 Chat
- Cronologia: REST `get_messages` (con join sugli username degli user)
- Messaggi live: WS `send_message` -> server persiste -> `new_message` broadcast ai membri
- Join gruppo: WS `join_group` -> feedback e broadcast `user_joined`

### 5.5 Osservabilità
- Logger CPU: task ogni 2 minuti -> `server_cpu.log`

---

## 6. Sicurezza

- Password: Argon2 (mem-hard) con salt casuale, no memorizzazione password in chiaro
- Token: JWT HS256 con scadenza (`exp`), verificato su ogni operazione protetta (HTTP e WS)
- Autorizzazione: membership nel DB come sorgente di verità per accesso ai gruppi e broadcast
- CORS: abilitato per sviluppo (in produzione come già detto, va ristretto)

---

## 7. Persistenza e concorrenza

- SQLite: semplice, portabile, sufficiente al caso d’uso (in produzione, si potrebbe anche passare a PostgreSQL, ma per ora va bene così)
- Accesso condiviso: `Arc<Mutex<Database>>` tutela le operazioni concorrenti
- Mappa connessioni WS: `GLOBAL_CONNECTIONS` gestisce routing evento -> utente
- Messaggi: salvati nel DB (persistenza) prima del broadcast per consistenza

---

## 8. Compilazione e avvio

Sviluppo:
```powershell
# Backend
cd server; (cargo build) ; cargo run

# Frontend
cd client; (npm install); npm run dev
```

## Dimensione eseguibile: 3493888 Byte

Per generare l'eseguibile del server abbiamo eseguito i comandi:

```powershell
cd server; cargo build --release
```

Percorso dell'eseguibile generato (Windows):

- `server\target\release\ruggine-server.exe`

Per verificare la dimensione del file eseguibile abbiamo eseguito i comandi:

```powershell
# formattato in Byte
Get-Item "server\target\release\ruggine-server.exe" | Select-Object Length, FullName -> risultato: 3493888

# formattato in MB
$fi = Get-Item "server\target\release\ruggine-server.exe"; [math]::Round($fi.Length/1MB,2) -> 3.33 MB
```

Attenzione!
- Il client React non produce un eseguibile: la build crea asset statici nella cartella `client\dist`. Quindi, se si chiede anche la dimensione del bundle web, va eseguito `npm run build` e verificati i file prodotti

---
