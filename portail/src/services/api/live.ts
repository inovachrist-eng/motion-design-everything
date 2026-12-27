/** The live line with the program: opened once, taken up again alone when it drops. */
import type { LiveMessage } from './types/LiveMessage';

export function openLive(onMessage: (m: LiveMessage) => void, onState: (open: boolean) => void): () => void {
  let socket: WebSocket | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let wait = 1000;
  let closed = false;
  const connect = () => {
    socket = new WebSocket(`${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/api/ws`);
    socket.onopen = () => {
      wait = 1000;
      onState(true);
    };
    socket.onmessage = (e) => onMessage(JSON.parse(String(e.data)) as LiveMessage);
    socket.onclose = () => {
      if (closed) return;
      onState(false);
      timer = setTimeout(connect, wait);
      wait = Math.min(wait * 2, 15_000);
    };
  };
  connect();
  return () => {
    closed = true;
    clearTimeout(timer);
    socket?.close();
  };
}
