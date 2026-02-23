import { useState, useEffect, useCallback, useRef } from 'react';

const API_BASE_URL = 'http://localhost:3001/api';
const WS_URL = 'ws://localhost:3002';
const RECONNECT_DELAY = 5000;
const MAX_RECONNECT_ATTEMPTS = 3;
const PING_INTERVAL = 30000;

export function useWebSocket(token) {
  const [isConnected, setIsConnected] = useState(false);
  const [messages, setMessages] = useState([]);
  const [reconnectCount, setReconnectCount] = useState(0);
  
  const wsRef = useRef(null);
  const reconnectTimeoutRef = useRef(null);
  const pingIntervalRef = useRef(null);
  const isManualClose = useRef(false);
  const isConnecting = useRef(false);

  const startPingInterval = useCallback(() => {
    if (pingIntervalRef.current) {
      clearInterval(pingIntervalRef.current);
    }
    
    pingIntervalRef.current = setInterval(() => {
      if (wsRef.current?.readyState === WebSocket.OPEN) {
        try {
          console.log('Invio ping per mantenere connessione attiva');
          wsRef.current.send(JSON.stringify({ type: 'ping' }));
        } catch (err) {
          console.error('Errore invio ping:', err);
        }
      }
    }, PING_INTERVAL);
  }, []);

  const connect = useCallback(() => {
    if (!token) {
      console.log('Token mancante, non posso connettermi');
      return;
    }
    
    if (token.length < 10) {
      console.log('Token troppo corto, potrebbe essere invalido:', token);
      return;
    }
    
    if (isConnecting.current) {
      console.log('Connessione già in corso...');
      return;
    }
    
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      console.log('WebSocket già connesso');
      return;
    }

    isConnecting.current = true;
    console.log('Tentativo di connessione WebSocket a', WS_URL);

    try {
      const ws = new WebSocket(WS_URL);
      
      ws.onopen = () => {
        console.log('WebSocket connesso con successo');
        setIsConnected(true);
        setReconnectCount(0);
        isConnecting.current = false;
        
        startPingInterval();
        
        console.log('Invio autenticazione con token:', token.substring(0, 10) + '...');
        ws.send(JSON.stringify({
          type: 'auth',
          token: token
        }));
      };

      ws.onmessage = (event) => {
        try {
          const message = JSON.parse(event.data);
          console.log('Messaggio ricevuto:', message);
          
          if (message.type !== 'pong' && message.type !== 'ping') {
            setMessages(prev => [...prev, message]);
          }
        } catch (err) {
          console.error('Errore parsing messaggio WebSocket:', err);
        }
      };

      ws.onclose = (event) => {
        console.log('WebSocket disconnesso. Code:', event.code, 'Reason:', event.reason);
        setIsConnected(false);
        isConnecting.current = false;
        
        if (pingIntervalRef.current) {
          clearInterval(pingIntervalRef.current);
          pingIntervalRef.current = null;
        }
        
        // RICONNESSIONE AUTOMATICA CON TIMER
        if (!isManualClose.current && reconnectCount < MAX_RECONNECT_ATTEMPTS) {
          console.log(`Programmo riconnessione ${reconnectCount + 1}/${MAX_RECONNECT_ATTEMPTS} in ${RECONNECT_DELAY/1000}s`);
          
          reconnectTimeoutRef.current = setTimeout(() => {
            setReconnectCount(prev => prev + 1);
            connect();
          }, RECONNECT_DELAY);
        }
      };

      ws.onerror = (error) => {
        console.error('Errore WebSocket:', error);
        setIsConnected(false);
        isConnecting.current = false;
      };

      wsRef.current = ws;
      
    } catch (err) {
      console.error('Errore creazione WebSocket:', err);
      setIsConnected(false);
      isConnecting.current = false;
    }
  }, [token, reconnectCount, startPingInterval]); // AGGIUNTE LE DIPENDENZE

  const disconnect = useCallback(() => {
    isManualClose.current = true;
    
    if (reconnectTimeoutRef.current) {
      clearTimeout(reconnectTimeoutRef.current);
      reconnectTimeoutRef.current = null;
    }
    
    if (pingIntervalRef.current) {
      clearInterval(pingIntervalRef.current);
      pingIntervalRef.current = null;
    }
    
    if (wsRef.current) {
      wsRef.current.close();
      wsRef.current = null;
    }
    
    setIsConnected(false);
    setReconnectCount(0);
  }, []);

  const sendMessage = useCallback((message) => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      try {
        wsRef.current.send(JSON.stringify(message));
        return true;
      } catch (err) {
        console.error('Errore invio messaggio WebSocket:', err);
        return false;
      }
    } else {
      console.warn('WebSocket non connesso, impossibile inviare messaggio');
      return false;
    }
  }, []);

  // USEEFFECT CON TIMER INIZIALE - QUA ERA IL PROBLEMA!
  useEffect(() => {
    if (token && !isConnecting.current) {
      isManualClose.current = false;
      
      // TIMER DI 1 SECONDO PER LA CONNESSIONE INIZIALE
      const initialConnectTimeout = setTimeout(() => {
        if (token && !isConnecting.current) {
          connect();
        }
      }, 1000);
      
      return () => {
        clearTimeout(initialConnectTimeout);
        disconnect();
      };
    }

    return () => {
      disconnect();
    };
  }, [token, connect, disconnect]); // AGGIUNTE DIPENDENZE

  // Cleanup on unmount
  useEffect(() => {
    return () => {
      if (reconnectTimeoutRef.current) {
        clearTimeout(reconnectTimeoutRef.current);
      }
      if (pingIntervalRef.current) {
        clearInterval(pingIntervalRef.current);
      }
    };
  }, []);

  return {
    isConnected,
    messages,
    sendMessage,
    connect,
    disconnect
  };
}