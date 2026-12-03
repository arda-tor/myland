## Context

MN-93 replaces the Obsidian-style 3-pane Knowledge Vault in `apps/desktop` with a calm, two-region editorial Notes screen. PR Strategy: **Standard PR** (chosen by PM; confirmed suitable — single repo, frontend-only, no schema/API change).

### Existing architecture (inspected)

| Area | Current state |
|---|---|
| Entry | `App.svelte` renders `<NotesView {store} />` when `store.route === 'notes'`; `G N` chord in `handleGlobalKeydown` (ignores Ctrl/Meta combos and editable targets). |
| View | `views/NotesView.svelte` (377 lines) orchestrates `components/notes/VaultExplorer` (741), `VaultEditor` (1372), `VaultInspector` (329), `KnowledgeGraph` (624). Manual save via `handleSave`, one-click delete. |
| State | `lib/state/appStore.svelte.ts` (`MyLandAppStore`, Svelte 5 runes). Notes: `notes`, `selectedNoteId`, `openNoteIds`, `openNoteTab`, `closeNoteTab`, `createNote/updateNote/deleteNote` through `runWrite()`. |
| `runWrite` | `clearBanners()` → offline guard → action → **`refreshLocalViews()` (8 list endpoints)** → `getSyncStatus()` → sets `noticeMessage` (`'Not kaydedildi.'`). Unsuitable for autosave (banner spam + 9 requests per keystroke pause). |
| API | `lib/api/client.ts` `Note { id, title, content_markdown, tags, folder, pinned, created_at, updated_at, deleted_at }`, `UpdateNoteRequest { title?, content_markdown?, tags?, folder?, clear_folder?, pinned? }` (partial PATCH). Tauri adapter → `myland-local` engine (`validate_domain` + online guard + cache upsert); web fallback adapter mirrors validation with demo data. |
| Server validation | `crates/myland-core/src/dto.rs`: title 1..=200 chars (non-empty after trim), content ≤ 200 000 chars, ≤ 20 tags × 1..=40 chars, folder normalized (`normalize_folder`). |
| Rendering | `lib/utils/markdown.ts` `renderSafeMarkdown(md, { existingTitles, readOnly })` — escapes HTML first; emits `data-task-line`, `data-copy-code`, `data-wikilink`/`data-resolved`. Imports `slugifyHeading` from `vault.ts`. |
| Helpers | `lib/utils/vault.ts` — graph, backlinks, outline, folder tree, stats, folder validation, checklist toggle. `webFallbackAdapter.ts` imports `normalizeFolderPath`, `validateFolderPath`. |
| Integrations | `App.svelte` Ctrl+K: sets `store.selectedNoteId` then `navigate('notes')`. `DashboardView.openNote` does the same. `QuickCaptureBar` calls `store.createNote` (sets `selectedNoteId`). |
| UI kit | `@myland/ui`: `Button` (`primary`/`secondary`, `iconOnly`, `ariaPressed`), `Modal` (`open` bindable, `title`, `description`, `footer` snippet, focus trap, Escape), `EmptyState`, `Input`, tokens (`--t-h1: 30px`, `--t-body: 16px`, `--t-label: 13px`, `--s-1..8`, `--bg/--surface/--card/--ink/--line`, `--action`, motion tokens). |
| Tests | Vitest (node). `vault.test.ts` (graph/backlinks/tabs), `markdown.test.ts` (imports `extractOutline` from vault). |

## Revision 2 — after user feedback on PR #1 (2026-12-03)

The user rejected the first implementation: *"daha profesyonel olmalı, çok standart hissettirdi, okuması temiz değil, daraltıcı"*. Root causes found in the PR #1 screenshots and code:

1. **Raw Markdown by default** — `Yaz` mode (default) showed `#`, `> [!IMPORTANT]`, `- [x]`, `[[…]]` in a textarea (D1). Reading never felt like a document.
2. **Cramped frame** — expanded app sidebar (≈248px) + 280px list + AppShell padding + 1320px cap + a bordered list header block, at 1280px leaving ≈ 680px for the canvas; title/list text truncated.
3. **Standard form look** — bordered search input, native `<select>`, form-like meta inputs, `Yaz/Oku/Aa` segmented buttons.

Revision 2 **keeps** the data layer delivered in PR #1 (D3 store, D4 autosave, D5 draft ownership, D6 delete/pin, D8, D9, `lib/notes/{noteText,noteList,draft,autosave}.ts` and their tests) and **replaces** the canvas/list presentation. D1 and D7 are superseded by D10–D14. Work continues on the same branch and PR #1.

### D10. Editor: block-based live document (supersedes D1)

