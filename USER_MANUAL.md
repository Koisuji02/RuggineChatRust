# Ruggine (G47) — Manuale Utente
Questo manuale guida l’utente nell’uso dell’app Ruggine: come avviarla, autenticarsi, creare e gestire gruppi, invitare persone e chattare in tempo reale.

---

## 1. Cos’è Ruggine
Ruggine è un’app di chat con gruppi privati, inviti e cronologia messaggi. È composta da un server (backend) e da un’app web (frontend) che gira nel browser.

---

## 2. Requisiti
- Windows, Linux o macOS
- Server: Rust toolchain installata (solo se vuoi avviare il server in locale)
- Client: Node.js 18+ (solo se vuoi avviare l’interfaccia web in locale)
- Browser moderno (Chrome, Edge, Firefox, Safari)

(Se usi una versione già deployata, sono sufficienti il browser e l’URL fornito) -> sarà quello in produzione

---

## 3. Avvio dell’app in locale (sviluppo e beta testers, non utenti base)

Avvio Server (porta 3001 REST, 3002 WebSocket):

```powershell
cd server
cargo run
```

Avvio Client (porta 5173):

```powershell
cd client
npm install
npm run dev
```

Accesso via browser:

- Apri: http://localhost:5173

---

## 4. Primo accesso: registrazione e login

- Registrazione:
  - Clicca “Register”
  - Inserisci un username e una password
  - Conferma: riceverai un token (gestito automaticamente dal client); visivamente potrai accedere all'interfaccia della chat
- Login:
  - Inserisci username e password
  - Accedi: vedrai i tuoi gruppi (se presenti)

Note:
- Le credenziali sono verificate lato server; la password è protetta (hashed).
- In caso di errori, verifica che il server sia in esecuzione.

---

## 5. Interfaccia: aree principali

- Header: stato connessione (Online/Offline), pulsante Logout, Notifiche (se presenti)
- Sidebar (sinistra): elenco gruppi, pulsante “Crea gruppo”
- Area messaggi (centro): cronologia e nuovi messaggi
- Input messaggio (in basso): scrivi e invia

---

## 6. Gruppi

- Creare un gruppo:
  - Clic su “Crea gruppo”
  - Inserisci un nome descrittivo
  - Conferma: il gruppo apparirà nella sidebar
- Selezionare un gruppo:
  - Clic sul nome del gruppo nella sidebar
  - La chat centralizzata mostrerà cronologia e nuovi messaggi

---

## 7. Inviti

- Invitare un utente:
  - Apri il gruppo
  - Clic “Invita utente”
  - Inserisci l’username della persona
  - Conferma: l’invito viene registrato
- Visualizzare inviti pendenti:
  - Apri l'area Notifiche ("campanella")
- Accettare o rifiutare un invito:
  - Se ricevi un invito, puoi accettarlo
  - Se accetti, entri nel gruppo e lo vedrai in sidebar

Note:
- Non puoi invitare qualcuno già membro del gruppo.
- Gli inviti sono legati all’username; verifica di scrivere correttamente.

---

## 8. Chat in tempo reale

- Inviare un messaggio:
  - Seleziona un gruppo
  - Scrivi nel campo in basso
  - Premi Invio o clicca invio
- Vedere nuovi messaggi:
  - Appaiono in tempo reale nella lista
- Cronologia:
  - All’apertura del gruppo, l’app carica gli ultimi messaggi

---

## 9. Notifiche e riconnessione

- La connessione WebSocket mantiene l’app aggiornata in tempo reale.
- In caso di disconnessione temporanea (rete, sospensione PC), l’app tenta di riconnettersi.
- Se un evento viene perso (es. invito mentre eri disconnesso), l’app può recuperare gli inviti pendenti all’accesso.

---

## 10. Logout e gestione sessione

- Clicca “Logout” per uscire
- La sessione (token) è rimossa dal browser e dovrai effettuare un nuovo login

---

## 11. Risoluzione problemi (FAQ)

- Non riesco ad accedere:
  - Controlla che il server sia avviato
  - Verifica username e password
- Non vedo nuovi messaggi:
  - Controlla lo stato connessione (Online). Se Offline, aspetta la riconnessione o ricarica
  - Verifica di aver selezionato il gruppo corretto
- Non riesco a invitare un utente:
  - Verifica l’username
  - Controlla che non sia già membro
