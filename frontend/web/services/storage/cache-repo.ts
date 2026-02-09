export class CacheRepo<TValue> {
  constructor(private readonly key: string) {}

  save(value: TValue): void {
    if (typeof localStorage === "undefined") {
      return;
    }

    localStorage.setItem(this.key, JSON.stringify(value));
  }

  load(): TValue | null {
    if (typeof localStorage === "undefined") {
      return null;
    }

    const raw = localStorage.getItem(this.key);
    if (!raw) {
      return null;
    }

    return JSON.parse(raw) as TValue;
  }

  clear(): void {
    if (typeof localStorage === "undefined") {
      return;
    }

    localStorage.removeItem(this.key);
  }
}