Chosen over a WYSIWYG library (TipTap/ProseMirror/CodeMirror live-preview): no new dependency, **byte-exact Markdown fidelity** (custom syntax — callouts, `[[wiki]]`, tables — is never re-serialized), and reuse of the existing XSS-safe renderer. Trade-off: raw syntax is visible inside the one block being edited (dimmed), like Typora/Bear.

- **`lib/notes/blocks.ts`** (pure, tested):
  ```ts
  type BlockKind = 'paragraph' | 'heading' | 'list' | 'quote' | 'callout' | 'code' | 'table' | 'blank';
  interface MdBlock { id: string; kind: BlockKind; start: number; end: number; source: string; startLine: number }
  splitBlocks(md: string): MdBlock[]          // same grammar as renderSafeMarkdown; contiguous coverage: blocks[i].end === blocks[i+1].start; join == md
  replaceBlock(md, block, nextSource): string  // md.slice(0,start) + next + md.slice(end)
  insertBlockAfter(md, block, source): { md, offset }
  removeBlock(md, block): { md, previousEnd }
  convertBlock(source, kind): string           // Metin/Başlık 1-3/Madde/Yapılacaklar/Alıntı/Kod bloğu
  continueListLine(line): string | null        // '- [ ] ' / '- ' / '1. ' continuation, null for empty item (exit list)
  ```
  Separators (blank lines) are attached to the preceding block's `end` so that rendering never shows them and `join` is exact. Block ids are `${startLine}:${kind}` re-derived after each edit; the edited block is tracked by **source offset**, not id.
