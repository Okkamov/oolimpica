import { beforeEach, describe, expect, it } from "vitest";
import { CacheRepo } from "~/services/storage/cache-repo";

describe("cache repo", () => {
  beforeEach(() => {
    const storage = new Map<string, string>();
    const localStorageMock = {
      setItem: (key: string, value: string) => storage.set(key, value),
      getItem: (key: string) => storage.get(key) ?? null,
      removeItem: (key: string) => storage.delete(key)
    };
    Object.defineProperty(globalThis, "localStorage", {
      configurable: true,
      value: localStorageMock
    });
  });

  it("saves, loads and clears values", () => {
    const repo = new CacheRepo<{ title: string }>("k");
    repo.save({ title: "hello" });
    expect(repo.load()).toEqual({ title: "hello" });
    repo.clear();
    expect(repo.load()).toBeNull();
  });
});
