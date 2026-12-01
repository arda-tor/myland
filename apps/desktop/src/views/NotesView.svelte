<script lang="ts">
  import { Button } from '@myland/ui';
  import KnowledgeGraph from '../components/notes/KnowledgeGraph.svelte';
  import VaultEditor from '../components/notes/VaultEditor.svelte';
  import VaultExplorer from '../components/notes/VaultExplorer.svelte';
  import VaultInspector from '../components/notes/VaultInspector.svelte';
  import type { Note } from '../lib/api/index.js';
  import type { MyLandAppStore } from '../lib/state/appStore.svelte.js';
  import {
    buildFolderTree,
    computeBacklinks,
    computeOutgoingLinks,
    normalizeFolderPath,
    resolveNoteByTitle,
  } from '../lib/utils/vault.js';

  interface Props {
    store: MyLandAppStore;
  }

  let { store }: Props = $props();

  let explorerOpen = $state(true);
  // Default inspector collapsed below 1360px so 1280x720 laptops keep generous editor space
  let inspectorOpen = $state(typeof window !== 'undefined' ? window.innerWidth >= 1360 : true);
  let graphMode = $state(false);
  let extraFolders = $state<string[]>([]);
  let scrollToSlug = $state<string | null>(null);

  let loadedNoteId = $state<string | null>(null);
  let draftTitle = $state('');
  let draftContent = $state('');
  let draftFolder = $state('');
  let draftTags = $state<string[]>([]);

  const activeNote = $derived(
    store.notes.find((n) => n.id === store.selectedNoteId) ?? store.notes[0] ?? null
  );

  // Sync active draft whenever activeNote changes
  $effect(() => {
    if (activeNote) {
      if (!store.openNoteIds.includes(activeNote.id)) {
        store.openNoteTab(activeNote.id);
      }
      if (activeNote.id !== loadedNoteId) {
        loadedNoteId = activeNote.id;
        draftTitle = activeNote.title;
        draftContent = activeNote.content_markdown;
        draftFolder = activeNote.folder ?? '';
        draftTags = [...activeNote.tags];
        scrollToSlug = null;
      }
    } else if (loadedNoteId !== null) {
      loadedNoteId = null;
      draftTitle = '';
      draftContent = '';
      draftFolder = '';
      draftTags = [];
    }
  });

  const openTabNotes = $derived(
    store.openNoteIds
      .map((id) => store.notes.find((n) => n.id === id))
      .filter((n): n is Note => n !== undefined)
  );

  const isDirty = $derived.by(() => {
    if (!activeNote) return false;
    const normalizedDraftFolder = normalizeFolderPath(draftFolder) ?? '';
    const normalizedNoteFolder = activeNote.folder ?? '';
    return (
      draftTitle.trim() !== activeNote.title ||
      draftContent !== activeNote.content_markdown ||
      normalizedDraftFolder !== normalizedNoteFolder ||
      draftTags.join('\u0000') !== activeNote.tags.join('\u0000')
    );
  });

  const folderTree = $derived(buildFolderTree(store.notes, extraFolders));

  const allTags = $derived.by(() => {
    const set = new Set<string>();
    for (const note of store.notes) {
      for (const tag of note.tags) set.add(tag);
    }
    return Array.from(set).sort((a, b) => a.localeCompare(b, 'tr'));
  });

  const backlinks = $derived(computeBacklinks(store.notes, activeNote));
  const outgoing = $derived.by(() => {
    if (!activeNote) return [];
    return computeOutgoingLinks(store.notes, {
      ...activeNote,
      content_markdown: draftContent,
    });
  });

  function selectNote(noteId: string): void {
    store.openNoteTab(noteId);
    graphMode = false;
  }

  function closeTab(noteId: string): void {
    store.closeNoteTab(noteId);
  }

  async function createNoteInFolder(folder: string | null, customTitle?: string): Promise<void> {
    const title = customTitle?.trim() || 'Yeni not';
    const created = await store.createNote({
      title,
      folder: folder ?? null,
      content_markdown: `# ${title}\n\nNot içeriğini buraya yazın.`,
      tags: [],
      pinned: false,
    });
    if (created) {
      loadedNoteId = created.id;
      draftTitle = created.title;
      draftContent = created.content_markdown;
      draftFolder = created.folder ?? '';
      draftTags = [...created.tags];
      selectNote(created.id);
    }
  }

  function handleCreateFolder(folderPath: string): void {
    if (!extraFolders.includes(folderPath)) {
      extraFolders = [...extraFolders, folderPath];
    }
  }

  async function handleSave(): Promise<void> {
    if (!activeNote) return;
    const normalizedFolder = normalizeFolderPath(draftFolder);
    const shouldClearFolder = normalizedFolder === null && activeNote.folder !== null;
    const updated = await store.updateNote(activeNote.id, {
      title: draftTitle.trim() || activeNote.title,
      content_markdown: draftContent,
      tags: draftTags,
      folder: normalizedFolder,
      clear_folder: shouldClearFolder,
    });
    if (updated) {
      draftTitle = updated.title;
      draftContent = updated.content_markdown;
      draftFolder = updated.folder ?? '';
      draftTags = [...updated.tags];
    }
  }

  async function handleTogglePin(): Promise<void> {
    if (!activeNote) return;
    await store.updateNote(activeNote.id, { pinned: !activeNote.pinned });
  }

  async function handleDelete(): Promise<void> {
    if (!activeNote) return;
    const removedId = activeNote.id;
    await store.deleteNote(removedId);
    store.closeNoteTab(removedId);
  }

  async function handleWikiLinkClick(target: string, resolved: boolean): Promise<void> {
    const existing = resolveNoteByTitle(store.notes, target);
    if (existing) {
      selectNote(existing.id);
      return;
    }
    if (!resolved && !store.isOfflineReadOnly) {
      await createNoteInFolder(activeNote?.folder ?? null, target);
    }
  }

  async function handleCreateMissingNote(title: string): Promise<void> {
    if (store.isOfflineReadOnly) return;
    await createNoteInFolder(activeNote?.folder ?? null, title);
  }

  async function handleChecklistToggle(updatedMarkdown: string): Promise<void> {
    draftContent = updatedMarkdown;
    if (!activeNote || store.isOfflineReadOnly) return;
    await store.updateNote(activeNote.id, { content_markdown: updatedMarkdown });
  }

  function handleToggleInspector(): void {
    const next = !inspectorOpen;
    inspectorOpen = next;
    // Keep wide editor space on 1280px laptops when opening Inspector
    if (next && typeof window !== 'undefined' && window.innerWidth < 1360) {
      explorerOpen = false;
    }
  }

  function handleToggleExplorer(): void {
    const next = !explorerOpen;
    explorerOpen = next;
    if (next && typeof window !== 'undefined' && window.innerWidth < 1360) {
      inspectorOpen = false;
    }
  }