- **Renderer:** add `renderMarkdownBlock(block, options & { lineOffset })` to `lib/utils/markdown.ts` that calls the existing block renderer on `block.source` and offsets `data-task-line` by `block.startLine` (so checklist toggles keep working on the whole document). `renderSafeMarkdown` stays for other callers. Escape-first invariant unchanged.
- **`components/notes/LiveDocument.svelte`**: renders each block in a `<div class="doc-block" data-kind>` (`{@html}` of the safe renderer output only). Exactly one block may be in edit state → `BlockEditor.svelte`.
- **`components/notes/BlockEditor.svelte`**: transparent-text auto-height `<textarea>` over a **syntax mirror** `<div aria-hidden>` that renders the same text with escaped spans (`.syn` muted) for line markers (`#`, `-`, `- [ ]`, `1.`, `>`, `> [!X]`, fences) and inline markers (`**`, `*`, `` ` ``, `[[`, `]]`, `|`). Mirror and textarea share font, size, padding, `white-space: pre-wrap`, so glyphs align; caret via `caret-color: var(--ink)`. Heading blocks use heading typography in the editor too (the `#` is dimmed, text stays big) so entering edit does not jump.
- **Caret placement on click:** `document.caretPositionFromPoint` / `caretRangeFromPoint` → rendered text offset inside the block → `mapRenderedOffsetToSource(source, kind, offset)` (walks source skipping marker characters; pure + tested). Fallback: block end.
- **Keyboard (BlockEditor):** per spec "Keyboard writing flow". `Escape` → commit and exit; blur → commit. Commit = `replaceBlock` into `draft.content` → `autosave.schedule`. Typing updates `draft.content` live (no extra commit step) so autosave and flush semantics from D4/D5 are unchanged.
- **Block handle:** gutter button (`aria-label="Blok türü"`, visible on the edited block, muted) opens a `role="menu"` with `convertBlock` options.
- **Empty note:** a single empty paragraph block in edit state with placeholder `Yazmaya başla…`.
- **Source mode:** `⋯ → Markdown kaynağı` swaps `LiveDocument` for the PR #1 whole-document textarea (monospace, `--t-body`), not persisted. Replaces the `Yaz/Oku` toggle, `Aa` strip and `NoteFormatStrip.svelte` (delete it; keep `markdownEdit.ts` only for `Ctrl+B/I/E`).
- **Offline:** blocks never enter edit; checkboxes disabled; source mode disabled.

```mermaid
stateDiagram-v2
  [*] --> Rendered
  Rendered --> Editing: click/focus block (not on checkbox/link/copy)
  Editing --> Editing: Enter / Arrow at edge / Backspace empty (move to adjacent block)
  Editing --> Rendered: Escape / blur / click outside
  Rendered --> Source: ⋯ Markdown kaynağı
  Editing --> Source: ⋯ Markdown kaynağı (commit first)
  Source --> Rendered: Belgeye dön
```

### D11. Shell & layout (supersedes D7 layout parts)

- **AppShell** (`lib/components/AppShell.svelte`): for `shell--notes`, `.content` padding `0` and `.content__inner` `max-width: none; height: calc(100vh - var(--topbar-h))`. Add derived `railOnNotes = store.route === 'notes' && viewportWidth < 1440`; the sidebar renders collapsed when `store.sidebarCollapsed || railOnNotes` — **no write** to `sidebarCollapsed`/localStorage. Viewport width via a `matchMedia('(min-width: 1440px)')` listener in AppShell.
- **NotesView grid:** `grid-template-columns: clamp(280px, 24vw, 340px) minmax(0, 1fr)`; focus mode → `minmax(0, 1fr)`. Each region scrolls independently; no outer border or radius.
- Resulting canvas width at 1280px with rail (~72px): ≈ 1280 − 72 − 307 ≈ 900px → 720px doc column + ≥ 90px each side.

```text
┌rail┬──────── list (≈300) ────────┬──────────────── canvas ─────────────────────────┐
│ ◧  │ Notlar 8            [+ Yeni] │ ◧  Altyapı › Sunucu        Kaydedildi  📌  ⋯     │
│ ▤  │ ⌕ Notlarda ara               │                                                 │
│ ✎  │ Tümü  Sabitler  Klasör▾ Etiket▾│        MyLand VPS Yedekleme Planı  (40/700)   │
│ ₺  │ Sabitlenenler                │        #sunucu #altyapı · Son düzenleme 14:20   │
│    │  MyLand VPS Yedekleme…  2 sa │                                                 │
│    │  Günlük yedekleme mimar…     │        Günlük Yedekleme Mimarisi  (28/650)       │
│    │  Altyapı/Sunucu              │        ▌Kritik kural                             │
│    │ Bugün                        │        ▌Her yedekleme dosyası…                   │
│    │  …                           │        ☑ PostgreSQL günlük pg_dump…             │
└────┴──────────────────────────────┴─────────────────────────────────────────────────┘
```

### D12. Note list presentation

- Header row: `Notlar` (`--t-h3`, 600) + count (muted, `tabular-nums`) + `Yeni not` (primary `Button`, compact label `Yeni not`, 44px).
- Search: borderless field with magnifier icon, `--hover-bg` background on hover, ring on focus; `aria-label="Notlarda ara"`; `Ctrl/Cmd+F` while in Notes focuses it.
- Filter chips: `Tümü`, `Sabitler` (toggle chips, `aria-pressed`), `Klasör`, `Etiket` (open `FilterPopover.svelte`: `role="listbox"` with type-ahead input, ArrowUp/Down/Enter/Escape; selected chip shows value + `×`). Delete native `<select>`.
- Groups: new pure `groupNotes(notes, now)` in `noteList.ts` → `{ label, notes }[]` with labels from the spec; section labels `--t-label` muted sentence case, sticky within the list scroll (solid `--surface` background, no blur).
- Row: padding `var(--s-3) var(--s-3)`, radius `--r-md`, no borders/dividers; title `15px`→ use `--t-body` (16px) 600 single-line ellipsis; preview `--t-small` muted 2-line clamp; meta line `--t-label` muted: relative date · folder leaf. Tag chips removed from rows. Active: `--active-bg`; hover: `--hover-bg`.

### D13. Document typography & header

- Document column: `max-width: 720px; margin-inline: auto; padding: var(--s-7) var(--s-6) var(--s-8)`.
- Title: `font-size: 40px` (allowed: ≥ 13px; add token `--t-display: 40px` to `packages/ui/src/styles/tokens.css` and use it), `font-weight: 700`, `letter-spacing: -0.02em`, `line-height: 1.15`, borderless `<textarea rows=1>` auto-height (wraps instead of truncating).
- Meta line under title: `#tag` items (`--t-small`, muted, hover shows `×`), `Etiket ekle` ghost input, `· Son düzenleme 3 Ara 14:20` (`tabular-nums`).
- Body (`.doc`): `font-size: var(--t-lead)` (18px), `line-height: 1.75`, `color: var(--ink)`. Rhythm: block gap `0.9em`; h1 (`#`) 28px/650 margin-top 1.8em; h2 22px/650 1.6em; h3 19px/600 1.4em. Lists: custom markers (`--muted` 6px dot), indent 1.4em; checklist: custom 18px checkbox (`--r-sm`, `--line-strong` border, checked `--action` fill + check glyph), done items muted with no strikethrough noise. Quote: 3px `--line-strong` inline-start bar, muted ink. Callouts: 3px inline-start bar in status color + `--status-*-bg` soft fill, title `--t-small` 600. Code: `--surface` background, 1px `--line`, `--r-md`, `--font-mono` 15px, language + `Kopyala` shown on hover/focus. Tables: full width, hairline `--line` row rules, header `--t-small` 600 muted. Links/wiki-links: `--action` with underline offset 3px.
- Header (D-header, 52px, sticky, solid `--bg`, bottom hairline only after scroll): list toggle, breadcrumb (`Klasör ekle` when none; clicking opens `FolderPopover.svelte` combobox with validation from `validateFolderPath`), flexible spacer, status text (`--t-label` muted, `aria-live="polite"`), pin, `⋯`. Icon buttons: ghost style (muted icon, `--hover-bg` on hover) via `Button variant="secondary" iconOnly` with a local `.ghost` class override (no new variant in `@myland/ui`).
- Light/dark: all values from tokens; verify contrast of `--muted` on `--surface`/`--bg` (already ≥ 4.5:1 per tokens.css).

### D14. Files

- New: `lib/notes/blocks.ts`, `components/notes/{LiveDocument,BlockEditor,BlockMenu,FilterPopover,FolderPopover,DocumentHeader}.svelte`.
- Rewritten: `NoteCanvas.svelte` (header + title + meta + LiveDocument/source), `NoteList.svelte`, `NoteMetaRow.svelte` (tags only), `NoteMoreMenu.svelte` (new items), `NotesView.svelte` (drop `mode`/`formatStrip` prefs, add `sourceMode`, `editingOffset`), `AppShell.svelte` (D11), `lib/utils/markdown.ts` (`renderMarkdownBlock`, `lineOffset`), `lib/notes/noteList.ts` (`groupNotes`), `packages/ui/src/styles/tokens.css` (`--t-display`, both themes unaffected by color).
- Deleted: `NoteFormatStrip.svelte`; `localStorage['myland.notes.mode']` and `['myland.notes.formatStrip']` reads (ignore stale values).

## Goals / Non-Goals

**Goals:** two-region calm layout; autosave with race-safe per-note queue; silent store write path; delete confirmation; offline read-only parity; ADR 0003 compliance; keep all integrations; delete the legacy vault UI and dead helpers.

**Non-Goals:** backend/schema/Tauri changes; graph/backlinks/tabs; rich WYSIWYG; offline write queue; media; history; trash.

## Decisions

### D1. ~~Editor technique~~ (superseded by D10): auto-growing `<textarea>` + existing safe renderer (no new dependency)

- `Yaz` mode = a borderless, auto-height `<textarea>` styled as the page body (same column, font, line-height as read mode so switching doesn't jump).
- `Oku` mode = `renderSafeMarkdown()` output via `{@html}` in the same column, with delegated click handling.
- **Rejected:** ProseMirror/TipTap/CodeMirror (heavy, styling fights ADR 0003, bundle size, markdown round-trip risk); contenteditable live-preview (complex, caret bugs, XSS surface).
- Mode preference persisted in `localStorage['myland.notes.mode']` (`'write' | 'read'`, default `'write'`). New note forces `write`; offline forces `read` (preference not overwritten).

### D2. Module boundaries

```mermaid
flowchart LR
  App[App.svelte<br/>Ctrl+K / G N] --> NV[views/NotesView.svelte<br/>orchestrator]
  Dash[DashboardView / QuickCaptureBar] --> Store
  NV --> NL[components/notes/NoteList.svelte]
  NV --> NC[components/notes/NoteCanvas.svelte]
  NC --> NM[components/notes/NoteMetaRow.svelte]
  NC --> NMenu[components/notes/NoteMoreMenu.svelte]
  NC --> NF[components/notes/NoteFormatStrip.svelte]
  NV --> Modal["@myland/ui Modal (delete / info)"]
  NV --> AS[lib/notes/autosave.ts]
  NV --> DR[lib/notes/draft.ts]
  NL --> LS[lib/notes/noteList.ts]
  NF --> ME[lib/notes/markdownEdit.ts]
  NC --> MD[lib/utils/markdown.ts]
  MD --> TXT[lib/notes/noteText.ts]
  LS --> TXT
  AS --> Store[(MyLandAppStore)]
  NV --> Store
  Store --> Client[MyLandClient<br/>Tauri / WebFallback]
```

| Unit | Responsibility | Svelte-free? |
|---|---|---|
| `lib/notes/noteText.ts` | Moved from `vault.ts`: `normalizeFolderPath`, `validateFolderPath`, `slugifyHeading`, `resolveNoteByTitle`, `toggleMarkdownChecklistLine`, `computeNoteStats`. New: `notePreviewText(md, maxChars=160)`, `UNTITLED_NOTE_TITLE = 'Başlıksız not'`. | yes |
| `lib/notes/noteList.ts` | `sortNotes`, `filterNotes(notes, { query, scope, filter })`, `collectFolders` (incl. parent paths), `collectTags`, `NoteListFilter = { kind: 'folder' \| 'tag'; value: string } \| null`. Folder filter matches `value` and `value/…`. Query matches title, content, folder, tags with `toLocaleLowerCase('tr-TR')`. | yes |
| `lib/notes/draft.ts` | `NoteDraft = { noteId, title, content, folder, tags }`, `draftFromNote(note)`, `buildNotePatch(draft, note): UpdateNoteRequest \| null` (only changed fields; empty title → `UNTITLED_NOTE_TITLE`; folder `''` with existing folder → `{ clear_folder: true }`; invalid folder → field omitted), `validateTag(tag, existingTags): string \| null`. | yes |
| `lib/notes/autosave.ts` | `createNoteAutosave(options)` — race-safe per-note save queue (D4). | yes |
| `lib/notes/markdownEdit.ts` | Pure textarea edits: `applyFormat(value, selStart, selEnd, kind) → { value, selStart, selEnd }` for `heading`, `bold`, `italic`, `bullet`, `task`, `code` (inline when single-line selection, fenced block when multi-line). | yes |
| `components/notes/NoteList.svelte` | Search input (`aria-label="Notlarda ara"`), `Tümü`/`Sabitler` segmented control (`aria-pressed`), filter `<select>` (`Klasör ve etiket`, optgroups), `Yeni not` primary button, `<ul>` rows (`<button>` per row, `aria-current`), empty/no-match states. Props in, callbacks out. | — |
| `components/notes/NoteCanvas.svelte` | Action strip, title input, meta row, body (write/read), format strip, save status (`role="status" aria-live="polite"`), delegated preview clicks (checkbox / copy / wikilink). | — |
| `components/notes/NoteMetaRow.svelte` | Inline folder (`<input list>` + `<datalist>` of folders, inline error with `aria-describedby`) and tag chips (`×` remove, `+ Etiket` input, Enter/comma to add). | — |
| `components/notes/NoteMoreMenu.svelte` | `⋯` button + `role="menu"` with `menuitem`s: `Klasör`, `Etiketler`, `Not bilgileri`, `Sil`; roving focus with arrows, Escape closes and returns focus; click-outside closes. | — |
| `components/notes/NoteFormatStrip.svelte` | Six `secondary` buttons calling `applyFormat`. | — |
| `views/NotesView.svelte` | Owns draft, autosave controller, filters, focus mode, mobile pane, mode preference, modals; wires store. | — |

Deleted: `components/notes/{VaultExplorer,VaultEditor,VaultInspector,KnowledgeGraph}.svelte`, `lib/utils/vault.ts` (graph, backlinks, outgoing, outline, folder tree, wiki-link extraction), `lib/__tests__/vault.test.ts`.

Wiki-link resolution in read mode keeps using `resolveNoteByTitle` and `existingTitles` (Set of `title.toLocaleLowerCase('tr-TR')`).

### D3. Store changes (`MyLandAppStore`)

1. **Silent note save** (autosave + pin + checklist):

   ```ts
   export type NoteSaveResult =
     | { ok: true; note: Note }
     | { ok: false; offline: boolean; message: string };

   async saveNoteQuietly(id: string, req: UpdateNoteRequest): Promise<NoteSaveResult>
   ```

   - If `isOfflineReadOnly` → `{ ok: false, offline: true, message: new OfflineReadOnlyError().message }`, **no request**.
   - Else `client.updateNote(id, req)`; on success replace the note in `this.notes` by id (immutable map), set private `notesChangedQuietly = true`; **no** `clearBanners`, **no** `noticeMessage`, **no** `refreshLocalViews`.
   - On error: `this.syncStatus = await client.getSyncStatus().catch(() => this.syncStatus)`; return `{ ok: false, offline: err instanceof OfflineReadOnlyError || this.isOfflineReadOnly, message: formatError(err) }`; **does not** set `errorMessage` (the canvas shows the error).
2. `async syncAfterQuietNoteWrites(): Promise<void>` — if `notesChangedQuietly`, reset flag and run `refreshLocalViews()` (updates dashboard counters). Called by `NotesView` on destroy after flushing.
3. **Quiet option** for one-shot writes: `runWrite(action, successMessage?, options?: { quiet?: boolean })` — when `quiet`, skip `noticeMessage` (errors still go to `errorMessage`). `createNote(req, options?)` and `deleteNote(id, options?)` forward it. Default behavior unchanged for QuickCaptureBar and other callers.
4. **Remove tab state:** `openNoteIds`, `openNoteTab`, `closeNoteTab` and the `openNoteIds` pruning in `refreshLocalViews` (keep the `selectedNoteId` fallback logic). Add `selectNote(id: string | null)` setter (assigns `selectedNoteId`).

`refreshLocalViews()` replacing `this.notes` never touches the canvas draft (D5).

### D4. Autosave controller (race-safety contract)

```ts
interface NoteAutosaveOptions {
  delayMs?: number; // default 900
  save: (noteId: string, patch: UpdateNoteRequest) => Promise<NoteSaveResult>;
  onStatus: (noteId: string, status: SaveStatus) => void;
}
type SaveStatus = 'idle' | 'pending' | 'saving' | 'saved' | 'error' | 'readonly';

interface NoteAutosave {
  schedule(noteId: string, patch: UpdateNoteRequest): void; // replace pending patch for noteId, restart timer
  flush(noteId?: string): Promise<void>;                    // send now (one or all notes); resolves when queue for note is drained
  discard(noteId: string): void;                            // drop pending + timer (used before delete)
  hasPending(noteId?: string): boolean;
  dispose(): Promise<void>;                                 // flush all, clear timers
}
```

Rules:

- State is **keyed by `noteId`**: `{ pending: UpdateNoteRequest | null, timer, inFlight: Promise | null }`.
- `schedule` stores the *full latest patch* computed from the draft (not a diff of diffs): `buildNotePatch(draft, storeNote)`. Callers pass `null`-free patches; if the patch is `null` (no change) the entry's pending is cleared and status becomes `saved`/`idle`.
- **At most one request in flight per note.** If a flush happens while in flight, the newest pending patch is sent after the in-flight request settles (serialized chain). Different notes may save concurrently (disjoint resources).
- **Responses never write into the draft.** Success → store note updated by `saveNoteQuietly`; controller emits `saved` only if no newer pending exists for that note, otherwise stays `pending`.
- Failure → keep the failed patch as pending (unless a newer one already replaced it), emit `error` (or `readonly` when `offline`); **no automatic retry loop** — retry on next `schedule`, `flush` (Ctrl+S / `Tekrar dene` / note switch).
- Because the next patch is recomputed against the store note that the last success updated, a retried or follow-up patch only contains still-different fields.

```mermaid
sequenceDiagram
  participant U as User
  participant V as NotesView (draft)
  participant A as autosave
  participant S as MyLandAppStore
  participant C as MyLandClient
  U->>V: types in note A
  V->>A: schedule(A, patch1)
  Note over A: 900ms timer
  U->>V: clicks note B (before 900ms)
  V->>A: flush(A)  (not awaited by UI)
  V->>V: draft = draftFromNote(B)
  A->>S: saveNoteQuietly(A, patch1)
  S->>C: updateNote(A, patch1)
  C-->>S: Note A'
  S->>S: notes[A] = A'
  S-->>A: ok
  A-->>V: onStatus(A, 'saved')  (ignored: active is B)
```

### D5. Draft ownership in `NotesView`

- `draft: NoteDraft | null` is the **source of truth while a note is active**; `activeNote = store.notes.find(n => n.id === store.selectedNoteId) ?? null`.
- On active id change (`$effect` keyed on `store.selectedNoteId`): `autosave.flush(previousId)` (fire-and-forget; errors surface only if user returns), then `draft = draftFromNote(newNote)`, status = autosave status for that id (or `idle`).
- If the active note object changes in the store (e.g. after a sync) **and** `!autosave.hasPending(id)` **and** `buildNotePatch(draft, note) === null`-equivalent check against the *previous* store copy shows the draft was clean → re-init draft from the store. Otherwise keep the draft.
- Every draft edit → `autosave.schedule(id, buildNotePatch(draft, activeNote))` (skipped offline).
- Fresh note from `Yeni not`: `store.createNote({ title: UNTITLED_NOTE_TITLE, content_markdown: '', tags: [], folder: activeFolderFilter ?? null, pinned: false }, { quiet: true })`, then `draft = { ...draftFromNote(created), title: '' }`, mode `write`, `tick()` → focus title. (Backend requires a non-empty title; `buildNotePatch` maps empty → `Başlıksız not`, so no spurious diff.)
- `onDestroy`: `await autosave.dispose()` then `store.syncAfterQuietNoteWrites()` (fire-and-forget).
- `beforeunload` listener: if `autosave.hasPending()` → call `flush()` and `event.preventDefault()` (best-effort browser prompt).
- `Ctrl/Cmd+S`: `<svelte:window onkeydown>` in `NotesView` — when `(ctrlKey||metaKey) && key.toLowerCase()==='s'` → `preventDefault()`; `flush(activeId)`. (`App.svelte`'s global handler already ignores modifier combos — no conflict.)
- Selection from list/wiki link: `store.selectNote(id)`. External selection (Ctrl+K/dashboard) arrives via `store.selectedNoteId`; if the note is not in the filtered list, reset `query`, `scope`, `filter`.

### D6. Pin, checklist, delete, info

- **Pin:** `store.saveNoteQuietly(id, { pinned: !note.pinned })` directly (independent field, PATCH is partial — no conflict with the content queue). Disabled offline.
- **Checklist (read mode):** `draft.content = toggleMarkdownChecklistLine(draft.content, line)`; `autosave.schedule(...)`; `autosave.flush(id)`.
- **Delete:** `⋯ → Sil` opens `Modal` (`title="Not silinsin mi?"`, description `"<title>" kalıcı olarak silinecek.`), footer: `Button secondary "Vazgeç"` (Modal already traps focus on its panel; do not auto-focus `Notu sil`) + `Button primary "Notu sil"`. On confirm: compute next id from the *visible* list (next, else previous, else null) → `autosave.discard(id)` → `await store.deleteNote(id, { quiet: true })` → `store.selectNote(nextId)`. On failure the modal closes and the store error banner shows (existing behavior).
- **Not bilgileri:** `Modal` with `<dl>`: Oluşturulma, Son güncelleme (`formatDateTime`), Kelime, Karakter, Okuma süresi (`computeNoteStats`). No new network calls.

### D7. Layout & visual system (ADR 0003) — layout/typography superseded by D11–D13; token rules still apply

- No outer bordered card (removes one box level). Grid: `grid-template-columns: minmax(260px, 300px) minmax(0, 1fr)`; focus mode → `minmax(0, 1fr)`. Height `calc(100vh - var(--topbar-h, 52px) - var(--s-5) * 2)`; each region scrolls independently.
- List region: `background: var(--surface)`, `border-right: 1px solid var(--line)`, padding `var(--s-4)`. Rows: no borders; `min-height: 44px`; hover `var(--hover-bg)`; active `var(--active-bg)` + 2px `var(--action)` inline-start indicator; title `--t-body` 600 one-line ellipsis; preview `--t-small` `var(--muted)` 2-line clamp; date `--t-label` `tabular-nums`; tag chips `--t-label`.
- Canvas: `background: var(--bg)`; inner column `max-width: 70ch; margin-inline: auto; padding: var(--s-6) var(--s-6) var(--s-8)`. Title input: no border/background, `font-size: var(--t-h1)`, weight 650, placeholder muted; focus-visible ring per base styles. Body: `font-size: var(--t-body)` (consider `--t-lead` 18px for read mode only if it fits ≥ 7:1), `line-height: 1.7`.
- Action strip: single row, `min-height: 44px`, icon buttons via `Button variant="secondary" iconOnly` with `ariaLabel`; status text `--t-label` muted, `tabular-nums`. Sticky to top of canvas scroll area with `background: var(--bg)` (no blur).
- Read-mode prose styles (`.md-*`) are re-declared in `NoteCanvas.svelte` with `:global()` scoped under `.note-prose` (copy only needed rules from `VaultEditor.svelte` before deleting it; callout/table/code/wikilink/task styles). Missing wiki-links: `pointer-events: none`, muted.
- Transitions: 150 ms `var(--ease)` on background/opacity only; `@media (prefers-reduced-motion: reduce) { transition: none }`.
- `≤ 900px`: single column; `mobilePane: 'list' | 'canvas'`; list toggle replaced by `Notlar` back button.
- Focus mode persisted in `localStorage['myland.notes.listHidden']`; formatting strip visibility in `localStorage['myland.notes.formatStrip']`. All localStorage access guarded by `typeof window !== 'undefined'` and try/catch.

### D8. Security

- Read mode only renders `renderSafeMarkdown` output (escape-first). No new `{@html}` sinks besides that. Title/preview/tags are rendered as text nodes.
- Wiki-link targets come from `data-wikilink` (already HTML-escaped) and are only used for title lookup — never as URLs.
- Clipboard write via `navigator.clipboard.writeText` guarded; failure is silent (button text unchanged).
- Folder/tag validation client-side mirrors server rules; server remains authoritative.

### D9. Error handling summary

| Failure | Behavior |
|---|---|
| Autosave network/server error | Draft kept, status `Kaydedilemedi` + `Tekrar dene`; no banner. |
| Validation error from server (e.g. 400) | Same as above; message shown as `title` tooltip / `aria-describedby` on status. |
| Offline during edit | Status `Kaydedilemedi`, canvas locks (read-only), draft kept in memory while the view is mounted (no offline queue per ADR 0002). |
| Create/delete error | Existing global `errorMessage` banner (one-shot, user-initiated). |
| Invalid folder input | Inline error, field `aria-invalid`, folder omitted from patch. |

## Risks / Trade-offs

- **Draft lost on app close while offline/failed** → accepted (ADR 0002); `beforeunload` prompt reduces risk when online.
- **Dashboard counters stale while in Notes** after quiet saves → refreshed once on leaving the view (`syncAfterQuietNoteWrites`).
- **Two concurrent PATCHes (pin + content) for one note** → safe because fields are disjoint and PATCH is partial; last response wins in `store.notes`, and both carry full server state, so the later response is authoritative.
- **Removing graph/backlinks/tabs** may surprise existing users → explicit PRD decision.
- **`refreshLocalViews` selection fallback** to `notes[0]` (unsorted server order) → acceptable; `NotesView` uses its own sorted list for the initial selection when `selectedNoteId` is null.

- **Rev 2 — mirror/caret misalignment** in `BlockEditor` if mirror and textarea styles drift → both share one CSS class; Playwright check types in a heading and a list block and compares caret screenshot.
- **Rev 2 — block splitting differs from renderer grammar** → `splitBlocks` reuses the renderer's block detection rules; property test: `splitBlocks(md).map(b => b.source).join('') === md` for every demo note and fixtures; rendering each block equals the full-document render (modulo heading slug suffixes).
- **Rev 2 — subjective taste** → screenshots at 1280/1440 in both themes go to the user before review; any reference product the user names (Bear/Craft/Notion) can tune D12–D13 values without architectural change.

## Migration Plan

Frontend-only. No DB migration, no data migration: existing notes (`title`, `content_markdown`, `tags`, `folder`, `pinned`) render unchanged. Rollback = revert the PR.

## Testing & Verification Strategy

| Requirement / AC | Verification |
|---|---|
| AC-2, AC-3 list sort/preview/filter | `notesList.test.ts` (pure functions, Turkish İ/ı cases, folder prefix filter, no-match). |
| AC-5 autosave & switching | `notesAutosave.test.ts` with `vi.useFakeTimers()`: debounce coalescing, Ctrl+S flush, per-note isolation, in-flight serialization (newer patch sent after first settles), failure keeps pending + retry, `discard`, `dispose`. |
| AC-5 patch building, empty title, clear folder, tag rules | `notesDraft.test.ts`. |
| AC-5 silent store path, AC-9 offline | `notesStore.test.ts` using `WebFallbackMyLandClient`: `saveNoteQuietly` updates `store.notes`, leaves `noticeMessage` null, does not call `listTasks` (spy), returns `offline` without request when simulated offline; `createNote(..., { quiet: true })` sets no notice; tab API removed. |
| AC-6 XSS, checklist, copy | `markdown.test.ts` updated (import `slugifyHeading` path change; drop `extractOutline`, assert heading ids directly); `toggleMarkdownChecklistLine` tests moved to `notesText.test.ts`. |
| Formatting helpers | `notesMarkdownEdit.test.ts`. |
| AC-1, AC-4, AC-6–AC-11 UI | Local Playwright run against `pnpm dev:desktop` (web fallback, demo data) — screenshots attached to the issue (see tasks). Not committed as a dependency. |
| AC-11 static audit | `grep` audit over `apps/desktop/src/{views/NotesView.svelte,components/notes}` for `#000`, `backdrop-filter`, `font-size: *([0-9]|1[0-2])px`, violet hex. |
| AC-12 | `pnpm verify` locally. |
| Rev 2 block model (D10) | `notesBlocks.test.ts`: exact round-trip join on all demo notes + fixtures (callouts, tables, fences with blank lines, CRLF); `replaceBlock` touches only its range; `insertBlockAfter`/`removeBlock`; `convertBlock` for all 8 kinds; `continueListLine` (`- `, `- [ ] `, `- [x] `→`- [ ] `, `1. `→`2. `, empty → null); `mapRenderedOffsetToSource`. |
| Rev 2 renderer | `markdown.test.ts`: `renderMarkdownBlock` offsets `data-task-line` by `startLine`; XSS still escaped per block. |
| Rev 2 grouping | `notesList.test.ts`: `groupNotes` labels/order with fixed `now`, pinned only in `Sabitlenenler`. |


### Local execution (homelab)

- Node ≥ 22, pnpm 10.33, Rust stable toolchain (for `pnpm verify` Rust steps). No DB/Docker needed: the web fallback client serves demo notes; Rust tests use their own fixtures.
- Commands: `pnpm install`, `pnpm --filter @myland/desktop check`, `pnpm --filter @myland/desktop test`, `pnpm verify`, `pnpm dev:desktop` (http://localhost:1420) for Playwright.
- Offline simulation: Settings → simulated offline (`store.setSimulatedOffline(true)`).

## Open Questions

None blocking. Product decisions were taken from the PRD; architectural defaults (900 ms debounce, `write` default mode, `Aa` toggle placement, missing wiki-links inert) are documented above and can be tuned in review.
