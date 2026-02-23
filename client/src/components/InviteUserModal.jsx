import { useState } from 'react';

function InviteUserModal({ groupName, onClose, onInvite, currentUser }) {
  const [username, setUsername] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState('');
  const [success, setSuccess] = useState('');

  const handleSubmit = async (e) => {
    e.preventDefault();
    
    if (!username.trim()) {
      setError('Il nome utente è obbligatorio');
      return;
    }

    if (username.trim().length > 50) {
      setError('Il nome utente è troppo lungo (max 50 caratteri)');
      return;
    }

    // Controlla se l'utente sta cercando di invitare se stesso
    if (username.trim().toLowerCase() === currentUser.username.toLowerCase()) {
      setError('Non puoi invitare te stesso al gruppo');
      return;
    }

    setIsLoading(true);
    setError('');
    setSuccess('');

    try {
      await onInvite(username.trim());
      setSuccess('Invito inviato con successo!');
      
      // Chiudi il modal dopo 1.5 secondi per mostrare il messaggio di successo
      setTimeout(() => {
        onClose();
      }, 1500);
      
    } catch (err) {
      // Gestisci diversi tipi di errori
      let errorMessage = err.message;
      
      if (errorMessage.includes('Utente non trovato') || errorMessage.includes('non trovato')) {
        setError('Utente non trovato. Verifica che il nome utente sia corretto.');
      } else if (errorMessage.includes('già membro') || errorMessage.includes('already member')) {
        setError('L\'utente è già membro di questo gruppo.');
      } else if (errorMessage.includes('già invitato') || errorMessage.includes('already invited')) {
        setError('L\'utente è già stato invitato a questo gruppo.');
      } else {
        setError(errorMessage || 'Errore durante l\'invio dell\'invito');
      }
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <div className="modal show d-block modal-backdrop-custom" tabIndex="-1">
      <div className="modal-dialog modal-dialog-centered">
        <div className="modal-content border-0 shadow-lg rounded-card">
          <div className="modal-header border-0 pb-0">
            <h5 className="modal-title d-flex align-items-center fw-bold" style={{color: 'var(--accent)'}}>
              <div className="d-inline-flex align-items-center justify-content-center rounded-circle me-3 icon-circle" style={{width: '45px', height: '45px'}}>
                <i className="bi bi-person-plus-fill"></i>
              </div>
              Invita Utente
            </h5>
            <button
              type="button"
              className="btn-close"
              onClick={onClose}
              disabled={isLoading}
            ></button>
          </div>
          
          <div className="modal-body pt-2 mt-4">
            <div className="mb-4">
              <div className="card border-0 bg-light rounded-3">
                <div className="card-body p-3">
                  <div className="d-flex align-items-center">
                    <i className="bi bi-people-fill me-2" style={{color: 'var(--accent)'}}></i>
                    <strong style={{color: 'var(--accent)'}}>Gruppo: </strong>
                    <span className="ms-2 fw-semibold">{groupName}</span>
                  </div>
                </div>
              </div>
            </div>

            <form onSubmit={handleSubmit}>
              <div className="mb-4 mt-4">
                <label className="form-label fw-semibold" htmlFor="username">
                  Nome Utente da Invitare
                </label>
                <div className="input-group input-group-lg input-group-custom">
                  <span className="input-group-text input-group-text-custom">
                    <i className="bi bi-at text-muted"></i>
                  </span>
                  <input
                    type="text"
                    id="username"
                    className="form-control form-control-custom"
                    value={username}
                    onChange={(e) => setUsername(e.target.value)}
                    placeholder="es. mario_rossi"
                    disabled={isLoading}
                    maxLength={50}
                    autoFocus
                  />
                </div>
              </div>

              {error && (
                <div className="alert alert-danger border-0 rounded-3">
                  <div className="d-flex align-items-center">
                    <i className="bi bi-exclamation-triangle-fill me-2"></i>
                    <div>{error}</div>
                  </div>
                </div>
              )}

              {success && (
                <div className="alert alert-success border-0 rounded-3">
                  <div className="d-flex align-items-center">
                    <i className="bi bi-check-circle-fill me-2"></i>
                    <div>{success}</div>
                  </div>
                </div>
              )}

              <div className="alert alert-info border-0 rounded-3 bg-info-light">
                <div className="d-flex align-items-start">
                  <i className="bi bi-info-circle-fill text-info me-2 mt-1"></i>
                  <div>
                    <strong>Informazione:</strong> L'utente riceverà una notifica dell'invito e potrà 
                    scegliere se accettare o rifiutare l'invito al gruppo.
                  </div>
                </div>
              </div>
            </form>
          </div>

          <div className="modal-footer border-0 pt-0">
            <button
              type="button"
              onClick={onClose}
              className="btn btn-outline-secondary rounded-pill px-4"
              disabled={isLoading}
            >
              Annulla
            </button>
            <button
              type="submit"
              onClick={handleSubmit}
              className="btn btn-primary rounded-pill px-4 shadow-sm"
              disabled={isLoading || !username.trim()}
            >
              {isLoading ? (
                <>
                  <span className="spinner-border spinner-border-sm me-2" role="status" aria-hidden="true"></span>
                  Invio...
                </>
              ) : (
                <>
                  <i className="bi bi-send-fill me-2"></i>
                  Invia Invito
                </>
              )}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

export default InviteUserModal;