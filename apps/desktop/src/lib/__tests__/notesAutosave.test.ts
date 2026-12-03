import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Note, UpdateNoteRequest } from '../api/client.js';
import { createNoteAutosave, type NoteSaveResult } from '../notes/autosave.js';

const saved = { ok: true, note: {} as Note } satisfies NoteSaveResult;
const title = (value: string) => ({ title: value });

function setup() {
  const save = vi.fn<(id: string, patch: UpdateNoteRequest) => Promise<NoteSaveResult>>().mockResolvedValue(saved);
  const onStatus = vi.fn();
  return { save, onStatus, queue: createNoteAutosave({ save, onStatus }) };
}

describe('Per-note autosave', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('debounces the latest edit and supports an immediate flush', async () => {
    const { save, queue } = setup();
    queue.schedule('a', title('first'));
    await vi.advanceTimersByTimeAsync(500);
    queue.schedule('a', title('latest'));
    await vi.advanceTimersByTimeAsync(899);
    expect(save).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    expect(save).toHaveBeenLastCalledWith('a', title('latest'));
    queue.schedule('a', title('immediate'));
    await queue.flush('a');
    expect(save).toHaveBeenLastCalledWith('a', title('immediate'));
    expect(queue.hasPending()).toBe(false);
  });

  it('flushes notes independently and drains all notes on dispose', async () => {
    const { save, queue } = setup();
    queue.schedule('a', title('a edit'));
    queue.schedule('b', title('b edit'));
    await queue.flush('a');
    expect(save.mock.calls).toEqual([['a', title('a edit')]]);
    expect(queue.hasPending('b')).toBe(true);
    await queue.dispose();
    expect(save.mock.calls).toEqual([['a', title('a edit')], ['b', title('b edit')]]);
    expect(vi.getTimerCount()).toBe(0);
  });

  it('serializes the latest patch and computes reversions against the acknowledged copy', async () => {
    const { save, queue } = setup();
    let acknowledgedTitle = 'original';
    let acknowledge: () => void = () => { throw new Error('No request started'); };
    save.mockImplementationOnce(() => new Promise((resolve) => {
      acknowledge = () => { acknowledgedTitle = 'in flight'; resolve(saved); };
    }));
    queue.schedule('a', title('in flight'));
    const first = queue.flush('a');
    await Promise.resolve();
    queue.schedule('a', title('superseded'));
    queue.schedule('a', () => acknowledgedTitle === 'original' ? null : title('original'));
    expect(save).toHaveBeenCalledTimes(1);
    acknowledge();
    await first;
    expect(save.mock.calls).toEqual([['a', title('in flight')], ['a', title('original')]]);
  });

  it.each([[false, 'error'], [true, 'readonly']] as const)(
    'retains a failed patch and retries it only on an explicit flush (offline: %s)',
    async (offline, status) => {
      const { save, onStatus, queue } = setup();
      save.mockResolvedValueOnce({ ok: false, offline, message: 'Ağ hatası' });
      queue.schedule('a', title('retry'));
      await queue.flush('a');
      expect(onStatus).toHaveBeenLastCalledWith('a', status, 'Ağ hatası');
      expect(queue.hasPending('a')).toBe(true);
      await vi.advanceTimersByTimeAsync(10000);
      expect(save).toHaveBeenCalledTimes(1);
      await queue.flush('a');
      expect(save).toHaveBeenLastCalledWith('a', title('retry'));
      expect(onStatus).toHaveBeenLastCalledWith('a', 'saved');
    },
  );

  it('discards pending writes before deleting a note', async () => {
    const { save, queue } = setup();
    queue.schedule('a', title('discarded'));
    await queue.discard('a');
    await vi.advanceTimersByTimeAsync(900);
    expect(save).not.toHaveBeenCalled();
    expect(queue.hasPending('a')).toBe(false);
  });
});
