<script lang="ts">
  import ServiceIcon from '../../lib/components/ServiceIcon.svelte';
  import type { Note } from '../../lib/api/index.js';
  import {
    buildFolderTree,
    normalizeFolderPath,
    validateFolderPath,
    type FolderTreeNode,
  } from '../../lib/utils/vault.js';

  type ExplorerTab = 'folders' | 'tags' | 'pinned';

  interface Props {
    notes: readonly Note[];
    activeNoteId: string | null;
    extraFolders: readonly string[];
    readOnly: boolean;
    graphActive: boolean;
    onSelectNote: (noteId: string) => void;
    onCreateNote: (folder: string | null) => void;
    onCreateFolder: (folderPath: string) => void;
    onOpenFullGraph: () => void;
    onCollapse?: () => void;
  }

  let {
    notes,
    activeNoteId,
    extraFolders,
    readOnly,
    graphActive,
    onSelectNote,
    onCreateNote,
    onCreateFolder,
    onOpenFullGraph,
    onCollapse,
  }: Props = $props();

  let activeTab = $state<ExplorerTab>('folders');
  let filterQuery = $state('');
  let selectedTag = $state<string | null>(null);
  let collapsedFolders = $state<Record<string, boolean>>({});
  let addingFolder = $state(false);
  let newFolderInput = $state('');
  let folderError = $state<string | null>(null);

  const filteredNotes = $derived.by(() => {
    const q = filterQuery.trim().toLocaleLowerCase('tr-TR');
    if (!q) return [...notes];
    return notes.filter((n) => {
      const hay = `${n.title} ${n.folder ?? ''} ${n.tags.join(' ')} ${n.content_markdown}`.toLocaleLowerCase(
        'tr-TR'
      );
      return hay.includes(q);
    });
  });

  const folderTree = $derived(
    buildFolderTree(filteredNotes, filterQuery.trim() ? [] : extraFolders)
  );

  const tagCounts = $derived.by(() => {
    const map = new Map<string, number>();
    for (const note of filteredNotes) {
      for (const tag of note.tags) {
        map.set(tag, (map.get(tag) ?? 0) + 1);
      }
    }
    return Array.from(map.entries()).sort(
      (a, b) => b[1] - a[1] || a[0].localeCompare(b[0], 'tr')
    );
  });

  const tagFilteredNotes = $derived(
    selectedTag
      ? filteredNotes.filter((n) => n.tags.includes(selectedTag!))
      : filteredNotes
  );

  const pinnedNotes = $derived(filteredNotes.filter((n) => n.pinned));

  function toggleFolder(path: string): void {
    collapsedFolders = {
      ...collapsedFolders,
      [path]: !collapsedFolders[path],
    };
  }

  function submitNewFolder(event: SubmitEvent): void {
    event.preventDefault();
    const err = validateFolderPath(newFolderInput);
    if (err) {
      folderError = err;
      return;
    }
    const normalized = normalizeFolderPath(newFolderInput);
    if (!normalized) {
      folderError = 'Klasör adı girin (ör. Altyapı/Ağ).';
      return;
    }
    folderError = null;
    onCreateFolder(normalized);
    newFolderInput = '';
    addingFolder = false;
  }
</script>

