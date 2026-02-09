export type SyncEvent<TPayload = unknown> = {
  id: string;
  type: string;
  payload: TPayload;
};

export class SyncEngine<TPayload = unknown> {
  private queue: Array<SyncEvent<TPayload>> = [];

  enqueue(event: SyncEvent<TPayload>) {
    const exists = this.queue.some((item) => item.id === event.id);
    if (!exists) {
      this.queue.push(event);
    }
  }

  size() {
    return this.queue.length;
  }

  async replay(handler: (event: SyncEvent<TPayload>) => Promise<void>) {
    const pending = [...this.queue];
    for (const event of pending) {
      await handler(event);
      this.queue = this.queue.filter((item) => item.id !== event.id);
    }
  }
}
