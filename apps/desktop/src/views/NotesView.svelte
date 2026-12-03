<script lang="ts">
  import { Button, EmptyState, Modal } from '@myland/ui';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import { SvelteMap } from 'svelte/reactivity';
  import NoteCanvas from '../components/notes/NoteCanvas.svelte';
  import NoteList from '../components/notes/NoteList.svelte';
  import type { Note } from '../lib/api/client.js';
  import { createNoteAutosave, type SaveStatus } from '../lib/notes/autosave.js';
  import { buildNotePatch, draftFromNote, type NoteDraft } from '../lib/notes/draft.js';
  import { collectFolders, collectTags, filterNotes, sortNotes, type NoteListFilter, type NoteScope } from '../lib/notes/noteList.js';
  import { computeNoteStats, resolveNoteByTitle, toggleMarkdownChecklistLine, UNTITLED_NOTE_TITLE } from '../lib/notes/noteText.js';
  import type { MyLandAppStore } from '../lib/state/appStore.svelte.js';
  import { formatDateTime } from '../lib/utils/dates.js';

  let { store }: { store: MyLandAppStore } = $props();

  type DraftFields = Omit<NoteDraft, 'noteId'>;

  function readPreference(key: string) {
    try { return typeof window === 'undefined' ? null : localStorage.getItem(`myland.notes.${key}`); }
    catch { return null; }
  }

  function writePreference(key: string, value: string) {
    try { if (typeof window !== 'undefined') localStorage.setItem(`myland.notes.${key}`, value); }
    catch { /* Storage can be disabled. */ }
  }

  let listHidden = $state(readPreference('listHidden') === 'true');
  let sourceMode = $state(false);
  let narrow = $state(false);
  let mobilePane = $state<'list' | 'canvas'>('list');
  let query = $state('');
  let scope = $state<NoteScope>('all');
  let filter = $state<NoteListFilter>(null);
  let creating = $state(false);
  let deleting = $state(false);
  let pinning = $state(false);
  let deleteOpen = $state(false);
  let deleteTarget = $state<Note | null>(null);
  let infoOpen = $state(false);
  let canvas = $state<NoteCanvas>();
  let list = $state<NoteList>();
  let workspace: HTMLElement;
  let previousId: string | undefined;
  let destroyed = false;
  const edits = new SvelteMap<string, Partial<DraftFields>>();
  const statuses = new SvelteMap<string, { status: SaveStatus; message?: string }>();
  const pinErrors = new SvelteMap<string, string>();

  const sorted = $derived(sortNotes(store.notes));
  const visible = $derived(filterNotes(sorted, { query, scope, filter }));
  const folders = $derived(collectFolders(sorted));
  const tags = $derived(collectTags(sorted));
  const active = $derived(sorted.find((note) => note.id === store.selectedNoteId) ?? null);
  const draft = $derived(active ? { ...draftFromNote(active), ...edits.get(active.id) } : null);
  const existingTitles = $derived(new Set(store.notes.map((note) => note.title.trim().toLocaleLowerCase('tr-TR'))));
  const stats = $derived(computeNoteStats(draft?.content ?? ''));
  const saveState = $derived.by(() => {
    if (!active) return { status: 'idle' as const };
    const state = statuses.get(active.id);
    if (state && state.status !== 'saved') return state;
    const message = pinErrors.get(active.id);
    return message ? { status: 'error' as const, message } : { status: 'idle' as const };
  });

  const autosave = createNoteAutosave({
    save: (id, patch) => store.saveNoteQuietly(id, patch),
    onStatus(id, status, message) {
      if (destroyed) return;
      statuses.set(id, { status, message });
      if (status === 'saved') {
        // Keep local-only values that validation kept out of the saved patch.
        const fields = edits.get(id);
        const remaining: Partial<DraftFields> = {};
        const saved = store.notes.find((note) => note.id === id);
        if (fields?.title !== undefined && fields.title !== saved?.title) remaining.title = fields.title;
        if (fields?.folder !== undefined && fields.folder !== (saved?.folder ?? '')) remaining.folder = fields.folder;
        if (Object.keys(remaining).length) edits.set(id, remaining);
        else edits.delete(id);
      }
    },
  });

  onMount(() => {
    const media = matchMedia('(max-width: 900px)');
    const measure = () => (narrow = media.matches);
    measure();
    media.addEventListener('change', measure);
    return () => media.removeEventListener('change', measure);
  });

  $effect(() => {
    if (store.isOfflineReadOnly) sourceMode = false;
  });

  $effect(() => {
    const id = active?.id;
    const first = sorted[0]?.id;
    const requested = store.noteRevealRequest;
    // Changes to filtering or a save response must not trigger navigation.
    untrack(() => {
      if (requested && requested === id) {
        revealNote(requested);
      } else if (id && id !== previousId && !visible.some((note) => note.id === id)) {
        clearFilters();
      }
      if (!id && first && !deleting) store.selectNote(first);
      if (id !== previousId) {
        sourceMode = false;
        if (previousId) void autosave.flush(previousId);
        previousId = id;
      }
    });
  });

  function clearFilters() {
    query = '';
    scope = 'all';
    filter = null;
  }

  function revealNote(id: string, focus = false) {
    if (!visible.some((note) => note.id === id)) clearFilters();
    store.selectNote(id);
    mobilePane = 'canvas';
    if (focus && narrow) void tick().then(() => canvas?.focusListToggle());
  }

  function toggleList() {
    if (narrow) {
      mobilePane = 'list';
      void tick().then(() => {
        const selected = workspace.querySelector<HTMLElement>('.note-row[aria-current]');
        (selected ?? workspace.querySelector<HTMLElement>('input[type="search"]'))?.focus();
      });
    } else {
      listHidden = !listHidden;
      writePreference('listHidden', String(listHidden));
    }
  }

  async function createNote() {
    if (store.isOfflineReadOnly || creating) return;
    creating = true;
    const folder = filter?.kind === 'folder' ? filter.value : null;
    const note = await store.createNote({
      title: UNTITLED_NOTE_TITLE,
      content_markdown: '',
      tags: [],
      folder,
      pinned: false,
    }, { quiet: true });
    creating = false;
    if (!note || destroyed) return;
    query = '';
    scope = 'all';
    if (filter?.kind === 'tag') filter = null;
    edits.set(note.id, { title: '' });
    sourceMode = false;
    revealNote(note.id);
    await tick();
    canvas?.focusTitle();
  }

  function edit(patch: Partial<DraftFields>) {
    if (!active || store.isOfflineReadOnly || deleting) return;
    const id = active.id;
    edits.set(id, { ...edits.get(id), ...patch });
    // Compute against the acknowledged server copy when the request starts. A newer
    // edit may set a field back to its original value while a save is in flight.
    autosave.schedule(id, () => {
      const current = store.notes.find((note) => note.id === id);
      return current ? buildNotePatch({ ...draftFromNote(current), ...edits.get(id) }, current) : null;
    });
  }

  function toggleTask(line: number) {
    if (!draft || store.isOfflineReadOnly || deleting) return;
    edit({ content: toggleMarkdownChecklistLine(draft.content, line) });
    void autosave.flush(draft.noteId);
  }

  function followWikiLink(title: string) {
    const note = resolveNoteByTitle(store.notes, title);
    if (note) revealNote(note.id);
  }

  async function togglePin() {
    if (!active || pinning || store.isOfflineReadOnly || deleting) return;
    pinning = true;
    const { id, pinned } = active;
    const result = await store.saveNoteQuietly(id, { pinned: !pinned });
    pinning = false;
    if (result.ok) pinErrors.delete(id);
    else pinErrors.set(id, result.message);
  }

  function retry() {
    if (!active || store.isOfflineReadOnly) return;
    if (autosave.hasPending(active.id)) void autosave.flush(active.id);
    else if (pinErrors.has(active.id)) void togglePin();
  }

  async function confirmDelete() {
    if (!deleteTarget || deleting || store.isOfflineReadOnly) return;
    deleting = true;
    const id = deleteTarget.id;
    const index = visible.findIndex((note) => note.id === id);
    const next = index < 0 ? visible[0] : visible[index + 1] ?? visible[index - 1];
    await autosave.flush(id);
    const wasSelected = store.selectedNoteId === id;
    const result = await store.deleteNote(id, { quiet: true });
    if (result !== null) {
      await autosave.discard(id);
      edits.delete(id);
      statuses.delete(id);
      pinErrors.delete(id);
      if (wasSelected && !store.selectedNoteId) store.selectNote(next?.id ?? null);
      if (!store.notes.length) mobilePane = 'list';
    }
    deleting = false;
    deleteOpen = false;
    if (result !== null && wasSelected) {
      await tick();
      if (canvas) canvas.focusListToggle();
      else workspace.querySelector<HTMLElement>('button:not(:disabled)')?.focus();
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if ((!event.ctrlKey && !event.metaKey) || event.altKey || store.commandPaletteOpen || deleteOpen || infoOpen) return;
    if (event.key.toLowerCase() === 'f' && store.notes.length) {
      event.preventDefault();
      if (narrow) mobilePane = 'list';
      else if (listHidden) toggleList();
      void tick().then(() => list?.focusSearch());
    }
    if (event.key.toLowerCase() === 's') {
      event.preventDefault();
      if (active && !store.isOfflineReadOnly) void autosave.flush(active.id);
    }
  }

  function beforeUnload(event: BeforeUnloadEvent) {
    if (!autosave.hasPending()) return;
    void autosave.flush();
    event.preventDefault();
    event.returnValue = '';
  }

  onDestroy(() => {
    destroyed = true;
    void autosave.dispose().then(() => store.syncAfterQuietNoteWrites()).catch(console.error);
  });
</script>

<svelte:window onkeydown={handleKeydown} onbeforeunload={beforeUnload} />

<section class="notes-workspace" class:single={narrow || listHidden || !store.notes.length}
  aria-label="Notlar çalışma alanı" bind:this={workspace}>
  {#if store.notes.length && (narrow ? mobilePane === 'list' : !listHidden)}
    <NoteList bind:this={list} notes={visible} total={sorted.length} selectedId={active?.id ?? null} {folders} {tags}
      readOnly={store.isOfflineReadOnly} {creating}
      bind:query bind:scope bind:filter onSelect={(id) => revealNote(id, true)}
      onCreate={() => void createNote()} onClear={clearFilters} />
  {/if}

  {#if active && draft && (!narrow || mobilePane === 'canvas')}
    {#key active.id}
      <NoteCanvas bind:this={canvas} note={active} {draft} {folders} {existingTitles}
        {sourceMode} readOnly={store.isOfflineReadOnly} busy={deleting} {narrow} {listHidden}
        status={saveState.status} saveError={saveState.message}
        onSource={() => (sourceMode = !sourceMode)} onToggleList={toggleList}
        onPin={() => void togglePin()} onInfo={() => (infoOpen = true)}
        onDelete={() => { deleteTarget = active; deleteOpen = true; }}
        onRetry={retry} onChange={edit} onChecklist={toggleTask} onWikiLink={followWikiLink} />
    {/key}
  {:else if !store.notes.length}
    <div class="empty">
      <EmptyState title="Henüz not yok" description={store.isOfflineReadOnly ? 'Salt okunur' : undefined}>
        {#snippet action()}
          <Button variant="primary" disabled={store.isOfflineReadOnly || creating} onclick={() => void createNote()}>
            İlk notunu oluştur
          </Button>
        {/snippet}
      </EmptyState>
    </div>
  {/if}
</section>

<Modal bind:open={deleteOpen} title="Not silinsin mi?"
  description={`“${deleteTarget?.title ?? UNTITLED_NOTE_TITLE}” silinecek.`}>
  {#snippet footer()}
    <Button variant="secondary" disabled={deleting} onclick={() => (deleteOpen = false)}>Vazgeç</Button>
    <Button variant="primary" disabled={deleting || store.isOfflineReadOnly} onclick={() => void confirmDelete()}>Notu sil</Button>
  {/snippet}
</Modal>

<Modal bind:open={infoOpen} title="Not bilgileri">
  {#if active}
    <dl>
      <dt>Oluşturulma</dt><dd>{formatDateTime(active.created_at)}</dd>
      <dt>Son güncelleme</dt><dd>{formatDateTime(active.updated_at)}</dd>
      <dt>Kelime</dt><dd>{stats.words}</dd>
      <dt>Karakter</dt><dd>{stats.chars}</dd>
      <dt>Okuma süresi</dt><dd>{stats.readingMinutes} dk</dd>
    </dl>
  {/if}
</Modal>

<style>
  .notes-workspace {
    display: grid;
    grid-template-columns: clamp(280px, 24vw, 340px) minmax(0, 1fr);
    height: 100%;
    min-height: 0;
  }
  .single { grid-template-columns: minmax(0, 1fr); }
  .empty { max-width: 720px; width: 100%; margin-inline: auto; padding-block: var(--s-7); }
  .empty :global(.empty-state) { background: transparent; border: 0; }
  dl { display: grid; grid-template-columns: auto 1fr; gap: var(--s-2) var(--s-4); }
  dt { color: var(--muted); }
  dd { margin: 0; font-variant-numeric: tabular-nums; }
  @media (max-width: 900px) {
    .notes-workspace { grid-template-columns: minmax(0, 1fr); height: auto; }
  }
</style>
