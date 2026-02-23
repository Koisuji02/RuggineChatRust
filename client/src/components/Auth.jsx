import { useState } from 'react';
import { storeAuth } from '../utils/storage';

const API_BASE = 'http://localhost:3001/api';

function Auth({ onLogin }) {
  // Default to login view; user can toggle to register/signup
  const [isRegister, setIsRegister] = useState(false);
  const [username, setUsername] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState('');
  const [success, setSuccess] = useState('');
  const [password, setPassword] = useState('');

  const handleSubmit = async (e) => {
    e.preventDefault();
    
    if (!username.trim()) {
      setError('Il nome utente è obbligatorio');
      return;
    }
    if (!password.trim()) {
      setError('La password è obbligatoria');
      return;
    }
    if (password.trim().length < 6) {
      setError('La password deve avere almeno 6 caratteri');
      return;
    }

    setIsLoading(true);
    setError('');
    setSuccess('');

    try {
      const endpoint = isRegister ? '/register' : '/login';
      const response = await fetch(`${API_BASE}${endpoint}`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({ username: username.trim(), password: password.trim() }),
      });

      const data = await response.json();

      if (!response.ok) {
        throw new Error(data.error || 'Errore durante l\'autenticazione');
      }

      const authData = {
        user_id: data.user_id,
        username: username.trim(),
        token: data.token,
      };

      storeAuth(authData);
      
      if (isRegister) {
        setSuccess(data.message || 'Registrazione completata con successo!');
        setTimeout(() => {
          onLogin(authData);
        }, 1000);
      } else {
        onLogin(authData);
      }

    } catch (err) {
      setError(err.message);
      
      if (!isRegister && err.message.includes('non trovato')) {
        setError('Utente non trovato. Prova a registrarti prima.');
      }
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <div className="min-vh-100 d-flex align-items-center auth-background">
      <div className="container">
        <div className="row justify-content-center">
          <div className="col-12 col-sm-10 col-md-8 col-lg-6 col-xl-5">
            <div className="card border-0 shadow-lg rounded-4">
              <div className="card-body p-5">

                <div className="text-center mb-5">
                  <div className="mb-4">
                    <div className="d-inline-flex align-items-center justify-content-center rounded-circle shadow-sm" style={{width: '80px', height: '80px', backgroundColor: 'var(--primary)'}}>
                      <i className="bi bi-chat-dots-fill text-white" style={{fontSize: '2.5rem'}}></i>
                    </div>
                  </div>
                  <h1 className="display-5 fw-bold mb-5" style={{color: 'var(--graphite)'}}>
                    Ruggine
                  </h1>

                  <div className="btn-group w-100" role="group">
                    <button
                      type="button"
                      className={`btn ${!isRegister ? 'btn-primary' : 'btn-outline-primary'}`}
                      onClick={() => {
                        setIsRegister(false);
                        setError('');
                        setSuccess('');
                      }}
                      disabled={isLoading}
                    >
                      <i className="bi bi-box-arrow-in-right me-2"></i>
                      Accedi
                    </button>
                    <button
                      type="button"
                      className={`btn ${isRegister ? 'btn-primary' : 'btn-outline-primary'}`}
                      onClick={() => {
                        setIsRegister(true);
                        setError('');
                        setSuccess('');
                      }}
                      disabled={isLoading}
                    >
                      <i className="bi bi-person-plus me-2"></i>
                      Registrati
                    </button>
                  </div>
                </div>

                <form onSubmit={handleSubmit}>
                  <div className="mb-4">
                    <label className="form-label fw-semibold" htmlFor="username">
                      Nome Utente
                    </label>
                    <div className="input-group input-group-lg">
                      <span className="input-group-text bg-light border-end-0">
                        <i className="bi bi-person text-muted"></i>
                      </span>
                      <input
                        type="text"
                        id="username"
                        className="form-control border-start-0"
                        value={username}
                        onChange={(e) => setUsername(e.target.value)}
                        placeholder="es. mario_rossi"
                        disabled={isLoading}
                        maxLength={50}
                        autoComplete="username"
                      />
                    </div>
                  </div>

                  <div className="mb-4">
                    <label className="form-label fw-semibold" htmlFor="password">
                      Password
                    </label>
                    <div className="input-group input-group-lg">
                      <span className="input-group-text bg-light border-end-0">
                        <i className="bi bi-lock text-muted"></i>
                      </span>
                      <input
                        type="password"
                        id="password"
                        className="form-control border-start-0"
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        placeholder="••••••••"
                        disabled={isLoading}
                        maxLength={128}
                        autoComplete={isRegister ? 'new-password' : 'current-password'}
                      />
                    </div>
                  </div>

                  {error && (
                    <div className="alert alert-danger border-0 rounded-3" role="alert">
                      <div className="d-flex align-items-center">
                        <div className="flex-shrink-0 me-2">
                          <i className="bi bi-exclamation-triangle-fill"></i>
                        </div>
                        <div>
                          {error}
                        </div>
                      </div>
                    </div>
                  )}

                  {success && (
                    <div className="alert alert-success border-0 rounded-3" role="alert">
                      <div className="d-flex align-items-center">
                        <div className="flex-shrink-0 me-2">
                          <i className="bi bi-check-circle-fill"></i>
                        </div>
                        <div>
                          {success}
                        </div>
                      </div>
                    </div>
                  )}

                  <button
                    type="submit"
                    className="btn btn-primary btn-lg w-100 d-flex align-items-center justify-content-center gap-2 shadow-sm mt-5"
                    disabled={isLoading || !username.trim() || !password.trim()}
                  >
                    {isLoading ? (
                      <>
                        <span className="spinner-border spinner-border-sm" role="status" aria-hidden="true"></span>
                        <span>Caricamento...</span>
                      </>
                    ) : (
                      <>
                        <i className={`bi ${isRegister ? 'bi-person-plus' : 'bi-box-arrow-in-right'}`}></i>
                        <span className="fw-semibold">
                          {isRegister ? 'Crea Account' : 'Accedi Ora'}
                        </span>
                      </>
                    )}
                  </button>
                </form>
                
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

export default Auth;