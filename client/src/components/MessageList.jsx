import { useEffect, useRef } from 'react';

function MessageList({ messages, isLoading, currentUser }) {
  const messagesEndRef = useRef(null);

  const scrollToBottom = () => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'auto' });
  };

  useEffect(() => {
    if (messages.length > 0) {
      scrollToBottom();
    }
  }, [messages]);

  if (isLoading) {
    return (
      <div className="d-flex justify-content-center align-items-center h-100">
        <div className="text-center">
          <div className="spinner-border text-primary" role="status" style={{width: '3rem', height: '3rem'}}/>
        </div>
      </div>
    );
  }

  if (messages.length === 0) {
    return (
      <div className="d-flex flex-column justify-content-center align-items-center h-100 text-center p-5">
        <div className="p-5 rounded-5 bg-welcome">
          <div className="d-inline-flex align-items-center justify-content-center mb-4">
            <i className="bi bi-chat-text text-white fs-1"></i>
          </div>
          <h3 className="fw-bold text-white mb-3">Nessun messaggio</h3>
          <p className="mb-0 fs-5 text-white">Sii il primo a scrivere in questo gruppo!</p>
        </div>
      </div>
    );
  }

  const formatTime = (timestamp) => {
    const date = new Date(timestamp);
    const now = new Date();
    const diffMs = now - date;
    const diffDays = Math.floor(diffMs / (1000 * 60 * 60 * 24));

    if (diffDays === 0) {
      return date.toLocaleTimeString('it-IT', { 
        hour: '2-digit', 
        minute: '2-digit' 
      });
    } else if (diffDays === 1) {
      return `Ieri ${date.toLocaleTimeString('it-IT', { 
        hour: '2-digit', 
        minute: '2-digit' 
      })}`;
    } else if (diffDays < 7) {
      return date.toLocaleDateString('it-IT', { 
        weekday: 'short',
        hour: '2-digit', 
        minute: '2-digit' 
      });
    } else {
      return date.toLocaleDateString('it-IT', {
        day: '2-digit',
        month: '2-digit',
        hour: '2-digit',
        minute: '2-digit'
      });
    }
  };

  return (
    <div className="p-4 h-100">
      <div className="d-flex flex-column gap-3">
        {messages.map((message) => {
          const isOwnMessage = message.user_id === currentUser.user_id || 
                             message.username === currentUser.username;
          
          return (
            <div 
              key={message.id} 
              className={`d-flex ${isOwnMessage ? 'justify-content-end' : 'justify-content-start'}`}
            >
              <div 
                className={`card border-0 shadow-sm message-bubble message-card ${
                  isOwnMessage 
                    ? 'text-white message-card-own' 
                    : 'message-card-other'
                }`}
              >
                <div className="card-body p-3">
                  <div className="d-flex justify-content-between align-items-center mb-2">
                    <small 
                      className={`fw-semibold ${
                        isOwnMessage ? 'text-white opacity-75-custom' : ''
                      }`}
                      style={{
                        color: !isOwnMessage ? 'var(--accent)' : undefined
                      }}
                    >
                      <i className={`bi ${isOwnMessage ? 'bi-person-fill' : 'bi-person'} me-1`}></i>
                      {isOwnMessage ? 'Tu' : (message.username || 'Utente')}
                    </small>
                    <small 
                      className={`ms-2 ${
                        isOwnMessage ? 'text-white opacity-75-custom' : 'text-muted'
                      }`}
                    >
                      {formatTime(message.timestamp)}
                    </small>
                  </div>
                  <div className={`fw-normal ${isOwnMessage ? 'text-white' : 'text-dark'}`}>
                    {message.content}
                  </div>
                </div>
              </div>
            </div>
          );
        })}
      </div>
      <div ref={messagesEndRef} />
    </div>
  );
}

export default MessageList;