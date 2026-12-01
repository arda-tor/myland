<script lang="ts">
  import { Badge, Button, Card, EmptyState, Input, PageHeader, Textarea } from '@myland/ui';
  import type { MyLandAppStore } from '../lib/state/appStore.svelte.js';
  import { formatDateTime } from '../lib/utils/dates.js';
  import { renderSafeMarkdown } from '../lib/utils/markdown.js';

  interface Props {
    store: MyLandAppStore;
  }

  let { store }: Props = $props();

  let searchTerm = $state('');
  let activeTag = $state<string | null>(null);
  let editorMode = $state<'edit' | 'preview'>('edit');

  let draftTitle = $state('');
  let draftContent = $state('');
  let draftTagsText = $state('');
  let loadedNoteId = $state<string | null>(null);

  const allTags = $derived.by(() => {
    const set = new Set<string>();
    for (const note of store.notes) {
      for (const tag of note.tags) {
        set.add(tag);
      }
    }
    return Array.from(set).sort((a, b) => a.localeCompare(b, 'tr'));
  });

  const filteredNotes = $derived(
    store.notes.filter((note) => {
      if (activeTag && !note.tags.includes(activeTag)) return false;
      const term = searchTerm.trim().toLocaleLowerCase('tr-TR');
      if (!term) return true;
      const hay = `${note.title} ${note.content_markdown} ${note.tags.join(' ')}`.toLocaleLowerCase(
        'tr-TR'
      );
      return hay.includes(term);
    })
  );

  const selectedNote = $derived(
    store.notes.find((n) => n.id === store.selectedNoteId) ?? filteredNotes[0] ?? null
  );

  $effect(() => {
    if (selectedNote && selectedNote.id !== loadedNoteId) {
      loadedNoteId = selectedNote.id;
      draftTitle = selectedNote.title;
      draftContent = selectedNote.content_markdown;
      draftTagsText = selectedNote.tags.join(', ');
    } else if (!selectedNote) {
      loadedNoteId = null;
      draftTitle = '';
      draftContent = '';
      draftTagsText = '';
    }
  });

  async function handleCreateNote(): Promise<void> {
    const created = await store.createNote({
      title: 'Yeni not',
      content_markdown: '# Başlık\n\nNot içeriğini buraya yazın.',
      tags: activeTag ? [activeTag] : [],
      pinned: false,
    });
    if (created) {
      loadedNoteId = created.id;
      draftTitle = created.title;
      draftContent = created.content_markdown;
      draftTagsText = created.tags.join(', ');
      editorMode = 'edit';
    }
  }

  async function handleSaveNote(): Promise<void> {
    if (!selectedNote) return;
    const tags = draftTagsText
      .split(',')
      .map((t) => t.trim())
      .filter(Boolean);
    await store.updateNote(selectedNote.id, {
      title: draftTitle.trim() || selectedNote.title,
      content_markdown: draftContent,
      tags,
    });
  }

  async function handleTogglePin(): Promise<void> {
    if (!selectedNote) return;
    await store.updateNote(selectedNote.id, { pinned: !selectedNote.pinned });
  }

  async function handleDeleteNote(): Promise<void> {
    if (!selectedNote) return;
    await store.deleteNote(selectedNote.id);
  }
</script>

<PageHeader
  eyebrow="Bilgi ve Arşiv"
  title="Notlar ve bilgi kasası"
  subtitle="Markdown notlarınızı etiketleyin, sabitleyin ve çevrimdışı modda anında arayın."