{#snippet renderFolder(node: FolderTreeNode, depth: number)}
  {@const isCollapsed = Boolean(collapsedFolders[node.path])}
  <div class="tree-folder" style:--depth={depth}>
    <div class="tree-folder__row">
      <button
        type="button"
        class="tree-folder__toggle"
        aria-expanded={!isCollapsed}
        onclick={() => toggleFolder(node.path)}
      >
        <span class="tree-chevron {isCollapsed ? '' : 'tree-chevron--open'}" aria-hidden="true">
          <ServiceIcon name="chevron-right" size={14} />
        </span>
        <span class="tree-folder__name">{node.name}</span>
        <span class="tree-count tabular">{node.totalNoteCount}</span>
      </button>

      <button
        type="button"
        class="tree-add-btn"
        disabled={readOnly}
        aria-label={`${node.path} klasörüne yeni not ekle`}
        title={readOnly ? 'Çevrimdışı salt okunur modda kapalı' : `${node.path} içine not ekle`}
        onclick={() => onCreateNote(node.path)}
      >
        <ServiceIcon name="plus" size={15} />
      </button>
    </div>

    {#if !isCollapsed}
      <div class="tree-folder__children">
        {#each node.children as child (child.path)}
          {@render renderFolder(child, depth + 1)}
        {/each}
        {#each node.notes as note (note.id)}
          <button
            type="button"
            class="tree-note {note.id === activeNoteId ? 'tree-note--active' : ''}"
            style:--depth={depth + 1}
            onclick={() => onSelectNote(note.id)}
          >
            <ServiceIcon name="file-text" size={15} />
            <span class="tree-note__title">{note.title}</span>
            {#if note.pinned}
              <span class="tree-pin" aria-label="Sabitlenmiş">
                <ServiceIcon name="pin" size={13} />
              </span>
            {/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>
{/snippet}

<aside class="explorer" aria-label="Bilgi kasası gezgini">
  <div class="explorer__head">
    <div class="explorer__actions">
      <button
        type="button"
        class="exp-btn exp-btn--primary"
        disabled={readOnly}
        title={readOnly ? 'Çevrimdışı salt okunur modda kapalı' : 'Yeni not oluştur'}
        onclick={() => onCreateNote(null)}
      >
        <ServiceIcon name="plus" size={15} />
        <span>Not</span>
      </button>

      <button
        type="button"
        class="exp-btn"
        disabled={readOnly}
        title={readOnly ? 'Çevrimdışı salt okunur modda kapalı' : 'Yeni klasör oluştur'}
        onclick={() => {
          addingFolder = !addingFolder;
          folderError = null;
        }}
      >
        <ServiceIcon name="folder-archive" size={15} />
        <span>Klasör</span>
      </button>
    </div>

    {#if onCollapse}
      <button
        type="button"
        class="exp-icon-btn"
        aria-label="Gezgini gizle"
        title="Gezgini gizle"
        onclick={onCollapse}
      >
        <ServiceIcon name="panel-left-close" size={16} />
      </button>
    {/if}
  </div>

  {#if addingFolder}
    <form class="new-folder-form" onsubmit={submitNewFolder}>
      <label class="exp-label" for="vault-new-folder">Yeni klasör yolu</label>
      <div class="new-folder-row">
        <input
          id="vault-new-folder"
          type="text"
          class="exp-input"
          placeholder="Ör. Altyapı/Ağ"
          disabled={readOnly}
          bind:value={newFolderInput}
        />
        <button type="submit" class="exp-btn exp-btn--primary" disabled={readOnly}>
          Ekle
        </button>
      </div>
      {#if folderError}
        <p class="exp-error" role="alert">{folderError}</p>
      {/if}
    </form>
  {/if}

  <div class="explorer__search">
    <label class="exp-label" for="vault-filter-input">Kasada filtrele</label>
    <input
      id="vault-filter-input"
      type="search"
      class="exp-input"
      placeholder="Başlık, klasör veya #etiket..."
      bind:value={filterQuery}
    />
  </div>

  <div class="explorer__tabs" role="tablist" aria-label="Gezgin görünümü">
    <button
      type="button"
      role="tab"
      aria-selected={activeTab === 'folders'}
      class="exp-tab {activeTab === 'folders' ? 'exp-tab--active' : ''}"
      onclick={() => (activeTab = 'folders')}
    >
      Klasörler
    </button>
    <button
      type="button"
      role="tab"
      aria-selected={activeTab === 'tags'}
      class="exp-tab {activeTab === 'tags' ? 'exp-tab--active' : ''}"
      onclick={() => (activeTab = 'tags')}
    >
      Etiketler
    </button>
    <button
      type="button"
      role="tab"
      aria-selected={activeTab === 'pinned'}
      class="exp-tab {activeTab === 'pinned' ? 'exp-tab--active' : ''}"
      onclick={() => (activeTab = 'pinned')}
    >
      Sabitler
    </button>
  </div>

  <div class="explorer__body">
    {#if activeTab === 'folders'}
      {#if folderTree.folders.length === 0 && folderTree.rootNotes.length === 0}
        <p class="exp-empty">Eşleşen not bulunamadı.</p>
      {:else}
        {#each folderTree.folders as folder (folder.path)}
          {@render renderFolder(folder, 0)}
        {/each}

        {#if folderTree.rootNotes.length > 0}
          <div class="root-group">
            <p class="root-group__label">Kök dizin</p>
            {#each folderTree.rootNotes as note (note.id)}
              <button
                type="button"
                class="tree-note {note.id === activeNoteId ? 'tree-note--active' : ''}"
                style:--depth={0}
                onclick={() => onSelectNote(note.id)}
              >
                <ServiceIcon name="file-text" size={15} />
                <span class="tree-note__title">{note.title}</span>
                {#if note.pinned}
                  <span class="tree-pin" aria-label="Sabitlenmiş">
                    <ServiceIcon name="pin" size={13} />
                  </span>
                {/if}
              </button>
            {/each}
          </div>
        {/if}
      {/if}
    {:else if activeTab === 'tags'}
      {#if tagCounts.length === 0}
        <p class="exp-empty">Etiketli not bulunmuyor.</p>
      {:else}
        <div class="tag-cloud">
          <button
            type="button"
            class="tag-pill {selectedTag === null ? 'tag-pill--active' : ''}"
            onclick={() => (selectedTag = null)}
          >
            Tümü ({filteredNotes.length})
          </button>
          {#each tagCounts as [tag, count] (tag)}
            <button
              type="button"
              class="tag-pill {selectedTag === tag ? 'tag-pill--active' : ''}"
              onclick={() => (selectedTag = selectedTag === tag ? null : tag)}
            >
              #{tag} ({count})
            </button>
          {/each}
        </div>
        <div class="tag-notes">
          {#each tagFilteredNotes as note (note.id)}
            <button
              type="button"
              class="tree-note {note.id === activeNoteId ? 'tree-note--active' : ''}"
              style:--depth={0}
              onclick={() => onSelectNote(note.id)}
            >
              <ServiceIcon name="file-text" size={15} />
              <span class="tree-note__title">{note.title}</span>
            </button>
          {/each}
        </div>
      {/if}
    {:else}
      {#if pinnedNotes.length === 0}
        <p class="exp-empty">Sabitlenmiş not yok.</p>
      {:else}
        {#each pinnedNotes as note (note.id)}
          <button
            type="button"
            class="tree-note {note.id === activeNoteId ? 'tree-note--active' : ''}"
            style:--depth={0}
            onclick={() => onSelectNote(note.id)}
          >
            <ServiceIcon name="pin" size={14} />
            <span class="tree-note__title">{note.title}</span>
          </button>
        {/each}
      {/if}
    {/if}
  </div>

  <div class="explorer__footer">
    <button
      type="button"
      class="graph-trigger {graphActive ? 'graph-trigger--active' : ''}"
      onclick={onOpenFullGraph}
    >
      <ServiceIcon name="compass" size={16} />
      <span>Tüm Kasa Grafı</span>
    </button>
  </div>
</aside>

<style>
  .explorer {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background-color: var(--surface);
    border-right: 1px solid var(--line);
  }

  .explorer__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
    padding: var(--s-3);
    border-bottom: 1px solid var(--line);
  }

  .explorer__actions {
    display: inline-flex;
    align-items: center;
    gap: var(--s-1);
    min-width: 0;
  }

  .exp-btn {
    min-height: var(--btn-h);
    padding: 0 var(--s-3);
    display: inline-flex;
    align-items: center;
    gap: var(--s-1);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--card);
    color: var(--ink);
    font-size: var(--t-small);
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
  }

  .exp-btn--primary {
    background-color: var(--action);
    border-color: var(--action);
    color: var(--action-ink);
  }

  .exp-btn:disabled {
    opacity: 0.48;
    cursor: not-allowed;
  }

  .exp-icon-btn {
    min-width: var(--btn-h);
    min-height: var(--btn-h);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--r-sm);
    border: 1px solid transparent;
    background-color: transparent;
    color: var(--muted);
    cursor: pointer;
    flex-shrink: 0;
  }

  .exp-icon-btn:hover {
    background-color: var(--hover-bg);
    color: var(--ink);
    border-color: var(--line);
  }

  .new-folder-form {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    padding: var(--s-3);
    border-bottom: 1px solid var(--line);
    background-color: var(--card);
  }

  .new-folder-row {
    display: flex;
    gap: var(--s-2);
  }

  .explorer__search {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    padding: var(--s-3);
    border-bottom: 1px solid var(--line);
  }

  .exp-label {
    font-size: var(--t-label);
    font-weight: 500;
    color: var(--muted);
  }

  .exp-input {
    width: 100%;
    min-height: var(--btn-h);
    padding: var(--s-2) var(--s-3);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--card);
    color: var(--ink);
    font-size: var(--t-small);
    min-width: 0;
  }

  .exp-error {
    font-size: var(--t-label);
    color: var(--status-danger-ink);
  }

  .explorer__tabs {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    border-bottom: 1px solid var(--line);
  }

  .exp-tab {
    min-height: var(--btn-h);
    padding: 0 var(--s-1);
    border: none;
    border-bottom: 2px solid transparent;
    background-color: transparent;
    color: var(--muted);
    font-size: var(--t-label);
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
  }

  .exp-tab--active {
    color: var(--ink);
    border-bottom-color: var(--action);
    background-color: var(--hover-bg);
  }

  .explorer__body {
    flex: 1;
    overflow-y: auto;
    padding: var(--s-2);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .exp-empty {
    padding: var(--s-3);
    font-size: var(--t-small);
    color: var(--muted);
  }

  .tree-folder {
    display: flex;
    flex-direction: column;
  }

  .tree-folder__row {
    display: flex;
    align-items: center;
    padding-left: calc(var(--depth, 0) * 12px);
  }

  .tree-folder__toggle {
    flex: 1;
    min-width: 0;
    min-height: var(--row-h, 44px);
    display: flex;
    align-items: center;
    gap: var(--s-1);
    padding: 0 var(--s-2);
    border: none;
    border-radius: var(--r-sm);
    background-color: transparent;
    color: var(--ink);
    font-size: var(--t-small);
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }

  .tree-folder__toggle:hover {
    background-color: var(--hover-bg);
  }

  .tree-chevron {
    display: inline-flex;
    color: var(--muted);
    flex-shrink: 0;
    transition: transform var(--m-in) var(--ease);
  }

  .tree-chevron--open {
    transform: rotate(90deg);
  }

  .tree-folder__name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tree-count {
    font-size: var(--t-label);
    color: var(--muted);
    flex-shrink: 0;
  }

  .tree-add-btn {
    width: var(--btn-h);
    height: var(--btn-h);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: none;
    border-radius: var(--r-sm);
    background-color: transparent;
    color: var(--muted);
    cursor: pointer;
    flex-shrink: 0;
  }

  .tree-add-btn:hover:not(:disabled) {
    background-color: var(--hover-bg);
    color: var(--ink);
  }

  .tree-add-btn:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }

  .tree-folder__children {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .tree-note {
    width: 100%;
    min-height: var(--row-h, 44px);
    display: flex;
    align-items: center;
    gap: var(--s-2);
    padding: 0 var(--s-2);
    padding-left: calc(var(--s-2) + var(--depth, 0) * 12px);
    border: 1px solid transparent;
    border-radius: var(--r-sm);
    background-color: transparent;
    color: var(--muted);
    font-size: var(--t-small);
    text-align: left;
    cursor: pointer;
    min-width: 0;
  }

  .tree-note:hover {
    background-color: var(--hover-bg);
    color: var(--ink);
  }

  .tree-note--active {
    background-color: var(--action-soft);
    border-color: color-mix(in oklab, var(--action) 40%, transparent);
    color: var(--ink);
    font-weight: 500;
  }

  .tree-note__title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tree-pin {
    display: inline-flex;
    color: var(--action);
    flex-shrink: 0;
  }

  .root-group {
    margin-top: var(--s-2);
    padding-top: var(--s-2);
    border-top: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .root-group__label {
    font-size: var(--t-label);
    font-weight: 600;
    color: var(--muted);
    padding: var(--s-1) var(--s-2);
  }

  .tag-cloud {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s-1);
    padding: var(--s-1) 0 var(--s-2);
    border-bottom: 1px solid var(--line);
    margin-bottom: var(--s-2);
  }

  .tag-pill {
    min-height: var(--btn-h);
    padding: 0 var(--s-2);
    border-radius: var(--r-sm);
    border: 1px solid var(--line);
    background-color: var(--card);
    color: var(--muted);
    font-size: var(--t-label);
    cursor: pointer;
  }

  .tag-pill--active {
    background-color: var(--action-soft);
    border-color: var(--action);
    color: var(--ink);
  }

  .tag-notes {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .explorer__footer {
    padding: var(--s-3);
    border-top: 1px solid var(--line);
  }

  .graph-trigger {
    width: 100%;
    min-height: var(--btn-h);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--s-2);
    padding: 0 var(--s-3);
    border-radius: var(--r-md);
    border: 1px solid var(--line-strong);
    background-color: var(--card);
    color: var(--ink);
    font-size: var(--t-small);
    font-weight: 500;
    cursor: pointer;
  }

  .graph-trigger:hover {
    background-color: var(--hover-bg);
    border-color: var(--action);
  }

  .graph-trigger--active {
    background-color: var(--action-soft);
    border-color: var(--action);
  }

  @media (prefers-reduced-motion: reduce) {
    .tree-chevron {
      transition: none;
    }
  }
</style>
