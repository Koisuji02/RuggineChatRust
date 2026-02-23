const API_BASE = 'http://localhost:3001/api';

// API per i messaggi
export const getGroupMessages = async (groupId, userToken, limit = 50) => {
  const response = await fetch(
    `${API_BASE}/groups/${groupId}/messages?token=${encodeURIComponent(userToken)}&limit=${limit}`
  );
  
  if (!response.ok) {
    throw new Error(`Errore HTTP ${response.status}: ${response.statusText}`);
  }
  
  return await response.json();
};

// API per i gruppi
export const createGroup = async (groupName, userToken) => {
  const response = await fetch(`${API_BASE}/groups`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      name: groupName,
      user_token: userToken
    }),
  });

  if (!response.ok) {
    const errorData = await response.json();
    throw new Error(errorData.error || 'Errore creazione gruppo');
  }

  return await response.json();
};

export const inviteUser = async (groupId, username, inviterToken) => {
  const response = await fetch(`${API_BASE}/groups/${groupId}/invite`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      invited_username: username,
      inviter_token: inviterToken
    }),
  });

  if (!response.ok) {
    const errorData = await response.json();
    throw new Error(errorData.error || 'Errore invio invito');
  }

  return await response.json();
};

// API per l'autenticazione
export const login = async (username, password) => {
  const response = await fetch(`${API_BASE}/auth/login`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({ username, password }),
  });

  if (!response.ok) {
    const errorData = await response.json();
    throw new Error(errorData.error || 'Errore login');
  }

  return await response.json();
};

export const register = async (username, password) => {
  const response = await fetch(`${API_BASE}/auth/register`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({ username, password }),
  });

  if (!response.ok) {
    const errorData = await response.json();
    throw new Error(errorData.error || 'Errore registrazione');
  }

  return await response.json();
};