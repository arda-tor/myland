import { describe, expect, it } from 'vitest';
import { OfflineReadOnlyError, WebFallbackMyLandClient } from '../api/index.js';

describe('Offline Read-Only UI client write guard', () => {
  it('allows reads and universal search offline while strictly rejecting every write', async () => {
    const client = new WebFallbackMyLandClient();
    const initialTasks = await client.listTasks();
    const initialNotes = await client.listNotes();
    const initialTransactions = await client.listTransactions();
    const initialSubs = await client.listSubscriptions();
    const initialDocs = await client.listDocuments();

    // Switch to offline read-only mode
    const offlineStatus = await client.setSimulatedOffline(true);
    expect(offlineStatus.connectivity).toBe('offline_read_only');

    // Reads and universal search still work offline
    expect((await client.listTasks()).length).toBe(initialTasks.length);
    expect((await client.listNotes()).length).toBe(initialNotes.length);
    expect((await client.getDashboardSummary()).total_notes_count).toBe(initialNotes.length);
    const hits = await client.universalSearch('Pasaport');
    expect(hits.length).toBeGreaterThan(0);

    // Every write mutation must throw OfflineReadOnlyError
    await expect(client.createTask({ title: 'Çevrimdışı görev' })).rejects.toBeInstanceOf(
      OfflineReadOnlyError
    );
    await expect(
      client.updateTask(initialTasks[0].id, { status: 'done' })
    ).rejects.toBeInstanceOf(OfflineReadOnlyError);
    await expect(client.deleteTask(initialTasks[0].id)).rejects.toBeInstanceOf(
      OfflineReadOnlyError
    );
    await expect(
      client.createHabit({ name: 'Su içme', target_per_week: 7 })
    ).rejects.toBeInstanceOf(OfflineReadOnlyError);
    await expect(
      client.createNote({ title: 'Not', content_markdown: 'İçerik', tags: [] })
    ).rejects.toBeInstanceOf(OfflineReadOnlyError);
    await expect(
      client.createTransaction({
        kind: 'expense',
        amount: { minor_units: 1000, currency: 'TRY' },
        category: 'Market',
        description: 'Test',
        occurred_on: '2026-12-01',
      })
    ).rejects.toBeInstanceOf(OfflineReadOnlyError);
    await expect(
      client.createSubscription({
        name: 'Bulut',
        amount: { minor_units: 999, currency: 'EUR' },
        billing_cycle: 'monthly',
        next_renewal_date: '2026-12-15',
      })
    ).rejects.toBeInstanceOf(OfflineReadOnlyError);
    await expect(
      client.createDocument({ title: 'Fatura', category: 'Garanti' })
    ).rejects.toBeInstanceOf(OfflineReadOnlyError);

    // Local cache remains completely untouched
    expect((await client.listTasks()).length).toBe(initialTasks.length);
    expect((await client.listNotes()).length).toBe(initialNotes.length);
    expect((await client.listTransactions()).length).toBe(initialTransactions.length);
    expect((await client.listSubscriptions()).length).toBe(initialSubs.length);
    expect((await client.listDocuments()).length).toBe(initialDocs.length);

    // Returning online re-enables writes immediately
    const onlineStatus = await client.setSimulatedOffline(false);
    expect(onlineStatus.connectivity).toBe('online');

    const created = await client.createTask({ title: 'Çevrimiçi yeni görev' });
    expect(created.title).toBe('Çevrimiçi yeni görev');
    expect((await client.listTasks()).length).toBe(initialTasks.length + 1);
  });

  it('allows login recovery directly when client starts in offline_read_only without deadlocking', async () => {
    const base = new WebFallbackMyLandClient({ initialOffline: true });
    let loginAttempted = false;

    const recoveringClient = new Proxy(base, {
      get(target, prop, receiver) {
        if (prop === 'login') {
          return async (req: { email: string; password: string }) => {
            loginAttempted = true;
            await target.setSimulatedOffline(false);
            return target.login(req);
          };
        }
        const value = Reflect.get(target, prop, receiver);
        return typeof value === 'function' ? value.bind(target) : value;
      },
    });

    const { MyLandAppStore } = await import('../state/appStore.svelte.js');
    const store = new MyLandAppStore(recoveringClient);
    await store.initialize();
    expect(store.isOfflineReadOnly).toBe(true);

    // Domain writes remain blocked while offline
    const blockedTask = await store.createTask({ title: 'Engellenmeli' });
    expect(blockedTask).toBeNull();
    expect(store.errorMessage).toContain('Çevrimdışı');

    // Login bypasses the offline write guard and recovers to online
    const ok = await store.login({ email: 'arda@example.com', password: 'super-secure-password' });
    expect(ok).toBe(true);
    expect(loginAttempted).toBe(true);
    expect(store.isOnline).toBe(true);
  });

  it('defaults showShortcutHints to false and toggles cleanly', async () => {
    const { MyLandAppStore } = await import('../state/appStore.svelte.js');
    const store = new MyLandAppStore(new WebFallbackMyLandClient());
    expect(store.showShortcutHints).toBe(false);

    store.toggleShortcutHints();
    expect(store.showShortcutHints).toBe(true);

    store.toggleShortcutHints();
    expect(store.showShortcutHints).toBe(false);

    store.setShortcutHints(true);
    expect(store.showShortcutHints).toBe(true);
  });
});
