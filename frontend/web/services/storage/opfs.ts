/**
 * Origin Private File System (OPFS) wrapper for large blob storage.
 *
 * OPFS is available in modern browsers and provides fast, quota-managed
 * file storage.  Use this for map tile caches, media drafts, and other
 * large binary assets that don't fit well in IndexedDB.
 */

async function getOPFSRoot(): Promise<FileSystemDirectoryHandle> {
  if (!("storage" in navigator) || !("getDirectory" in navigator.storage)) {
    throw new Error("OPFS is not supported in this environment");
  }
  return navigator.storage.getDirectory();
}

export class OpfsRepo {
  constructor(private readonly dirName: string) {}

  private async getDir(): Promise<FileSystemDirectoryHandle> {
    const root = await getOPFSRoot();
    return root.getDirectoryHandle(this.dirName, { create: true });
  }

  async write(fileName: string, data: BufferSource | Blob): Promise<void> {
    const dir = await this.getDir();
    const fileHandle = await dir.getFileHandle(fileName, { create: true });
    const writable = await fileHandle.createWritable();
    await writable.write(data);
    await writable.close();
  }

  async read(fileName: string): Promise<File | null> {
    try {
      const dir = await this.getDir();
      const fileHandle = await dir.getFileHandle(fileName);
      return fileHandle.getFile();
    } catch {
      return null;
    }
  }

  async remove(fileName: string): Promise<void> {
    try {
      const dir = await this.getDir();
      await dir.removeEntry(fileName);
    } catch {
      // File may not exist — ignore
    }
  }

  async list(): Promise<string[]> {
    const dir = await this.getDir();
    const names: string[] = [];
    // @ts-expect-error -- async iterator may not be in all TS libs
    for await (const [name] of dir.entries()) {
      names.push(name as string);
    }
    return names;
  }
}