>
  {#snippet actions()}
    <Button
      variant="primary"
      disabled={store.isOfflineReadOnly}
      title={store.isOfflineReadOnly ? 'Çevrimdışı salt okunur modda kapalı' : 'Yeni not oluştur'}
      onclick={handleCreateNote}
    >
      Yeni not
    </Button>
  {/snippet}
</PageHeader>

<div class="notes-layout">
  <Card title="Notlar" subtitle={`${filteredNotes.length} not listeleniyor`}>
    <div class="stack-md">
      <Input
        label="Notlarda ara"
        placeholder="Başlık, içerik veya etiket..."
        bind:value={searchTerm}
      />

      {#if allTags.length > 0}
        <div class="tag-strip" role="group" aria-label="Etiket filtreleri">
          <button
            type="button"
            class="tag-btn {activeTag === null ? 'tag-btn--active' : ''}"
            onclick={() => (activeTag = null)}
          >
            Tümü
          </button>
          {#each allTags as tag (tag)}
            <button
              type="button"
              class="tag-btn {activeTag === tag ? 'tag-btn--active' : ''}"
              onclick={() => (activeTag = activeTag === tag ? null : tag)}
            >
              #{tag}
            </button>
          {/each}
        </div>
      {/if}

      {#if filteredNotes.length === 0}
        <EmptyState
          title="Eşleşen not bulunamadı"
          description="Arama metnini değiştirebilir veya yeni bir not oluşturabilirsiniz."
        />
      {:else}
        <ul class="note-list">
          {#each filteredNotes as note (note.id)}
            {@const isSelected = selectedNote?.id === note.id}
            <li>
              <button
                type="button"
                class="note-item {isSelected ? 'note-item--active' : ''}"
                onclick={() => {
                  store.selectedNoteId = note.id;
                }}
              >
                <span class="note-item__head">
                  <span class="note-item__title">{note.title}</span>
                  {#if note.pinned}
                    <Badge tone="accent" label="Sabit" />
                  {/if}
                </span>
                <span class="note-item__meta">
                  {formatDateTime(note.updated_at)}
                  {#if note.tags.length > 0}
                    · {note.tags.join(', ')}
                  {/if}
                </span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  </Card>

  <Card title={selectedNote ? selectedNote.title : 'Not düzenleyici'}>
    {#snippet headerActions()}
      {#if selectedNote}
        <div class="row-inline">
          <Button
            variant="secondary"
            onclick={() => (editorMode = editorMode === 'edit' ? 'preview' : 'edit')}
          >
            {editorMode === 'edit' ? 'Önizleme' : 'Düzenle'}
          </Button>
          <Button
            variant="secondary"
            disabled={store.isOfflineReadOnly}
            onclick={handleTogglePin}
          >
            {selectedNote.pinned ? 'Sabitlemeyi kaldır' : 'Sabitle'}
          </Button>
        </div>
      {/if}
    {/snippet}

    {#if !selectedNote}
      <EmptyState
        title="Seçili not yok"
        description="Soldaki listeden bir not seçin veya yeni bir not oluşturun."
      />
    {:else if editorMode === 'preview'}
      <div class="stack-md">
        {#if selectedNote.tags.length > 0}
          <div class="row-inline">
            {#each selectedNote.tags as tag (tag)}
              <Badge tone="neutral" label={`#${tag}`} />
            {/each}
          </div>
        {/if}
        <div class="markdown-preview">
          {@html renderSafeMarkdown(draftContent)}
        </div>
      </div>
    {:else}
      <div class="stack-md">
        <Input
          label="Başlık"
          disabled={store.isOfflineReadOnly}
          bind:value={draftTitle}
        />
        <Input
          label="Etiketler (virgülle ayırın)"
          placeholder="sunucu, altyapı, ev"
          disabled={store.isOfflineReadOnly}
          bind:value={draftTagsText}
        />
        <Textarea
          label="Markdown içeriği"
          rows={12}
          disabled={store.isOfflineReadOnly}
          bind:value={draftContent}
        />
        <div class="row-between">
          <Button
            variant="secondary"
            disabled={store.isOfflineReadOnly}
            onclick={handleDeleteNote}
          >
            Notu sil
          </Button>
          <Button
            variant="primary"
            disabled={store.isOfflineReadOnly}
            onclick={handleSaveNote}
          >
            Değişiklikleri kaydet
          </Button>
        </div>
      </div>
    {/if}
  </Card>
</div>

<style>
  .notes-layout {
    display: grid;
    grid-template-columns: minmax(280px, 360px) minmax(0, 1fr);
    gap: var(--s-5);
    align-items: start;
  }

  .tag-strip {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s-2);
  }

  .tag-btn {
    min-height: var(--btn-h);
    padding: 0 var(--s-3);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--muted);
    font-size: var(--t-label);
    font-weight: 500;
    cursor: pointer;
  }

  .tag-btn--active {
    background-color: var(--action-soft);
    color: var(--action-soft-ink);
    border-color: var(--action);
  }

  .note-list {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    margin: 0;
    padding: 0;
  }

  .note-item {
    width: 100%;
    min-height: var(--btn-h);
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    padding: var(--s-3);
    border-radius: var(--r-md);
    border: 1px solid var(--line);
    background-color: var(--surface);
    color: var(--ink);
    text-align: left;
    cursor: pointer;
  }

  .note-item--active {
    border-color: var(--action);
    background-color: var(--action-soft);
  }

  .note-item__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
  }

  .note-item__title {
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
  }

  .note-item__meta {
    font-size: var(--t-label);
    color: var(--muted);
  }

  .markdown-preview {
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
    font-size: var(--t-body);
    line-height: var(--lh-body);
    color: var(--ink);
  }

  .markdown-preview :global(h2),
  .markdown-preview :global(h3),
  .markdown-preview :global(h4) {
    color: var(--ink);
    font-weight: 600;
    margin-top: var(--s-2);
  }

  .markdown-preview :global(ul) {
    padding-left: var(--s-5);
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
  }

  .markdown-preview :global(code) {
    font-family: var(--font-mono);
    font-size: var(--t-small);
    padding: 2px var(--s-1);
    border-radius: var(--r-sm);
    background-color: var(--surface);
    border: 1px solid var(--line);
  }

  @media (max-width: 960px) {
    .notes-layout {
      grid-template-columns: 1fr;
    }
  }
</style>