</script>

<section
  class="vault-shell {explorerOpen ? '' : 'vault-shell--no-left'} {inspectorOpen && !graphMode
    ? ''
    : 'vault-shell--no-right'}"
  aria-label="Bilgi Kasası Çalışma Alanı"
>
  {#if explorerOpen}
    <VaultExplorer
      notes={store.notes}
      activeNoteId={activeNote?.id ?? null}
      {extraFolders}
      readOnly={store.isOfflineReadOnly}
      graphActive={graphMode}
      onSelectNote={selectNote}
      onCreateNote={(folder) => void createNoteInFolder(folder)}
      onCreateFolder={handleCreateFolder}
      onOpenFullGraph={() => (graphMode = !graphMode)}
      onCollapse={handleToggleExplorer}
    />
  {/if}

  <div class="vault-center">
    {#if graphMode}
      <div class="full-graph-pane">
        <div class="full-graph-head">
          <div class="row-inline">
            {#if !explorerOpen}
              <Button variant="secondary" onclick={handleToggleExplorer}>Gezgini aç</Button>
            {/if}
            <div>
              <h1 class="full-graph-title">Tüm bilgi kasası grafiği</h1>
              <p class="text-label">
                Wiki bağlantıları (düz) ve ortak etiket ilişkileri (kesikli). Düğümleri sürükleyin veya tıklayarak nota gidin.
              </p>
            </div>
          </div>
          <Button variant="primary" onclick={() => (graphMode = false)}>
            Editöre dön
          </Button>
        </div>

        <KnowledgeGraph
          notes={store.notes}
          activeNoteId={activeNote?.id ?? null}
          mode="full"
          allFolders={folderTree.allFolderPaths}
          {allTags}
          readOnly={store.isOfflineReadOnly}
          onSelectNote={selectNote}
          onCreateMissingNote={(title) => void handleCreateMissingNote(title)}
        />
      </div>
    {:else}
      <VaultEditor
        notes={store.notes}
        {openTabNotes}
        {activeNote}
        allFolderPaths={folderTree.allFolderPaths}
        {draftTitle}
        {draftContent}
        {draftFolder}
        {draftTags}
        {isDirty}
        readOnly={store.isOfflineReadOnly}
        showShortcutHints={store.showShortcutHints}
        {explorerOpen}
        {inspectorOpen}
        {graphMode}
        backlinksCount={backlinks.length}
        outgoingCount={outgoing.length}
        {scrollToSlug}
        onDraftChange={(patch) => {
          if (patch.title !== undefined) draftTitle = patch.title;
          if (patch.content !== undefined) draftContent = patch.content;
          if (patch.folder !== undefined) draftFolder = patch.folder;
          if (patch.tags !== undefined) draftTags = patch.tags;
        }}
        onSwitchTab={selectNote}
        onCloseTab={closeTab}
        onSave={() => void handleSave()}
        onTogglePin={() => void handleTogglePin()}
        onDelete={() => void handleDelete()}
        onCreateNote={() => void createNoteInFolder(null)}
        onToggleExplorer={handleToggleExplorer}
        onToggleInspector={handleToggleInspector}
        onToggleGraph={() => (graphMode = !graphMode)}
        onWikiLinkClick={(target, resolved) => void handleWikiLinkClick(target, resolved)}
        onChecklistToggle={(md) => void handleChecklistToggle(md)}
      />
    {/if}
  </div>

  {#if inspectorOpen && !graphMode}
    <VaultInspector
      notes={store.notes}
      {activeNote}
      draftMarkdown={draftContent}
      readOnly={store.isOfflineReadOnly}
      onSelectNote={selectNote}
      onCreateMissingNote={(title) => void handleCreateMissingNote(title)}
      onSelectHeading={(slug) => {
        scrollToSlug = null;
        queueMicrotask(() => {
          scrollToSlug = slug;
        });
      }}
      onOpenFullGraph={() => (graphMode = true)}
    />
  {/if}
</section>

<style>
  .vault-shell {
    display: grid;
    grid-template-columns: 240px minmax(0, 1fr) 272px;
    min-height: calc(100vh - var(--topbar-h, 52px) - var(--s-5) * 2);
    border: 1px solid var(--line);
    border-radius: var(--r-lg);
    background-color: var(--card);
    overflow: hidden;
    min-width: 0;
    max-width: 100%;
  }

  .vault-shell--no-left {
    grid-template-columns: minmax(0, 1fr) 272px;
  }

  .vault-shell--no-right {
    grid-template-columns: 240px minmax(0, 1fr);
  }

  .vault-shell--no-left.vault-shell--no-right {
    grid-template-columns: minmax(0, 1fr);
  }

  .vault-center {
    min-width: 0;
    max-width: 100%;
    display: flex;
    flex-direction: column;
  }

  .full-graph-pane {
    display: flex;
    flex-direction: column;
    gap: var(--s-4);
    padding: var(--s-5);
    min-width: 0;
  }

  .full-graph-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
  }

  .full-graph-title {
    font-size: var(--t-h2);
    font-weight: 600;
    color: var(--ink);
  }

  @media (max-width: 960px) {
    .vault-shell,
    .vault-shell--no-left,
    .vault-shell--no-right {
      grid-template-columns: 1fr;
    }
  }
</style>
