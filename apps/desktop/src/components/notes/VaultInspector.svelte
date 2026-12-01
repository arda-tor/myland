<script lang="ts">
  import { Badge, Button } from '@myland/ui';
  import type { Note } from '../../lib/api/index.js';
  import {
    computeBacklinks,
    computeOutgoingLinks,
    extractOutline,
  } from '../../lib/utils/vault.js';
  import KnowledgeGraph from './KnowledgeGraph.svelte';

  interface Props {
    notes: readonly Note[];
    activeNote: Note | null;
    draftMarkdown: string;
    readOnly: boolean;
    onSelectNote: (noteId: string) => void;
    onCreateMissingNote: (title: string) => void;
    onSelectHeading: (slug: string) => void;
    onOpenFullGraph: () => void;
  }

  let {
    notes,
    activeNote,
    draftMarkdown,
    readOnly,
    onSelectNote,
    onCreateMissingNote,
    onSelectHeading,
    onOpenFullGraph,
  }: Props = $props();

  const outline = $derived(extractOutline(draftMarkdown));
  const backlinks = $derived(computeBacklinks(notes, activeNote));
  const outgoing = $derived.by(() => {
    if (!activeNote) return [];
    return computeOutgoingLinks(notes, {
      ...activeNote,
      content_markdown: draftMarkdown,
    });
  });
</script>

<aside class="inspector" aria-label="Not bağlantı ve içindekiler inceleyicisi">
  <section class="insp-section">
    <div class="insp-section__head">
      <h3 class="insp-title">Yerel graf</h3>
      <Button variant="secondary" class="insp-sm-btn" onclick={onOpenFullGraph}>
        Tam Grafı Aç
      </Button>
    </div>

    <KnowledgeGraph
      {notes}
      activeNoteId={activeNote?.id ?? null}
      mode="mini"
      {readOnly}
      {onSelectNote}
      {onCreateMissingNote}
    />
  </section>

  <section class="insp-section">
    <div class="insp-section__head">
      <h3 class="insp-title">İçindekiler</h3>
      <span class="text-label tabular">{outline.length}</span>
    </div>

    {#if outline.length === 0}
      <p class="insp-empty">Başlık (`#`, `##`, `###`) eklendiğinde burada listelenir.</p>
    {:else}
      <ul class="insp-list">
        {#each outline as heading (heading.slug)}
          <li>
            <button
              type="button"
              class="outline-btn outline-btn--l{heading.level}"
              onclick={() => onSelectHeading(heading.slug)}
            >
              {heading.text}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="insp-section">
    <div class="insp-section__head">
      <h3 class="insp-title">Geri bağlantılar</h3>
      <Badge tone={backlinks.length > 0 ? 'accent' : 'neutral'} label={`${backlinks.length}`} />
    </div>

    {#if backlinks.length === 0}
      <p class="insp-empty">Bu nota bağlantı veren başka bir not yok.</p>
    {:else}
      <ul class="insp-list">
        {#each backlinks as entry (entry.note.id)}
          <li>
            <button
              type="button"
              class="link-card"
              onclick={() => onSelectNote(entry.note.id)}
            >
              <span class="link-card__title">{entry.note.title}</span>
              <span class="link-card__snippet">{entry.snippet}</span>
              <span class="link-card__meta tabular">
                {entry.note.folder ?? 'Kök dizin'} · Satır {entry.lineNumber}
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="insp-section">
    <div class="insp-section__head">
      <h3 class="insp-title">Giden bağlantılar</h3>
      <span class="text-label tabular">{outgoing.length}</span>
    </div>

    {#if outgoing.length === 0}
      <p class="insp-empty">Not içinde `[[Not Adı]]` bağlantısı yok.</p>
    {:else}
      <ul class="insp-list">
        {#each outgoing as link (link.target)}
          <li>
            {#if link.resolvedNote}
              <button
                type="button"
                class="out-btn"
                onclick={() => onSelectNote(link.resolvedNote!.id)}
              >
                <span class="out-btn__title">{link.target}</span>
                <Badge tone="success" label="Mevcut" />
              </button>
            {:else}
              <button
                type="button"
                class="out-btn out-btn--missing"
                disabled={readOnly}
                title={readOnly
                  ? 'Çevrimdışı salt okunur modda yeni not oluşturulamaz'
                  : `"${link.target}" başlığıyla yeni not oluştur`}
                onclick={() => onCreateMissingNote(link.target)}
              >
                <span class="out-btn__title">{link.target}</span>
                <Badge tone="warning" label="Eksik" />
              </button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</aside>

<style>
  .inspector {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow-y: auto;
    min-width: 0;
    background-color: var(--surface);
    border-left: 1px solid var(--line);
  }

  .insp-section {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    padding: var(--s-4);
    border-bottom: 1px solid var(--line);
  }

  .insp-section:last-child {
    border-bottom: none;
  }

  .insp-section__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
  }

  .insp-section__head :global(.insp-sm-btn) {
    padding: 0 var(--s-3);
    font-size: var(--t-label);
  }

  .insp-title {
    font-size: var(--t-small);
    font-weight: 600;
    color: var(--ink);
  }

  .insp-empty {
    font-size: var(--t-label);
    color: var(--muted);
    line-height: 1.45;
  }

  .insp-list {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    margin: 0;
    padding: 0;
  }

  .outline-btn {
    width: 100%;
    min-height: var(--row-h, 44px);
    padding: var(--s-1) var(--s-2);
    border: none;
    border-radius: var(--r-sm);
    background-color: transparent;
    color: var(--muted);
    font-size: var(--t-small);
    text-align: left;
    cursor: pointer;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .outline-btn:hover {
    background-color: var(--hover-bg);
    color: var(--ink);
  }

  .outline-btn--l1 {
    font-weight: 600;
    color: var(--ink);
  }

  .outline-btn--l2 {
    padding-left: var(--s-4);
  }

  .outline-btn--l3 {
    padding-left: var(--s-5);
    font-size: var(--t-label);
  }

  .link-card {
    width: 100%;
    min-height: var(--btn-h);
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: var(--s-2);
    border: 1px solid var(--line);
    border-radius: var(--r-sm);
    background-color: var(--card);
    color: var(--ink);
    text-align: left;
    cursor: pointer;
  }

  .link-card:hover {
    border-color: var(--action);
    background-color: var(--hover-bg);
  }

  .link-card__title {
    font-size: var(--t-small);
    font-weight: 500;
    color: var(--ink);
  }

  .link-card__snippet {
    font-size: var(--t-label);
    color: var(--muted);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .link-card__meta {
    font-size: var(--t-label);
    color: var(--muted);
  }

  .out-btn {
    width: 100%;
    min-height: var(--row-h, 44px);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
    padding: 0 var(--s-2);
    border: 1px solid var(--line);
    border-radius: var(--r-sm);
    background-color: var(--card);
    color: var(--ink);
    font-size: var(--t-small);
    text-align: left;
    cursor: pointer;
  }

  .out-btn:hover:not(:disabled) {
    border-color: var(--action);
    background-color: var(--hover-bg);
  }

  .out-btn--missing {
    border-style: dashed;
  }

  .out-btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  .out-btn__title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
