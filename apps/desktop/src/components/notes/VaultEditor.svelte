<script lang="ts">
  import { Button, EmptyState } from '@myland/ui';
  import ServiceIcon from '../../lib/components/ServiceIcon.svelte';
  import type { Note } from '../../lib/api/index.js';
  import { formatDateTime } from '../../lib/utils/dates.js';
  import { renderSafeMarkdown } from '../../lib/utils/markdown.js';
  import {
    computeNoteStats,
    toggleMarkdownChecklistLine,
    validateFolderPath,
  } from '../../lib/utils/vault.js';

  export type EditorViewMode = 'write' | 'split' | 'read';

  interface Props {
    notes: readonly Note[];
    openTabNotes: readonly Note[];
    activeNote: Note | null;
    allFolderPaths: readonly string[];
    draftTitle: string;
    draftContent: string;
    draftFolder: string;
    draftTags: string[];
    isDirty: boolean;
    readOnly: boolean;
    showShortcutHints: boolean;
    explorerOpen: boolean;
    inspectorOpen: boolean;
    graphMode: boolean;
    backlinksCount: number;
    outgoingCount: number;
    scrollToSlug: string | null;
    onDraftChange: (patch: {
      title?: string;
      content?: string;
      folder?: string;
      tags?: string[];
    }) => void;
    onSwitchTab: (noteId: string) => void;
    onCloseTab: (noteId: string) => void;
    onSave: () => void;
    onTogglePin: () => void;
    onDelete: () => void;
    onCreateNote: () => void;
    onToggleExplorer: () => void;
    onToggleInspector: () => void;
    onToggleGraph: () => void;
    onWikiLinkClick: (target: string, resolved: boolean) => void;
    onChecklistToggle: (updatedMarkdown: string) => void;
  }

  let {
    notes,
    openTabNotes,
    activeNote,
    allFolderPaths,
    draftTitle,
    draftContent,
    draftFolder,
    draftTags,
    isDirty,
    readOnly,
    showShortcutHints,
    explorerOpen,
    inspectorOpen,
    graphMode,
    backlinksCount,
    outgoingCount,
    scrollToSlug,
    onDraftChange,
    onSwitchTab,
    onCloseTab,
    onSave,
    onTogglePin,
    onDelete,
    onCreateNote,
    onToggleExplorer,
    onToggleInspector,
    onToggleGraph,
    onWikiLinkClick,
    onChecklistToggle,
  }: Props = $props();

  let viewMode = $state<EditorViewMode>('split');
  let propsOpen = $state(true);
  let newTagInput = $state('');
  let textareaEl = $state<HTMLTextAreaElement | null>(null);
  let previewEl = $state<HTMLDivElement | null>(null);

  // Live [[ wiki-link autocomplete state
  let wikiQuery = $state<string | null>(null);
  let wikiTriggerStart = $state<number>(0);
  let wikiActiveIndex = $state<number>(0);
  let wikiPopoverTop = $state<number | null>(null);
  let wikiFlipUp = $state<boolean>(false);

  const existingTitles = $derived(
    new Set(notes.map((n) => n.title.trim().toLocaleLowerCase('tr-TR')))
  );

  const renderedHtml = $derived(
    renderSafeMarkdown(draftContent, {
      existingTitles,
      readOnly,
    })
  );

  const stats = $derived(computeNoteStats(draftContent));
  const folderError = $derived(validateFolderPath(draftFolder));

  const wikiSuggestions = $derived.by(() => {
    if (wikiQuery === null) return [];
    const term = wikiQuery.trim().toLocaleLowerCase('tr-TR');
    return notes
      .filter((n) => n.id !== activeNote?.id)
      .filter((n) => !term || n.title.toLocaleLowerCase('tr-TR').includes(term))
      .slice(0, 6);
  });

  $effect(() => {
    if (scrollToSlug && previewEl) {
      if (viewMode === 'write') {
        viewMode = 'split';
      }
      queueMicrotask(() => {
        const headingEl = previewEl?.querySelector(`#${CSS.escape(scrollToSlug)}`);
        headingEl?.scrollIntoView({ behavior: 'smooth', block: 'start' });
      });
    }
  });

  function updateWikiAutocomplete(): void {
    if (!textareaEl || readOnly) {
      wikiQuery = null;
      return;
    }
    const cursor = textareaEl.selectionStart;
    const before = draftContent.slice(0, cursor);
    const openIdx = before.lastIndexOf('[[');
    if (openIdx === -1) {
      wikiQuery = null;
      return;
    }
    const between = before.slice(openIdx + 2);
    if (between.includes(']]') || between.includes('\n')) {
      wikiQuery = null;
      return;
    }
    wikiTriggerStart = openIdx;
    wikiQuery = between;
    wikiActiveIndex = 0;

    // Position popover near caret and flip upward if opening downward would overflow viewport
    const lineIndex = before.split('\n').length - 1;
    const approxLineHeight = 26;
    const caretOffsetY = Math.max(
      24,
      lineIndex * approxLineHeight - textareaEl.scrollTop + 44
    );
    const rect = textareaEl.getBoundingClientRect();
    const popoverEstHeight = 240;
    const spaceBelow = window.innerHeight - (rect.top + caretOffsetY);
    if (spaceBelow < popoverEstHeight) {
      wikiFlipUp = true;
      wikiPopoverTop = Math.max(8, caretOffsetY - popoverEstHeight);
    } else {
      wikiFlipUp = false;
      wikiPopoverTop = Math.min(Math.max(8, rect.height - 60), caretOffsetY + 20);
    }
  }

  function insertWikiSuggestion(title: string): void {
    if (!textareaEl) return;
    const cursor = textareaEl.selectionStart;
    const before = draftContent.slice(0, wikiTriggerStart);
    const after = draftContent.slice(cursor);
    const insertion = `[[${title}]]`;
    const next = `${before}${insertion}${after}`;
    onDraftChange({ content: next });
    wikiQuery = null;
    queueMicrotask(() => {
      if (textareaEl) {
        const pos = before.length + insertion.length;
        textareaEl.focus();
        textareaEl.setSelectionRange(pos, pos);
      }
    });
  }

  function handleEditorKeydown(event: KeyboardEvent): void {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
      event.preventDefault();
      if (!readOnly && !folderError) {
        onSave();
      }
      return;
    }

    if (wikiQuery !== null && wikiSuggestions.length > 0) {
      if (event.key === 'ArrowDown') {
        event.preventDefault();
        wikiActiveIndex = (wikiActiveIndex + 1) % wikiSuggestions.length;
      } else if (event.key === 'ArrowUp') {
        event.preventDefault();
        wikiActiveIndex =
          (wikiActiveIndex - 1 + wikiSuggestions.length) % wikiSuggestions.length;
      } else if (event.key === 'Enter' || event.key === 'Tab') {
        event.preventDefault();
        const chosen = wikiSuggestions[wikiActiveIndex];
        if (chosen) insertWikiSuggestion(chosen.title);
      } else if (event.key === 'Escape') {
        event.preventDefault();
        wikiQuery = null;
      }
    }
  }

  function insertSnippet(beforeToken: string, afterToken = '', fallback = ''): void {
    if (readOnly) return;
    if (!textareaEl) {
      onDraftChange({ content: `${draftContent}\n${beforeToken}${fallback}${afterToken}` });
      return;
    }
    const start = textareaEl.selectionStart;
    const end = textareaEl.selectionEnd;
    const selected = draftContent.slice(start, end) || fallback;
    const next =
      draftContent.slice(0, start) +
      beforeToken +
      selected +
      afterToken +
      draftContent.slice(end);
    onDraftChange({ content: next });
    queueMicrotask(() => {
      if (textareaEl) {
        const pos = start + beforeToken.length + selected.length;
        textareaEl.focus();
        textareaEl.setSelectionRange(pos, pos);
      }
    });
  }

  function addTag(event: SubmitEvent): void {
    event.preventDefault();
    const cleaned = newTagInput.trim().replace(/^#/, '');
    if (!cleaned || draftTags.includes(cleaned)) {
      newTagInput = '';
      return;
    }
    onDraftChange({ tags: [...draftTags, cleaned] });
    newTagInput = '';
  }

  function removeTag(tag: string): void {
    onDraftChange({ tags: draftTags.filter((t) => t !== tag) });
  }

  async function handlePreviewClick(event: MouseEvent): Promise<void> {
    const target = event.target as HTMLElement | null;
    if (!target) return;

    const wikiBtn = target.closest<HTMLElement>('[data-wikilink]');
    if (wikiBtn) {
      const linkTarget = wikiBtn.dataset.wikilink ?? '';
      const resolved = wikiBtn.dataset.resolved === 'true';
      if (linkTarget) {
        onWikiLinkClick(linkTarget, resolved);
      }
      return;
    }

    const copyBtn = target.closest<HTMLButtonElement>('[data-copy-code]');
    if (copyBtn) {
      const codeEl = copyBtn.closest('.md-codeblock')?.querySelector('pre code');
      const text = codeEl?.textContent ?? '';
      if (text && typeof navigator !== 'undefined' && navigator.clipboard) {
        try {
          await navigator.clipboard.writeText(text);
          copyBtn.textContent = 'Kopyalandı';
          setTimeout(() => {
            copyBtn.textContent = 'Kopyala';
          }, 1500);
        } catch {
          // Clipboard may be unavailable in restricted contexts
        }
      }
      return;
    }

    const checkbox = target.closest<HTMLInputElement>('[data-task-line]');
    if (checkbox && !readOnly) {
      const lineIdx = Number.parseInt(checkbox.dataset.taskLine ?? '-1', 10);
      if (!Number.isNaN(lineIdx) && lineIdx >= 0) {
        const updated = toggleMarkdownChecklistLine(draftContent, lineIdx);
        onChecklistToggle(updated);
      }
    }
  }
</script>

<div class="editor-pane">
  <div class="tabbar" role="tablist" aria-label="Açık not sekmeleri">
    {#if !explorerOpen}
      <button
        type="button"
        class="tabbar__toggle"
        aria-label="Gezgini aç"
        title="Gezgini aç"
        onclick={onToggleExplorer}
      >
        <ServiceIcon name="panel-left-open" size={16} />
      </button>
    {/if}

    <div class="tabbar__scroll">
      {#each openTabNotes as tab (tab.id)}
        {@const isActive = activeNote?.id === tab.id}
        <div class="tab-pill {isActive ? 'tab-pill--active' : ''}">
          <button
            type="button"
            role="tab"
            aria-selected={isActive}
            class="tab-pill__select"
            onclick={() => onSwitchTab(tab.id)}
          >
            {#if isActive && isDirty}
              <span class="dirty-dot" aria-label="Kaydedilmemiş değişiklik"></span>
            {/if}
            <span class="tab-pill__title">{tab.title}</span>
          </button>
          <button
            type="button"
            class="tab-pill__close"
            aria-label={`${tab.title} sekmesini kapat`}
            onclick={() => onCloseTab(tab.id)}
          >
            ×
          </button>
        </div>
      {/each}
    </div>
  </div>

  {#if !activeNote}
    <div class="editor-empty">
      <EmptyState
        title="Açık not yok"
        description="Soldaki bilgi kasası gezgininden bir not seçin veya yeni bir Markdown notu oluşturun."
      >
        {#snippet action()}
          <Button variant="primary" disabled={readOnly} onclick={onCreateNote}>
            Yeni not oluştur
          </Button>
        {/snippet}
      </EmptyState>
    </div>
  {:else}
    <div class="editor-header">
      <div class="editor-breadcrumb">
        <span class="text-label">Kasa</span>
        {#if draftFolder.trim()}
          <span class="text-label">/</span>
          <span class="editor-breadcrumb__folder">{draftFolder.trim()}</span>
        {:else}
          <span class="text-label">/ Kök dizin</span>
        {/if}
      </div>

      <div class="editor-controls">
        <div class="mode-seg" role="group" aria-label="Düzenleyici görünümü">
          <button
            type="button"
            class="mode-seg__btn {viewMode === 'write' && !graphMode ? 'mode-seg__btn--active' : ''}"
            onclick={() => {
              if (graphMode) onToggleGraph();
              viewMode = 'write';
            }}
          >
            Yaz
          </button>
          <button
            type="button"
            class="mode-seg__btn {viewMode === 'split' && !graphMode ? 'mode-seg__btn--active' : ''}"
            onclick={() => {
              if (graphMode) onToggleGraph();
              viewMode = 'split';
            }}
          >
            Bölünmüş
          </button>
          <button
            type="button"
            class="mode-seg__btn {viewMode === 'read' && !graphMode ? 'mode-seg__btn--active' : ''}"
            onclick={() => {
              if (graphMode) onToggleGraph();
              viewMode = 'read';
            }}
          >
            Oku
          </button>
        </div>

        <button
          type="button"
          class="ctrl-btn {graphMode ? 'ctrl-btn--active' : ''}"
          onclick={onToggleGraph}
        >
          Graf
        </button>

        <button
          type="button"
          class="ctrl-btn {activeNote.pinned ? 'ctrl-btn--active' : ''}"
          disabled={readOnly}
          onclick={onTogglePin}
        >
          {activeNote.pinned ? 'Sabit' : 'Sabitle'}
        </button>

        <button
          type="button"
          class="ctrl-btn ctrl-btn--primary"
          disabled={readOnly || Boolean(folderError)}
          onclick={onSave}
        >
          <span>Kaydet</span>
          {#if showShortcutHints}
            <kbd class="ctrl-kbd">Ctrl+S</kbd>
          {/if}
        </button>

        <button
          type="button"
          class="ctrl-btn"
          disabled={readOnly}
          onclick={onDelete}
        >
          Sil
        </button>

        <button
          type="button"
          class="ctrl-btn {inspectorOpen ? 'ctrl-btn--active' : ''}"
          aria-pressed={inspectorOpen}
          onclick={onToggleInspector}
        >
          İnceleyici
        </button>
      </div>
    </div>

    <div class="props-bar">
      <div class="props-bar__top">
        <div class="title-field">
          <label class="prop-label" for="vault-note-title">Not başlığı</label>
          <input
            id="vault-note-title"
            type="text"
            class="title-input"
            placeholder="Not başlığı..."
            disabled={readOnly}
            value={draftTitle}
            oninput={(e) => onDraftChange({ title: e.currentTarget.value })}
          />
        </div>

        <button
          type="button"
          class="props-toggle"
          aria-expanded={propsOpen}
          onclick={() => (propsOpen = !propsOpen)}
        >
          {propsOpen ? 'Özellikleri gizle' : 'Özellikler'}
        </button>
      </div>

      {#if propsOpen}
        <div class="props-grid">
          <div class="prop-item">
            <label class="prop-label" for="vault-note-folder">Klasör</label>
            <input
              id="vault-note-folder"
              type="text"
              list="vault-folder-options"
              class="prop-input"
              placeholder="Kök dizin (boş) veya Altyapı/Sunucu"
              disabled={readOnly}
              value={draftFolder}
              oninput={(e) => onDraftChange({ folder: e.currentTarget.value })}
            />
            <datalist id="vault-folder-options">
              {#each allFolderPaths as path (path)}
                <option value={path}></option>
              {/each}
            </datalist>
            {#if folderError}
              <span class="prop-error" role="alert">{folderError}</span>
            {/if}
          </div>

          <div class="prop-item prop-item--tags">
            <label class="prop-label" for="vault-add-tag">Etiketler</label>
            <div class="tags-editor">
              {#each draftTags as tag (tag)}
                <span class="tag-chip">
                  <span>#{tag}</span>
                  {#if !readOnly}
                    <button
                      type="button"
                      class="tag-chip__rm"
                      aria-label={`${tag} etiketini kaldır`}
                      onclick={() => removeTag(tag)}
                    >
                      ×
                    </button>
                  {/if}
                </span>
              {/each}
              {#if !readOnly}
                <form class="tag-add-form" onsubmit={addTag}>
                  <input
                    id="vault-add-tag"
                    type="text"
                    class="tag-inline-input"
                    placeholder="+ etiket"
                    bind:value={newTagInput}
                  />
                </form>
              {/if}
            </div>
          </div>

          <div class="prop-dates text-label tabular">
            <span>Oluşturma: {formatDateTime(activeNote.created_at)}</span>
            <span>Güncelleme: {formatDateTime(activeNote.updated_at)}</span>
          </div>
        </div>
      {/if}
    </div>

    {#if viewMode !== 'read'}
      <div class="md-toolbar" role="toolbar" aria-label="Markdown biçimlendirme">
        <button type="button" class="tb-btn" disabled={readOnly} onclick={() => insertSnippet('# ', '', 'Başlık')}>H1</button>
        <button type="button" class="tb-btn" disabled={readOnly} onclick={() => insertSnippet('## ', '', 'Alt başlık')}>H2</button>
        <button type="button" class="tb-btn" disabled={readOnly} onclick={() => insertSnippet('### ', '', 'Bölüm')}>H3</button>
        <button type="button" class="tb-btn" disabled={readOnly} onclick={() => insertSnippet('**', '**', 'kalın')}>Kalın</button>
        <button type="button" class="tb-btn" disabled={readOnly} onclick={() => insertSnippet('*', '*', 'italik')}>İtalik</button>
        <button type="button" class="tb-btn" disabled={readOnly} onclick={() => insertSnippet('`', '`', 'kod')}>Kod</button>
        <button type="button" class="tb-btn" disabled={readOnly} onclick={() => insertSnippet('- [ ] ', '', 'Yapılacak madde')}>Görev</button>
        <button type="button" class="tb-btn" disabled={readOnly} onclick={() => insertSnippet('[[', ']]', 'Not Başlığı')}>[[Bağlantı]]</button>
        <button type="button" class="tb-btn" disabled={readOnly} onclick={() => insertSnippet('> [!TIP] İpucu\n> ', '', 'Önemli not')}>Uyarı</button>
        <button
          type="button"
          class="tb-btn"
          disabled={readOnly}
          onclick={() => insertSnippet('\n| Sütun 1 | Sütun 2 |\n| --- | --- |\n| Değer 1 | Değer 2 |\n')}
        >
          Tablo
        </button>
      </div>
    {/if}

    <div class="workspace-body workspace-body--{viewMode}">
      {#if viewMode === 'write' || viewMode === 'split'}
        <div class="write-pane">
          <label class="editor-field-label" for="vault-markdown-editor">Markdown kaynağı</label>
          <textarea
            bind:this={textareaEl}
            id="vault-markdown-editor"
            class="md-textarea"
            disabled={readOnly}
            placeholder="Markdown yazın, bağlantı eklemek için [[ yazın..."
            value={draftContent}
            oninput={(e) => {
              onDraftChange({ content: e.currentTarget.value });
              updateWikiAutocomplete();
            }}
            onclick={updateWikiAutocomplete}
            onkeyup={(e) => {
              if (!['ArrowDown', 'ArrowUp', 'Enter', 'Escape', 'Tab'].includes(e.key)) {
                updateWikiAutocomplete();
              }
            }}
            onkeydown={handleEditorKeydown}
          ></textarea>

          {#if wikiQuery !== null && wikiSuggestions.length > 0}
            <div
              class="wiki-popover {wikiFlipUp ? 'wiki-popover--up' : ''}"
              style:top={wikiPopoverTop !== null ? `${wikiPopoverTop}px` : undefined}
              role="listbox"
              aria-label="Not bağlantısı önerileri"
            >
              {#each wikiSuggestions as item, idx (item.id)}
                <button
                  type="button"
                  role="option"
                  aria-selected={idx === wikiActiveIndex}
                  class="wiki-opt {idx === wikiActiveIndex ? 'wiki-opt--active' : ''}"
                  onclick={() => insertWikiSuggestion(item.title)}
                >
                  <span class="wiki-opt__title">{item.title}</span>
                  <span class="wiki-opt__folder">{item.folder ?? 'Kök dizin'}</span>
                </button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}

      {#if viewMode === 'read' || viewMode === 'split'}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div bind:this={previewEl} class="read-pane" onclick={handlePreviewClick}>
          <article class="md-prose">
            {@html renderedHtml}
          </article>
        </div>
      {/if}
    </div>

    <footer class="statusbar tabular">
      <div class="statusbar__group">
        <span>{stats.words} kelime</span>
        <span>·</span>
        <span>{stats.chars} karakter</span>
        <span>·</span>
        <span>{stats.readingMinutes} dk okuma</span>
      </div>
      <div class="statusbar__group">
        <span>{outgoingCount} giden · {backlinksCount} geri bağ</span>
        <span>·</span>
        <span class={isDirty ? 'status-dirty' : ''}>
          {readOnly ? 'Salt okunur' : isDirty ? 'Kaydedilmemiş değişiklik' : 'Kaydedildi'}
        </span>
      </div>
    </footer>
  {/if}
</div>

<style>
  .editor-pane {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background-color: var(--card);
  }

  .tabbar {
    display: flex;
    align-items: center;
    min-height: var(--row-h, 44px);
    background-color: var(--surface);
    border-bottom: 1px solid var(--line);
    min-width: 0;
  }

  .tabbar__toggle {
    min-width: var(--btn-h);
    min-height: var(--btn-h);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: none;
    border-right: 1px solid var(--line);
    background-color: transparent;
    color: var(--muted);
    cursor: pointer;
    flex-shrink: 0;
  }

  .tabbar__toggle:hover {
    color: var(--ink);
    background-color: var(--hover-bg);
  }

  .tabbar__scroll {
    display: flex;
    align-items: stretch;
    overflow-x: auto;
    min-width: 0;
    flex: 1;
  }

  .tab-pill {
    display: inline-flex;
    align-items: center;
    border-right: 1px solid var(--line);
    background-color: var(--surface);
    max-width: 220px;
    flex-shrink: 0;
  }

  .tab-pill--active {
    background-color: var(--card);
    box-shadow: inset 0 -2px 0 var(--action);
  }

  .tab-pill__select {
    min-height: var(--btn-h);
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    padding: 0 var(--s-2) 0 var(--s-3);
    border: none;
    background-color: transparent;
    color: var(--muted);
    font-size: var(--t-small);
    font-weight: 500;
    cursor: pointer;
    min-width: 0;
  }

  .tab-pill--active .tab-pill__select {
    color: var(--ink);
  }

  .tab-pill__title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dirty-dot {
    width: 7px;
    height: 7px;
    border-radius: 999px;
    background-color: var(--status-warning);
    flex-shrink: 0;
  }

  .tab-pill__close {
    min-width: var(--btn-h);
    min-height: var(--btn-h);
    border: none;
    background-color: transparent;
    color: var(--muted);
    font-size: var(--t-body);
    cursor: pointer;
  }

  .tab-pill__close:hover {
    color: var(--ink);
    background-color: var(--hover-bg);
  }

  .editor-empty {
    padding: var(--s-6);
  }

  .editor-header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
    padding: var(--s-2) var(--s-4);
    border-bottom: 1px solid var(--line);
  }

  .editor-breadcrumb {
    display: inline-flex;
    align-items: center;
    gap: var(--s-1);
    min-width: 0;
  }

  .editor-breadcrumb__folder {
    font-size: var(--t-label);
    font-weight: 600;
    color: var(--ink);
  }

  .editor-controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s-2);
  }

  .mode-seg {
    display: inline-flex;
    padding: 2px;
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
  }

  .mode-seg__btn {
    min-height: var(--btn-h);
    padding: 0 var(--s-3);
    border: 1px solid transparent;
    border-radius: var(--r-sm);
    background-color: transparent;
    color: var(--muted);
    font-size: var(--t-small);
    font-weight: 500;
    cursor: pointer;
  }

  .mode-seg__btn--active {
    background-color: var(--card-elevated);
    border-color: var(--line-strong);
    color: var(--ink);
  }

  .ctrl-btn {
    min-height: var(--btn-h);
    padding: 0 var(--s-3);
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: transparent;
    color: var(--ink);
    font-size: var(--t-small);
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
  }

  .ctrl-btn:hover:not(:disabled) {
    background-color: var(--hover-bg);
  }

  .ctrl-btn--active {
    background-color: var(--action-soft);
    border-color: var(--action);
  }

  .ctrl-btn--primary {
    background-color: var(--action);
    border-color: var(--action);
    color: var(--action-ink);
  }

  .ctrl-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .ctrl-kbd {
    padding: 1px 5px;
    border-radius: var(--r-sm);
    border: 1px solid color-mix(in oklab, var(--action-ink) 35%, transparent);
    font-family: var(--font-mono);
    font-size: var(--t-label);
  }

  .props-bar {
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
    padding: var(--s-3) var(--s-4);
    border-bottom: 1px solid var(--line);
    background-color: var(--card);
  }

  .props-bar__top {
    display: flex;
    align-items: center;
    gap: var(--s-3);
  }

  .title-field {
    flex: 1;
    min-width: 0;
  }

  .title-input {
    width: 100%;
    min-height: var(--btn-h);
    border: none;
    background-color: transparent;
    color: var(--ink);
    font-size: var(--t-h2);
    font-weight: 600;
    padding: var(--s-1) 0;
  }

  .title-input:focus-visible {
    outline: 2px solid var(--action);
    outline-offset: 2px;
    border-radius: var(--r-sm);
  }

  .props-toggle {
    min-height: var(--btn-h);
    padding: 0 var(--s-3);
    border-radius: var(--r-sm);
    border: 1px solid var(--line);
    background-color: var(--surface);
    color: var(--muted);
    font-size: var(--t-label);
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
  }

  .props-grid {
    display: grid;
    grid-template-columns: minmax(180px, 260px) minmax(0, 1fr);
    gap: var(--s-3);
    align-items: start;
  }

  .prop-item {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    min-width: 0;
  }

  .prop-label {
    font-size: var(--t-label);
    font-weight: 500;
    color: var(--muted);
  }

  .prop-input {
    width: 100%;
    min-height: var(--btn-h);
    padding: 0 var(--s-3);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--ink);
    font-size: var(--t-small);
  }

  .prop-error {
    font-size: var(--t-label);
    color: var(--status-danger-ink);
  }

  .tags-editor {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s-1);
    min-height: var(--btn-h);
    padding: var(--s-1) var(--s-2);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
  }

  .tag-chip {
    display: inline-flex;
    align-items: center;
    gap: var(--s-1);
    padding: 2px var(--s-2);
    border-radius: var(--r-sm);
    border: 1px solid var(--line);
    background-color: var(--card);
    color: var(--ink);
    font-size: var(--t-label);
  }

  .tag-chip__rm {
    border: none;
    background-color: transparent;
    color: var(--muted);
    cursor: pointer;
    font-size: var(--t-small);
    padding: 0 2px;
  }

  .tag-add-form {
    display: inline-flex;
    flex: 1 1 90px;
  }

  .tag-inline-input {
    width: 100%;
    min-height: 32px;
    border: none;
    background-color: transparent;
    color: var(--ink);
    font-size: var(--t-small);
  }

  .prop-dates {
    grid-column: 1 / -1;
    display: flex;
    flex-wrap: wrap;
    gap: var(--s-4);
  }

  .md-toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s-1);
    padding: var(--s-2) var(--s-4);
    border-bottom: 1px solid var(--line);
    background-color: var(--surface);
  }

  .tb-btn {
    min-height: var(--btn-h);
    padding: 0 var(--s-2);
    border-radius: var(--r-sm);
    border: 1px solid transparent;
    background-color: transparent;
    color: var(--muted);
    font-size: var(--t-label);
    font-weight: 600;
    cursor: pointer;
  }

  .tb-btn:hover:not(:disabled) {
    background-color: var(--hover-bg);
    border-color: var(--line);
    color: var(--ink);
  }

  .tb-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .workspace-body {
    flex: 1;
    display: grid;
    min-height: 420px;
    min-width: 0;
  }

  .workspace-body--write,
  .workspace-body--read {
    grid-template-columns: 1fr;
  }

  .workspace-body--split {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  }

  .write-pane {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .workspace-body--split .write-pane {
    border-right: 1px solid var(--line);
  }

  .md-textarea {
    flex: 1;
    width: 100%;
    min-height: 420px;
    padding: var(--s-4);
    border: none;
    resize: none;
    background-color: var(--card);
    color: var(--ink);
    font-family: var(--font-mono);
    font-size: var(--t-body);
    line-height: 1.65;
  }

  .wiki-popover {
    position: absolute;
    left: var(--s-4);
    top: var(--s-5);
    z-index: 30;
    width: min(360px, calc(100% - var(--s-6)));
    max-height: 232px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    background-color: var(--card-elevated);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-md);
    padding: var(--s-1);
  }

  .wiki-opt {
    min-height: var(--btn-h);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
    padding: 0 var(--s-3);
    border: 1px solid transparent;
    border-radius: var(--r-sm);
    background-color: transparent;
    color: var(--ink);
    font-size: var(--t-small);
    text-align: left;
    cursor: pointer;
  }

  .wiki-opt--active,
  .wiki-opt:hover {
    background-color: var(--action-soft);
    border-color: var(--action);
  }

  .wiki-opt__title {
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .wiki-opt__folder {
    font-size: var(--t-label);
    color: var(--muted);
    flex-shrink: 0;
  }

  .read-pane {
    padding: var(--s-4) var(--s-5);
    overflow-y: auto;
    min-width: 0;
  }

  .md-prose {
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
    font-size: var(--t-body);
    line-height: var(--lh-body);
    color: var(--ink);
  }

  .md-prose :global(.md-heading) {
    color: var(--ink);
    font-weight: 600;
    scroll-margin-top: var(--s-4);
  }

  .md-prose :global(.md-heading--1) {
    font-size: var(--t-h2);
    padding-bottom: var(--s-2);
    border-bottom: 1px solid var(--line);
  }

  .md-prose :global(.md-heading--2) {
    font-size: var(--t-h3);
    margin-top: var(--s-2);
  }

  .md-prose :global(.md-heading--3) {
    font-size: var(--t-lead);
  }

  .md-prose :global(.md-list) {
    padding-left: var(--s-5);
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    margin: 0;
  }

  .md-prose :global(.md-task-item) {
    list-style: none;
    margin-left: calc(var(--s-5) * -1);
  }

  .md-prose :global(.md-task-label) {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    min-height: 36px;
    cursor: pointer;
  }

  .md-prose :global(.md-task-checkbox) {
    width: 18px;
    height: 18px;
    accent-color: var(--action);
    cursor: pointer;
  }

  .md-prose :global(.md-task-item--done span) {
    text-decoration: line-through;
    color: var(--muted);
  }

  .md-prose :global(.md-wikilink) {
    display: inline;
    padding: 1px 6px;
    border-radius: var(--r-sm);
    font-size: inherit;
    font-weight: 500;
    cursor: pointer;
  }

  .md-prose :global(.md-wikilink--resolved) {
    border: 1px solid color-mix(in oklab, var(--action) 38%, transparent);
    background-color: var(--action-soft);
    color: var(--action-soft-ink);
  }

  .md-prose :global(.md-wikilink--missing) {
    border: 1px dashed var(--status-warning);
    background-color: var(--status-warning-bg);
    color: var(--status-warning-ink);
  }

  .md-prose :global(.md-tag) {
    display: inline-block;
    padding: 1px 6px;
    border-radius: var(--r-sm);
    background-color: var(--surface);
    border: 1px solid var(--line);
    color: var(--muted);
    font-size: var(--t-label);
  }

  .md-prose :global(code) {
    font-family: var(--font-mono);
    font-size: var(--t-small);
    padding: 2px 6px;
    border-radius: var(--r-sm);
    background-color: var(--surface);
    border: 1px solid var(--line);
  }

  .md-prose :global(.md-codeblock) {
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background-color: var(--surface);
    overflow: hidden;
  }

  .md-prose :global(.md-codeblock__head) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--s-1) var(--s-3);
    border-bottom: 1px solid var(--line);
    background-color: var(--card-elevated);
  }

  .md-prose :global(.md-codeblock__lang) {
    font-family: var(--font-mono);
    font-size: var(--t-label);
    color: var(--muted);
  }

  .md-prose :global(.md-copy-btn) {
    min-height: var(--btn-h);
    padding: 0 var(--s-3);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--ink);
    font-size: var(--t-label);
    cursor: pointer;
  }

  .md-prose :global(.md-codeblock pre) {
    margin: 0;
    padding: var(--s-3);
    overflow-x: auto;
  }

  .md-prose :global(.md-codeblock pre code) {
    border: none;
    padding: 0;
    background-color: transparent;
  }

  .md-prose :global(.md-callout) {
    padding: var(--s-3) var(--s-4);
    border-radius: var(--r-md);
    border: 1px solid var(--line);
    border-left-width: 3px;
    background-color: var(--surface);
  }

  .md-prose :global(.md-callout--note),
  .md-prose :global(.md-callout--important) {
    border-left-color: var(--action);
  }

  .md-prose :global(.md-callout--tip) {
    border-left-color: var(--status-success);
  }

  .md-prose :global(.md-callout--warning) {
    border-left-color: var(--status-warning);
  }

  .md-prose :global(.md-callout__title) {
    font-size: var(--t-small);
    font-weight: 600;
    color: var(--ink);
    margin-bottom: var(--s-1);
  }

  .md-prose :global(.md-table-wrap) {
    overflow-x: auto;
  }

  .md-prose :global(.md-table) {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--t-small);
  }

  .md-prose :global(.md-table th),
  .md-prose :global(.md-table td) {
    padding: var(--s-2) var(--s-3);
    border: 1px solid var(--line);
    text-align: left;
  }

  .md-prose :global(.md-table th) {
    background-color: var(--surface);
    font-weight: 600;
  }

  .md-prose :global(.md-quote) {
    padding-left: var(--s-4);
    border-left: 3px solid var(--line-strong);
    color: var(--muted);
  }

  .statusbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    padding: var(--s-2) var(--s-4);
    border-top: 1px solid var(--line);
    background-color: var(--surface);
    font-size: var(--t-label);
    color: var(--muted);
  }

  .statusbar__group {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
  }

  .status-dirty {
    color: var(--status-warning-ink);
    font-weight: 600;
  }

  .editor-field-label {
    padding: var(--s-2) var(--s-4) 0;
    font-size: var(--t-label);
    font-weight: 500;
    color: var(--muted);
  }

  @media (max-width: 960px) {
    .workspace-body--split {
      grid-template-columns: 1fr;
    }

    .workspace-body--split .write-pane {
      border-right: none;
      border-bottom: 1px solid var(--line);
    }

    .props-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
