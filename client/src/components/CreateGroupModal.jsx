import { useState } from 'react';

function CreateGroupModal({ onClose, onCreate }) {
  const [groupName, setGroupName] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState('');

  const handleSubmit = async (e) => {
    e.preventDefault();
    
    if (!groupName.trim()) {
      setError('Il nome del gruppo è obbligatorio');
      return;
    }

    if (groupName.trim().length > 100) {
      setError('Il nome del gruppo è troppo lungo (max 100 caratteri)');
      return;
    }

    setIsLoading(true);
    setError('');

    try {
      await onCreate(groupName.trim());
    } catch (err) {
      setError(err.message);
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
                <i className="bi bi-people-fill"></i>
              </div>
              Crea Nuovo Gruppo
            </h5>
            <button
              type="button"
              className="btn-close"
              onClick={onClose}
              disabled={isLoading}
            ></button>
          </div>
          
          <div className="modal-body pt-2 mt-4">
            <form onSubmit={handleSubmit}>
              <div className="mb-4">
                <label className="form-label fw-semibold" htmlFor="groupName">
                  Nome del Gruppo
                </label>
                <div className="input-group input-group-lg input-group-custom">
                  <span className="input-group-text input-group-text-custom">
                    <i className="bi bi-chat-square-text text-muted"></i>
                  </span>
                  <input
                    type="text"
                    id="groupName"
                    className="form-control form-control-custom"
                    value={groupName}
                    onChange={(e) => setGroupName(e.target.value)}
                    placeholder="es. Amici, Lavoro, Studio..."
                    disabled={isLoading}
                    maxLength={100}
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

              <div className="alert alert-info border-0 rounded-3 bg-info-light">
                <div className="d-flex align-items-start">
                  <i className="bi bi-lightbulb-fill text-info me-2 mt-1"></i>
                  <div>
                    <strong>Suggerimento:</strong> Una volta creato il gruppo, potrai invitare altri utenti 
                    tramite il pulsante "Invita" nell'interfaccia della chat.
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
              disabled={isLoading || !groupName.trim()}
            >
              {isLoading ? (
                <>
                  <span className="spinner-border spinner-border-sm me-2" role="status" aria-hidden="true"></span>
                  Creazione...
                </>
              ) : (
                <>
                  <i className="bi bi-plus-circle-fill me-2"></i>
                  Crea Gruppo
                </>
              )}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

export default CreateGroupModal;