<script lang="ts">
  import { tick } from 'svelte';
  import type { Note } from '../../lib/api/client.js';
  import type { SaveStatus } from '../../lib/notes/autosave.js';
  import { updateTextWithLineEndings } from '../../lib/notes/blocks.js';
  import type { NoteDraft } from '../../lib/notes/draft.js';
  import { UNTITLED_NOTE_TITLE } from '../../lib/notes/noteText.js';
  import DocumentHeader from './DocumentHeader.svelte';
  import LiveDocument from './LiveDocument.svelte';
  import NoteMetaRow from './NoteMetaRow.svelte';

  interface Props {
    note: Note;
    draft: NoteDraft;
    folders: string[];
    existingTitles: ReadonlySet<string>;
    sourceMode: boolean;
    readOnly: boolean;
    busy: boolean;
    narrow: boolean;
    listHidden: boolean;
    status: SaveStatus;
    saveError?: string;
    onSource: () => void;
    onToggleList: () => void;
    onPin: () => void;
    onInfo: () => void;
    onDelete: () => void;
    onRetry: () => void;
    onChange: (patch: Partial<NoteDraft>) => void;
    onChecklist: (line: number) => void;
    onWikiLink: (title: string) => void;
  }

  let { note, draft, folders, existingTitles, sourceMode, readOnly, busy, narrow, listHidden, status,
    saveError, onSource, onToggleList, onPin, onInfo, onDelete, onRetry, onChange, onChecklist, onWikiLink }: Props = $props();

  let title = $state<HTMLTextAreaElement>();
  let sourceField = $state<HTMLTextAreaElement>();
  let live = $state<LiveDocument>();
  let header: DocumentHeader;
  let metadata: NoteMetaRow;
  let scrolled = $state(false);
  const showSource = $derived(sourceMode && !readOnly && !busy);

  export function focusTitle() { title?.focus(); }
  export function focusListToggle() { header?.focusListToggle(); }

  function changeTitle(event: Event) {
    const field = event.currentTarget as HTMLTextAreaElement;
    const value = field.value.replace(/[\r\n]+/g, ' ');
    if (value !== field.value) field.value = value;
    onChange({ title: value });
  }

  function enterBody(event: KeyboardEvent) {
    if (event.key !== 'Enter' || event.isComposing) return;
    event.preventDefault();
    if (showSource) sourceField?.focus();
    else live?.focusFirst();
  }

  async function toggleSource() {
    onSource();
    await tick();
    if (sourceField) sourceField.focus();
    else title?.focus();
  }
</script>

<svelte:window onscroll={() => { if (narrow) scrolled = window.scrollY > 0; }} />

<section class="canvas" aria-label="Not tuvali" onscroll={(event) => {
  if (!narrow) scrolled = event.currentTarget.scrollTop > 0;
}}>
  <DocumentHeader bind:this={header} folder={draft.folder} {folders} {status} {saveError} {readOnly} {busy}
    pinned={note.pinned} {narrow} {listHidden} sourceMode={showSource} {scrolled} {onToggleList}
    onFolderChange={(folder) => onChange({ folder })} onTags={() => void metadata.focusTags()}
    onSource={() => void toggleSource()} {onPin} {onInfo} {onDelete} {onRetry} />

  <article class="page" aria-label={draft.title.trim() || UNTITLED_NOTE_TITLE}>
    {#if readOnly}
      <h1 class="title">{draft.title.trim() || UNTITLED_NOTE_TITLE}</h1>
    {:else}
      <div class="title-sizing">
        <span class="title title-mirror" aria-hidden="true">{draft.title || UNTITLED_NOTE_TITLE}{' '}</span>
        <textarea bind:this={title} class="title" rows="1" maxlength="200" aria-label="Not başlığı"
          disabled={busy} placeholder={UNTITLED_NOTE_TITLE} value={draft.title}
          oninput={changeTitle}
          onkeydown={enterBody}></textarea>
      </div>
    {/if}
    <NoteMetaRow bind:this={metadata} tags={draft.tags} updated={note.updated_at} readOnly={readOnly || busy}
      onChange={(tags) => onChange({ tags })} />

    <div class="body">
      {#if showSource}
        <label for="note-source">Markdown kaynağı</label>
        <textarea bind:this={sourceField} id="note-source" class="source" value={draft.content}
          oninput={(event) => onChange({ content: updateTextWithLineEndings(draft.content, event.currentTarget.value) })}></textarea>
      {:else}
        <LiveDocument bind:this={live} content={draft.content} {existingTitles}
          readOnly={readOnly || busy} onChange={(content) => onChange({ content })} {onChecklist} {onWikiLink} />
      {/if}
    </div>
  </article>
</section>

<style>
  .canvas { min-width: 0; min-height: 0; height: 100%; overflow: auto; background: var(--bg); }
  .page { width: min(720px, calc(100% - var(--s-7) * 2)); margin-inline: auto; padding-block: var(--s-7) var(--s-8); }
  .title-sizing { display: grid; min-width: 0; }
  .title {
    grid-area: 1 / 1; display: block; min-width: 0; width: 100%; min-height: var(--row-h);
    margin: 0; padding: 0; border: 0; border-radius: var(--r-sm); resize: none; overflow: hidden;
    background: transparent; color: var(--ink); font-family: var(--font-display);
    font-size: var(--t-display); font-weight: 700; line-height: 1.15; letter-spacing: -0.02em;
    white-space: pre-wrap; overflow-wrap: anywhere;
  }
  .title::placeholder { color: var(--muted); opacity: 1; }
  .title-mirror { visibility: hidden; }
  .body { margin-top: var(--s-6); min-width: 0; }
  label { display: block; margin-bottom: var(--s-2); color: var(--muted); font-size: var(--t-label); }
  .source { width: 100%; min-height: max(15rem, 55dvh); resize: vertical; color: var(--ink); border: 0;
    border-radius: var(--r-md); padding: var(--s-3); background: var(--surface); font-family: var(--font-mono);
    font-size: var(--t-body); line-height: 1.7; }
  @media (max-width: 900px) {
    .canvas { height: auto; overflow: visible; }
    .page { width: min(720px, calc(100% - var(--s-6) * 2)); padding-block-start: var(--s-6); }
  }
</style>
