const AUTH_KEY = 'ruggine_auth';

export function storeAuth(authData) {
  try {
    localStorage.setItem(AUTH_KEY, JSON.stringify(authData));
  } catch (err) {
    console.error('Errore salvataggio dati autenticazione:', err);
  }
}

export function getStoredAuth() {
  try {
    const stored = localStorage.getItem(AUTH_KEY);
    return stored ? JSON.parse(stored) : null;
  } catch (err) {
    console.error('Errore caricamento dati autenticazione:', err);
    return null;
  }
}

export function clearStoredAuth() {
  try {
    localStorage.removeItem(AUTH_KEY);
  } catch (err) {
    console.error('Errore rimozione dati autenticazione:', err);
  }
}