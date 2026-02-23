import { useState, useEffect, useCallback } from 'react';
import Auth from './components/Auth';
import Chat from './components/Chat';
import { getStoredAuth, clearStoredAuth } from './utils/storage';

function App() {
  const [user, setUser] = useState(null);
  const [isLoading, setIsLoading] = useState(true);
  const [groups, setGroups] = useState([]);
  const [activeGroup, setActiveGroup] = useState(null);
  const [isLoadingGroups, setIsLoadingGroups] = useState(false);
  const token = user?.token;

  // Carica auth salvato
  useEffect(() => {
    const storedAuth = getStoredAuth();
    if (storedAuth) {
      setUser(storedAuth);
    }
    setIsLoading(false);
  }, []);

  // Carica gruppi quando c'è un token
  useEffect(() => {
    if (token) {
      console.log('Token disponibile, carico gruppi...');
      refreshGroups();
    }
  }, [token]);

  const handleLogin = (authData) => {
    setUser(authData);
  };

  const handleLogout = () => {
    clearStoredAuth();
    setUser(null);
    setGroups([]);
    setActiveGroup(null);
  };

  const refreshGroups = useCallback(async () => {
    if (!token) return;
    
    setIsLoadingGroups(true);
    try {
      console.log('Caricando gruppi...');
      const response = await fetch(`http://localhost:3001/api/groups?token=${token}`);
      if (response.ok) {
        const data = await response.json();
        console.log('Gruppi caricati:', data);
        setGroups(data || []);
      } else {
        console.error('Errore caricamento gruppi:', response.status);
      }
    } catch (error) {
      console.error('Errore caricamento gruppi:', error);
    } finally {
      setIsLoadingGroups(false);
    }
  }, [token]);

  // Gestisce la selezione di un gruppo
  const handleGroupSelect = useCallback((group) => {
    console.log('Gruppo selezionato:', group.name);
    setActiveGroup(group);
  }, []);

  if (isLoading) {
    return (
      <div className="loading">
        <h2>Caricamento Ruggine...</h2>
      </div>
    );
  }

  if (!user) {
    return <Auth onLogin={handleLogin} />;
  }

  return (
    <div className="app">
      <Chat 
        user={user} 
        onLogout={handleLogout} 
        groups={groups} 
        activeGroup={activeGroup} 
        onGroupSelect={handleGroupSelect}
        isLoadingGroups={isLoadingGroups}
        onRefresh={refreshGroups}
      />
    </div>
  );
}

export default App;