import { describe, expect, it, vi } from 'vitest';
import { WebFallbackMyLandClient } from '../api/index.js';
import { MyLandAppStore } from '../state/appStore.svelte.js';

async function setup() {
  const client = new WebFallbackMyLandClient();
  const store = new MyLandAppStore(client);
  await store.initialize();
  return { client, store, note: store.notes[0] };
}

describe('Quiet note writes', () => {
  it('updates the note without banners or view refresh, then refreshes once on exit', async () => {
    const { client, store, note } = await setup();
    const listTasks = vi.spyOn(client, 'listTasks');
    const result = await store.saveNoteQuietly(note.id, { title: 'Güncel not' });
    expect(result.ok).toBe(true);
    expect(store.notes.find(({ id }) => id === note.id)?.title).toBe('Güncel not');
    expect(store.noticeMessage).toBeNull();
    expect(store.errorMessage).toBeNull();
    expect(listTasks).not.toHaveBeenCalled();
    await store.syncAfterQuietNoteWrites();
    await store.syncAfterQuietNoteWrites();
    expect(listTasks).toHaveBeenCalledTimes(1);
  });

  it('short-circuits writes offline', async () => {
    const { client, store, note } = await setup();
    await store.setSimulatedOffline(true);
    const update = vi.spyOn(client, 'updateNote');
    expect(await store.saveNoteQuietly(note.id, { pinned: false })).toMatchObject({ ok: false, offline: true });
    expect(update).not.toHaveBeenCalled();
    expect(store.errorMessage).toBeNull();
  });

  it('silently creates and deletes a note while maintaining selection and the list', async () => {
    const { store } = await setup();
    const created = await store.createNote({ title: 'Yeni', content_markdown: '', tags: [] }, { quiet: true });
    expect(created).not.toBeNull();
    expect(store.selectedNoteId).toBe(created?.id);
    expect(store.notes[0].title).toBe('Yeni');
    expect(store.noticeMessage).toBeNull();
    if (!created) throw new Error('Note creation failed');
    await store.deleteNote(created.id, { quiet: true });
    expect(store.selectedNoteId).toBeNull();
    expect(store.notes.some(({ id }) => id === created.id)).toBe(false);
    expect(store.noticeMessage).toBeNull();
  });

  it('serializes pin and text saves and preserves both changes', async () => {
    const { store, note } = await setup();
    await Promise.all([
      store.saveNoteQuietly(note.id, { content_markdown: 'Güncel içerik' }),
      store.saveNoteQuietly(note.id, { pinned: !note.pinned }),
    ]);
    expect(store.notes.find(({ id }) => id === note.id)).toMatchObject({
      content_markdown: 'Güncel içerik',
      pinned: !note.pinned,
    });
  });
});
