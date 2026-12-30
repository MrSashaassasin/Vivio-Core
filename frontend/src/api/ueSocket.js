const DEFAULT_WS_URL = 'ws://127.0.0.1:8765/ws';

export function createUeSocket({ sessionId = 'demo', url = DEFAULT_WS_URL, onMessage, onStatus } = {}) {
  let socket = null;

  const connect = () => {
    const target = `${url}?role=client&sessionId=${encodeURIComponent(sessionId)}`;
    socket = new WebSocket(target);

    socket.onopen = () => {
      if (onStatus) onStatus('connected');
    };

    socket.onclose = () => {
      if (onStatus) onStatus('disconnected');
    };

    socket.onerror = () => {
      if (onStatus) onStatus('error');
    };

    socket.onmessage = (event) => {
      if (!onMessage) return;
      try {
        onMessage(JSON.parse(event.data));
      } catch {
        onMessage({ type: 'raw', payload: event.data });
      }
    };
  };

  const sendCommand = (type, payload = {}) => {
    if (!socket || socket.readyState !== WebSocket.OPEN) return false;
    socket.send(
      JSON.stringify({
        type,
        sessionId,
        timestamp: new Date().toISOString(),
        payload,
      })
    );
    return true;
  };

  const close = () => {
    if (socket) {
      socket.close();
      socket = null;
    }
  };

  return { connect, sendCommand, close };
}
