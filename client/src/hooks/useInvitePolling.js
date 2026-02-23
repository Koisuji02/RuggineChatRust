import { useEffect, useRef } from 'react';

function useInvitePolling(sendWebSocketMessage, intervalMs = 1000) {
  const intervalRef = useRef(null);

  useEffect(() => {
    if (!sendWebSocketMessage) {
      return;
    }

    const pollInvites = () => {
      sendWebSocketMessage({
        type: 'get_pending_invitations'
      });
    };

    // Primo controllo immediato
    pollInvites();

    // Polling continuo
    intervalRef.current = setInterval(pollInvites, intervalMs);

    return () => {
      if (intervalRef.current) {
        clearInterval(intervalRef.current);
        intervalRef.current = null;
      }
    };
  }, [sendWebSocketMessage, intervalMs]);

  const stopPolling = () => {
    if (intervalRef.current) {
      clearInterval(intervalRef.current);
      intervalRef.current = null;
    }
  };

  return { stopPolling };
}

export default useInvitePolling;