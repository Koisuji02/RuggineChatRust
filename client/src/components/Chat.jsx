import { useState, useEffect, useRef } from 'react';
import { useWebSocket } from '../hooks/useWebSocket';
import useInvitePolling from '../hooks/useInvitePolling';
import GroupList from './GroupList';
import MessageList from './MessageList';
import CreateGroupModal from './CreateGroupModal';
import InviteUserModal from './InviteUserModal';
import { getGroupMessages, createGroup, inviteUser } from '../../API/API.js';

function Chat({ user, groups, activeGroup, onGroupSelect, isLoadingGroups, onRefresh, onLogout }) {
  const [messages, setMessages] = useState([]);
  const [newMessage, setNewMessage] = useState('');
  const [isLoadingMessages, setIsLoadingMessages] = useState(false);
  const [showCreateGroup, setShowCreateGroup] = useState(false);
  const [showInviteUser, setShowInviteUser] = useState(false);
  const [showPendingInvites, setShowPendingInvites] = useState(false);
  const [pendingInvites, setPendingInvites] = useState([]);
  const [error, setError] = useState('');
  
  const messageInputRef = useRef(null);
  const messagesContainerRef = useRef(null);
  
  const { 
    isConnected, 
    sendMessage: sendWebSocketMessage,
    messages: wsMessages 
  } = useWebSocket(user.token);

  // Polling degli inviti ogni secondo
  useInvitePolling(sendWebSocketMessage);

/*------------------------------------------------------------------------------*/

  // Carica i messaggi del gruppo attivo
  useEffect(() => {
    if (activeGroup) {
      loadGroupMessages(activeGroup.id);
    } else {
      setMessages([]);
    }
  }, [activeGroup]);


  // Gestisci arrivo messaggi e inviti via WebSocket
  useEffect(() => {
    if (wsMessages.length > 0) {
      const latestMessage = wsMessages[wsMessages.length - 1];
      
      // Se è arrivato un nuovo messaggio per il gruppo attivo
      if (latestMessage.type === 'new_message' && activeGroup?.id === latestMessage.group_id) {
        setMessages(prev => {
          // Ignora messaggi duplicati
          if (prev.some(msg => msg.message_id === latestMessage.message_id)) {
            return prev;
          }
          // Converti il formato del messaggio per il client
          const clientMessage = {
            id: latestMessage.message_id,
            group_id: latestMessage.group_id,
            username: latestMessage.username,
            content: latestMessage.content,
            timestamp: latestMessage.timestamp
          };
          return [...prev, clientMessage];
        });

      // Se è arrivato un invito a un gruppo
      } else if (latestMessage.type === 'pending_invitations') {
        setPendingInvites(latestMessage.invitations || []);

      // Se un invito è stato accettato
      } else if (latestMessage.type === 'invitation_accepted') {
        onRefresh?.();
        setPendingInvites(prev => prev.filter(invite => invite.group_id !== latestMessage.group_id));

      // Se un invito è stato rifiutato
      } else if (latestMessage.type === 'invitation_declined') {
        setPendingInvites(prev => prev.filter(invite => invite.id !== latestMessage.invitation_id));
      }
    }
  }, [wsMessages, activeGroup, onRefresh]);


  useEffect(() => {
    // se è connesso, unisciti al gruppo attivo e richiedi inviti pendenti
    if (isConnected) {
      if (activeGroup) {
        sendWebSocketMessage({
          type: 'join_group',
          group_id: activeGroup.id
        });
      }
    }
  }, [isConnected, activeGroup]);

/*------------------------------------------------------------------------------*/

  // caricamento messaggi di un gruppo usando API
  const loadGroupMessages = async (groupId) => {
    try {
      setIsLoadingMessages(true);
      const messagesData = await getGroupMessages(groupId, user.token, 50);
      setMessages(messagesData);
    } catch (err) {
      setError('Errore caricamento messaggi: ' + err.message);
    } finally {
      setIsLoadingMessages(false);
    }
  };


  // invio di un messaggio
  const handleSendMessage = (e) => {
    e.preventDefault();
    
    if (!newMessage.trim() || !activeGroup || !isConnected) {
      return;
    }

    sendWebSocketMessage({
      type: 'send_message',
      group_id: activeGroup.id,
      content: newMessage.trim()
    });

    setNewMessage('');
    
    // Focus sul messaggio inviato
    setTimeout(() => {
      messageInputRef.current?.focus();
    }, 100);
  };


  // creazione di un gruppo usando API
  const handleCreateGroup = async (groupName) => {
    try {
      await createGroup(groupName, user.token);
      // Ricarica gruppi tramite App.jsx
      onRefresh?.();
      setShowCreateGroup(false);
    } catch (err) {
      setError('Errore creazione gruppo: ' + err.message);
    }
  };


  // invito di un utente usando API
  const handleInviteUser = async (username) => {
    if (!activeGroup) return;

    try {
      await inviteUser(activeGroup.id, username, user.token);
      setShowInviteUser(false);
      setError('');
    } catch (err) {
      // Non impostare più l'errore nel toast di Chat.jsx
      // L'errore sarà gestito direttamente nel modal InviteUserModal
      throw err; // Rilancia l'errore per farlo gestire dal modal
    }
  };


  // gestione accettazione di un invito
  const handleAcceptInvite = (inviteId) => {
    sendWebSocketMessage({
      type: 'accept_invitation',
      invitation_id: inviteId
    });
  };


  // gestione rifiuto di un invito
  const handleDeclineInvite = (inviteId) => {
    sendWebSocketMessage({
      type: 'decline_invitation',
      invitation_id: inviteId
    });
  };

/*------------------------------------------------------------------------------*/
/*------------------------------------------------------------------------------*/

  return (
    <div className="d-flex flex-column h-100 bg-app">

      {/* Header */}
      <nav className="navbar navbar-dark shadow-sm d-flex align-items-center flex-shrink-0 bg-app navbar-custom">
        <div className="container-fluid px-4 h-100">
          <div className="d-flex align-items-center justify-content-between w-100 h-100">
            <div className="d-flex align-items-center">
              <div className="d-inline-flex align-items-center justify-content-center icon-circle rounded-circle shadow-sm me-3" style={{width: '48px', height: '48px'}}>
                <i className="bi bi-chat-dots-fill" style={{fontSize: '1.4rem'}} aria-hidden="true"></i>
              </div>
              <h1 className="navbar-brand mb-0 h3 fw-bold text-white">Ruggine</h1>
            </div>
            
            <div className="d-flex align-items-center">
              <div className={`px-3 py-2 rounded-pill me-3 d-inline-flex align-items-center text-white fw-medium ${isConnected ? 'bg-success' : 'bg-danger'} status-pill`} style={{fontSize: '0.8rem'}}>
                <i className={`bi ${isConnected ? 'bi-wifi' : 'bi-wifi-off'} me-2`} style={{fontSize: '0.9rem'}}></i>
                {isConnected ? 'Online' : 'Offline'}
              </div>
              <span className="text-white me-3 fw-semibold h6 mb-0">{user.username}</span>
              
              <button
                onClick={() => setShowPendingInvites(true)}
                className="btn btn-outline-light me-2 position-relative rounded-pill d-inline-flex align-items-center px-3 py-2"
                title="Inviti pendenti"
              >
                <i className="bi bi-bell-fill"></i>
                {pendingInvites.length > 0 && (
                  <span className="position-absolute top-0 start-100 translate-middle badge rounded-pill bg-danger">
                    {pendingInvites.length}
                  </span>
                )}
              </button>
              
              <button
                onClick={onLogout}
                className="btn btn-outline-light rounded-pill d-inline-flex align-items-center px-3 py-2"
                title="Logout"
              >
                <i className="bi bi-box-arrow-right"></i>
              </button>
            </div>
          </div>
        </div>
      </nav>

      {/* Main */}
      <div className="flex-grow-1 d-flex min-h-0">

        {/* Sidebar */}
        <div className="border-end d-flex flex-column sidebar bg-sidebar">
          <div className="border-bottom bg-white d-flex align-items-center sidebar-header">
            <div className="d-flex justify-content-between align-items-center w-100">
              <h5 className="mb-0 fw-bold" style={{color: 'var(--accent)'}}>
                <i className="bi bi-people-fill me-2"></i>
                I Tuoi Gruppi
              </h5>
              <button
                onClick={() => setShowCreateGroup(true)}
                className="btn btn-primary btn-sm rounded-pill shadow-sm px-2 py-1"
                title="Crea nuovo gruppo"
              >
                <i className="bi bi-plus-lg"></i>
              </button>
            </div>
          </div>

          <div className="flex-grow-1 overflow-auto p-4 sidebar-content">
            <GroupList
              groups={groups}
              activeGroup={activeGroup}
              onGroupSelect={onGroupSelect}
              isLoading={isLoadingGroups}
              onRefresh={onRefresh}
              token={user.token}
            />
          </div>
        </div>

        {/* Chat Area */}
        <div className="d-flex flex-column chat-area">
          {activeGroup ? (
            <>
              {/* Chat Header */}
              <div className="border-bottom bg-white shadow-sm flex-shrink-0 d-flex align-items-center chat-header">
                <div className="d-flex justify-content-between align-items-center w-100">
                  <div className="d-flex align-items-center">
                    <div className="rounded-circle d-flex align-items-center justify-content-center me-3 icon-circle" style={{width: '48px', height: '48px'}}>
                      <i className="bi bi-people-fill" style={{fontSize: '1.2rem'}}></i>
                    </div>
                    <div>
                      <h4 className="mb-1 fw-bold" style={{color: 'var(--accent)'}}>{activeGroup.name}</h4>
                      <small className="text-muted">
                        <i className="bi bi-person-lines-fill me-1"></i>
                        Chat di gruppo
                      </small>
                    </div>
                  </div>
                  <button
                    onClick={() => setShowInviteUser(true)}
                    className="btn btn-outline-primary rounded-pill shadow-sm px-4 py-2"
                    title="Invita utente"
                  >
                    <i className="bi bi-person-plus-fill me-2"></i>
                    Invita
                  </button>
                </div>
              </div>

              {/* Messages Container + Input Container */}
              <div className="position-relative overflow-hidden d-flex flex-column bg-chat messages-container">
                {/* Messages Area */}
                <div ref={messagesContainerRef} className="flex-grow-1 overflow-auto messages-scroll" style={{scrollBehavior: 'smooth'}}>
                  <MessageList
                    messages={messages}
                    isLoading={isLoadingMessages}
                    currentUser={user}
                  />
                </div>

                {/* Message Input */}
                <div className="flex-shrink-0 message-input-container">
                  <form onSubmit={handleSendMessage}>
                    <div className="input-group shadow-sm message-input-group">
                      <input
                        ref={messageInputRef}
                        type="text"
                        value={newMessage}
                        onChange={(e) => setNewMessage(e.target.value)}
                        placeholder="Scrivi un messaggio..."
                        className="form-control border-0 message-input"
                        disabled={!isConnected}
                        maxLength={1000}
                      />
                      <button
                        type="submit"
                        className="btn btn-primary shadow-sm bg-app message-send-btn"
                        disabled={!newMessage.trim() || !isConnected}
                      >
                        <i className="bi bi-send-fill" style={{fontSize: '1.1rem'}}></i>
                      </button>
                    </div>
                  </form>
                  
                  {!isConnected && (
                    <div className="text-white text-center mt-3">
                      <small>
                        <i className="bi bi-exclamation-triangle me-1"></i>
                        Connessione WebSocket persa. Riconnessione in corso...
                      </small>
                    </div>
                  )}
                </div>
              </div>
            </>
          ) : (
            <div className="d-flex flex-column justify-content-center align-items-center h-100 text-center p-5 bg-chat">
              <div className="p-5 rounded-5 bg-welcome">
                <div className="d-inline-flex align-items-center justify-content-center mb-4">
                  <i className="bi bi-chat-dots text-white fs-1"></i>
                </div>
                <h3 className="fw-bold text-white mb-3">Benvenuto in Ruggine!</h3>
                <p className="mb-4 fs-5 text-white">Seleziona un gruppo dalla barra laterale per iniziare a chattare.</p>
                {groups.length === 0 && !isLoadingGroups && (
                  <div className="d-flex align-items-center justify-content-center">
                    <i className="bi bi-info-circle-fill me-2 text-white"></i>
                    <span className='text-white'>Non fai ancora parte di nessun gruppo. Creane uno nuovo!</span>
                  </div>
                )}
              </div>
            </div>
          )}
        </div>
      </div>

      {/* Error Toast */}
      {error && (
        <div className="position-fixed top-0 end-0 p-3" style={{borderRadius: '15px', zIndex: 1050}}>
          <div className="toast show border-0 shadow-lg" role="alert">
            <div className="toast-header bg-danger text-white border-0">
              <i className="bi bi-exclamation-triangle-fill me-2"></i>
              <strong className="me-auto">Errore</strong>
              <button
                type="button"
                className="btn-close btn-close-white"
                onClick={() => setError('')}
              ></button>
            </div>
            <div className="toast-body">
              {error}
            </div>
          </div>
        </div>
      )}

      {/* Modals */}
      {showCreateGroup && (
        <CreateGroupModal
          onClose={() => setShowCreateGroup(false)}
          onCreate={handleCreateGroup}
        />
      )}

      {showInviteUser && activeGroup && (
        <InviteUserModal
          groupName={activeGroup.name}
          currentUser={user}
          onClose={() => setShowInviteUser(false)}
          onInvite={handleInviteUser}
        />
      )}

      {/* Modal per inviti pendenti */}
      {showPendingInvites && (
        <div className="modal show d-block" tabIndex="-1" style={{ backgroundColor: 'rgba(0,0,0,0.5)' }}>
          <div className="modal-dialog modal-dialog-centered">
            <div className="modal-content border-0 shadow-lg rounded-4">
              <div className="modal-header border-0 pb-0">
                <h5 className="modal-title fw-bold" style={{ color: 'var(--accent)' }}>
                  <i className="bi bi-bell-fill me-2" style={{ color: 'var(--accent)' }}></i>
                  Inviti Pendenti
                </h5>
                <button
                  type="button"
                  className="btn-close"
                  onClick={() => setShowPendingInvites(false)}
                ></button>
              </div>
              <div className="modal-body pt-2">
                {pendingInvites.length === 0 ? (
                  <div className="text-center py-4">
                    <i className="bi bi-inbox text-muted mb-3 fs-1"></i>
                    <p className="text-muted">Nessun invito pendente</p>
                  </div>
                  ) : (
                  <div className="mt-4 pending-invites-list">
                    {pendingInvites.map((invite) => (
                      <div key={invite.id} className="card notification-card mb-3 shadow-sm rounded-3">
                        <div className="card-body">
                          <h6 className="card-title fw-bold" style={{ color: 'var(--primary)' }}>
                            <i className="bi bi-people-fill me-2" style={{ color: 'var(--primary)' }}></i>
                            {invite.group_name}
                          </h6>
                          <p className="card-text">
                            Invitato da: <strong style={{ color: 'var(--primary)' }}>{invite.inviter_username}</strong>
                          </p>
                          <small className="text-muted">
                            {new Date(invite.created_at).toLocaleString('it-IT')}
                          </small>
                          <div className="mt-3 d-flex gap-2">
                            <button
                              onClick={() => handleAcceptInvite(invite.id)}
                              className="btn btn-accept rounded-pill px-3"
                            >
                              <i className="bi bi-check-lg me-1"></i>
                              Accetta
                            </button>
                            <button
                              onClick={() => handleDeclineInvite(invite.id)}
                              className="btn btn-outline-secondary rounded-pill px-3"
                            >
                              <i className="bi bi-x-lg me-1"></i>
                              Rifiuta
                            </button>
                          </div>
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </div>
              <div className="modal-footer border-0 pt-0">
                <button
                  type="button"
                  className="btn btn-outline-secondary rounded-pill px-4"
                  onClick={() => setShowPendingInvites(false)}
                >
                  Chiudi
                </button>
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Footer */}
      <footer className="text-white text-center py-2 border-top flex-shrink-0 footer-custom" style={{fontSize: '0.8rem', zIndex: 1}}>
        <div className="container-fluid">
          <div className="d-flex justify-content-between align-items-center">
            <div>
              © {new Date().getFullYear()} Ruggine Chat
            </div>
            <div>
              Made by MrRobot group
            </div>
          </div>
        </div>
      </footer>
    </div>
  );
}

export default Chat;