type Listener = (event: { topic: string; payload: unknown }) => void;

export class WsClient {
  private connected = false;
  private reconnectAttempts = 0;
  private readonly listeners = new Set<Listener>();

  connect() {
    this.connected = true;
    this.reconnectAttempts = 0;
  }

  disconnect() {
    this.connected = false;
  }

  isConnected() {
    return this.connected;
  }

  reconnect() {
    this.reconnectAttempts += 1;
    this.connected = true;
    return this.reconnectAttempts;
  }

  subscribe(listener: Listener) {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  emit(topic: string, payload: unknown) {
    this.listeners.forEach((listener) => listener({ topic, payload }));
  }
}
