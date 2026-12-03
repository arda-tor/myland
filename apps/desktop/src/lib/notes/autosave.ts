import type { Note, UpdateNoteRequest } from '../api/client.js';

export type NoteSaveResult =
  | { ok: true; note: Note }
  | { ok: false; offline: boolean; message: string };

export type SaveStatus = 'idle' | 'pending' | 'saving' | 'saved' | 'error' | 'readonly';
type Pending = UpdateNoteRequest | (() => UpdateNoteRequest | null);

interface Options {
  delayMs?: number;
  save: (id: string, patch: UpdateNoteRequest) => Promise<NoteSaveResult>;
  onStatus: (id: string, status: SaveStatus, message?: string) => void;
}

interface Entry {
  pending?: Pending;
  timer?: ReturnType<typeof setTimeout>;
  inFlight?: Promise<void>;
}

export function createNoteAutosave({ delayMs = 900, save, onStatus }: Options) {
  const entries = new Map<string, Entry>();
  let disposed = false;

  function clearTimer(entry: Entry) {
    clearTimeout(entry.timer);
    entry.timer = undefined;
  }

  function flushOne(id: string): Promise<void> {
    const entry = entries.get(id);
    if (!entry) return Promise.resolve();
    clearTimer(entry);
    if (entry.inFlight) return entry.inFlight;
    if (!entry.pending) return Promise.resolve();

    // Start on the next microtask so inFlight is assigned even for a no-op patch.
    entry.inFlight = Promise.resolve().then(async () => {
      while (entry.pending && !entry.timer) {
        const pending = entry.pending;
        entry.pending = undefined;
        const patch = typeof pending === 'function' ? pending() : pending;
        if (!patch) continue;

        onStatus(id, 'saving');
        const result = await save(id, patch).catch((error: unknown) => ({
          ok: false as const,
          offline: false,
          message: String(error),
        }));
        if (entries.get(id) !== entry) return;
        if (!result.ok) {
          entry.pending ??= pending;
          clearTimer(entry);
          onStatus(id, result.offline ? 'readonly' : 'error', result.message);
          return;
        }
        // An edit queued during a request can follow immediately after its acknowledgement.
        if (entry.pending) clearTimer(entry);
      }
      onStatus(id, entry.pending ? 'pending' : 'saved');
    }).finally(() => {
      entry.inFlight = undefined;
      if (!entry.pending && entries.get(id) === entry) entries.delete(id);
    });
    return entry.inFlight;
  }

  async function flush(id?: string): Promise<void> {
    await Promise.all((id === undefined ? [...entries.keys()] : [id]).map(flushOne));
  }

  return {
    schedule(id: string, pending: Pending) {
      if (disposed) return;
      const entry = entries.get(id) ?? {};
      entries.set(id, entry);
      entry.pending = pending;
      clearTimer(entry);
      entry.timer = setTimeout(() => void flushOne(id), delayMs);
      onStatus(id, 'pending');
    },
    flush,
    async discard(id: string) {
      const entry = entries.get(id);
      if (!entry) return;
      clearTimer(entry);
      entry.pending = undefined;
      entries.delete(id);
      await entry.inFlight;
    },
    hasPending(id?: string) {
      const entriesToCheck = id === undefined ? [...entries.values()] : [entries.get(id)];
      return entriesToCheck.some((entry) => Boolean(entry?.pending || entry?.inFlight));
    },
    async dispose() {
      disposed = true;
      await flush();
      entries.clear();
    },
  };
}
