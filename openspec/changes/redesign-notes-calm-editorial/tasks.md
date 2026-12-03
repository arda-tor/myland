# Implementation Tasks

PR Strategy: Standard PR

Base Branch: main
Head Branch: mn-93-notes-calm-editorial
Delivery: one PR, logical commits in the order of the sections below. Read `design.md` (D1–D9) before starting. All paths are relative to `apps/desktop/src` unless noted.

## 1. Notes domain library (`lib/notes/`) — commit 1

- [x] 1.1 Create `lib/notes/noteText.ts`: move `normalizeFolderPath`, `validateFolderPath`, `slugifyHeading`, `resolveNoteByTitle`, `toggleMarkdownChecklistLine`, `computeNoteStats` from `lib/utils/vault.ts` unchanged; add `UNTITLED_NOTE_TITLE = 'Başlıksız not'` and `notePreviewText(md, maxChars = 160)` (strips headings, list/task markers, `**`/`*`/`_`, inline code backticks, fenced code fences, `> [!X]`/`>` prefixes, table pipes, `[[T|A]]`→`A`, `[[T]]`→`T`; collapses whitespace; ellipsis on overflow). Done when: unit tests in 1.6 pass.
- [x] 1.2 Update imports: `lib/utils/markdown.ts` (`slugifyHeading`) and `lib/api/webFallbackAdapter.ts` (`normalizeFolderPath`, `validateFolderPath`) → `../notes/noteText.js`.
- [x] 1.3 Create `lib/notes/noteList.ts`: `sortNotes`, `filterNotes(notes, { query, scope: 'all' | 'pinned', filter: NoteListFilter })`, `collectFolders` (sorted `tr`, includes parent paths), `collectTags` (sorted `tr`). Turkish-locale case-insensitive matching on title/content/folder/tags; folder filter matches exact path and sub-paths.
- [x] 1.4 Create `lib/notes/draft.ts`: `NoteDraft`, `draftFromNote`, `buildNotePatch` (changed fields only; empty title → `UNTITLED_NOTE_TITLE`; cleared folder → `clear_folder: true`; invalid folder omitted; tags trimmed/deduped), `validateTag` (Turkish messages for empty, > 40 chars, duplicate, > 20 tags).
- [x] 1.5 Create `lib/notes/autosave.ts` implementing the `NoteAutosave` contract from design D4 (per-note pending/timer/in-flight chain, 900 ms default, no draft writes, failure keeps pending, no auto-retry loop, `discard`, `dispose`).
- [x] 1.6 Create `lib/notes/markdownEdit.ts` `applyFormat(value, selStart, selEnd, kind)` for `heading | bold | italic | bullet | task | code`, returning new value + selection.
- [x] 1.7 Tests (Vitest, `lib/__tests__/`): `notesText.test.ts` (preview stripping incl. wiki aliases/code/tasks, folder validation cases `../x`, `a\\b`, `a//b`, `/a`, 121 chars, checklist toggle both ways, stats), `notesList.test.ts` (pinned-first + `updated_at` desc, `İSTANBUL`/`istanbul` and `ı/I` cases, scope, folder prefix, tag filter, no-match), `notesDraft.test.ts` (no-change → `null`, partial patches, empty title, clear folder, tag limits), `notesAutosave.test.ts` (fake timers: debounce coalescing, flush now, per-note isolation on switch, in-flight serialization sends newest patch after first settles, failure → `error` + pending kept → retry on flush, offline → `readonly`, `discard`, `dispose` flushes all), `notesMarkdownEdit.test.ts`.

## 2. Store changes (`lib/state/appStore.svelte.ts`) — commit 2

- [x] 2.1 Add `NoteSaveResult` type and `saveNoteQuietly(id, req)` per design D3.1 (offline short-circuit without request; in-place `notes` replacement; no `clearBanners`/`noticeMessage`/`errorMessage`/`refreshLocalViews`; sets `notesChangedQuietly`).
- [x] 2.2 Add `syncAfterQuietNoteWrites()` (D3.2) and `selectNote(id | null)`.
- [x] 2.3 Add `options?: { quiet?: boolean }` to `runWrite`, `createNote`, `deleteNote` (D3.3); default behavior unchanged for other callers (`QuickCaptureBar`, dashboard).
- [x] 2.4 Remove `openNoteIds`, `openNoteTab`, `closeNoteTab` and their pruning in `refreshLocalViews`; keep `selectedNoteId` fallback. Fix all references (`rg openNote` must return nothing outside deleted files).
- [x] 2.5 Tests `lib/__tests__/notesStore.test.ts` with `WebFallbackMyLandClient`: quiet save updates `store.notes` + leaves `noticeMessage`/`errorMessage` null + does not call `client.listTasks` (spy); offline (`setSimulatedOffline(true)`) returns `{ ok: false, offline: true }` and `client.updateNote` is not called; `createNote(..., { quiet: true })` sets no notice; `syncAfterQuietNoteWrites` refreshes only when flagged.

## 3. Components (`components/notes/`) — commit 3

- [x] 3.1 `NoteList.svelte` per design D2/D7: search (`aria-label="Notlarda ara"`), `Tümü`/`Sabitler` (`aria-pressed`), `Klasör ve etiket` select, `Yeni not` primary (disabled + `title="Çevrimdışıyken not oluşturulamaz"` offline), rows as `<button>` with `aria-current`, title/preview/relative date (`formatRelativeTime`, `tabular-nums`)/pin marker/≤ 2 tags, no-match state with `Filtreleri temizle`.
- [x] 3.2 `NoteMetaRow.svelte`: folder input with `<datalist>` + inline error (`aria-invalid`, `aria-describedby`), tag chips with remove buttons (`aria-label="<tag> etiketini kaldır"`), `+ Etiket` input (Enter/comma adds, Backspace on empty removes last), read-only rendering offline; exposes `focusFolder()` / `focusTags()`.
- [x] 3.3 `NoteMoreMenu.svelte`: `⋯` button (`aria-label="Diğer işlemler"`, `aria-haspopup="menu"`, `aria-expanded`), `role="menu"` with `Klasör`, `Etiketler`, `Not bilgileri`, `Sil` (write items disabled offline); ArrowUp/Down roving focus, Enter activates, Escape/click-outside closes and restores focus.
- [x] 3.4 `NoteFormatStrip.svelte`: `Başlık`, `Kalın`, `İtalik`, `Liste`, `Yapılacak`, `Kod` buttons calling `applyFormat` on the bound textarea and restoring selection.
- [x] 3.5 `NoteCanvas.svelte`: action strip (list toggle with `aria-pressed` + `Listeyi gizle`/`Listeyi göster`, or `Notlar` back button on narrow screens; status `role="status" aria-live="polite"` with `Kaydediliyor…`/`Kaydedildi`/`Kaydedilemedi` + `Tekrar dene`/`Salt okunur`; `Yaz`/`Oku` segmented; pin `aria-pressed`; `Aa` toggle in write mode; `NoteMoreMenu`), borderless title input (`aria-label="Not başlığı"`, placeholder `Başlıksız not`, Enter → focus body), `NoteMetaRow`, body textarea (`aria-label="Not içeriği"`, auto-grow, Ctrl/Cmd+B/I) or `.note-prose` read view with delegated clicks for `[data-task-line]`, `[data-copy-code]` (`Kopyalandı` for 1.5 s), `[data-wikilink][data-resolved="true"]`; port required `.md-*` prose styles from `VaultEditor.svelte` (code block, callout, table, quote, task, wikilink, tag) and make missing wiki-links inert.
- [x] 3.6 All new styles use tokens only; ≥ 13px text, ≥ 16px body, ≥ 44px targets, ≤ 2 box levels, no `backdrop-filter`, no `#000`, `prefers-reduced-motion` block in each component with transitions.

## 4. NotesView wiring & legacy removal — commit 4

- [x] 4.1 Rewrite `views/NotesView.svelte` per design D5–D7: draft ownership, `createNoteAutosave({ save: store.saveNoteQuietly.bind(store), ... })`, per-note status map, filters state, focus mode + format strip + mode prefs in guarded `localStorage`, `mobilePane` for ≤ 900px, `matchMedia` listener.
- [x] 4.2 Selection: active note from `store.selectedNoteId`; when null pick first of sorted list; flush previous note on change; clear filters when an externally selected note is hidden; re-init clean draft when the store copy changes.
- [x] 4.3 Create flow (`Yeni not` + empty-state action) with `{ quiet: true }`, empty draft title, `write` mode, title focus after `tick()`; new note inherits active folder filter.
- [x] 4.4 Ctrl/Cmd+S handler (`preventDefault`, flush), `beforeunload` prompt when pending, `onDestroy` → `dispose()` then `syncAfterQuietNoteWrites()`.
- [x] 4.5 Pin via `saveNoteQuietly`; checklist toggle → schedule + flush; wiki-link → `store.selectNote`.
- [x] 4.6 Delete flow with `Modal` confirmation and next-note selection (D6); `Not bilgileri` modal.
- [x] 4.7 Offline: force read mode, disable all writes, status `Salt okunur`; unsaved draft remains visible with `Kaydedilemedi`.
- [x] 4.8 Empty vault state (`EmptyState` `Henüz not yok` + `İlk notunu oluştur`).
- [x] 4.9 Delete `components/notes/{VaultExplorer,VaultEditor,VaultInspector,KnowledgeGraph}.svelte`, `lib/utils/vault.ts`, `lib/__tests__/vault.test.ts`; update `lib/__tests__/markdown.test.ts` (no `extractOutline`; assert `id="h-ozet-baslik"` directly; keep XSS/checklist/copy/wikilink assertions). `rg -n "Vault|KnowledgeGraph|extractOutline|buildKnowledgeGraph|openNoteTab" apps/desktop/src` returns nothing.
- [x] 4.10 Confirm `App.svelte` Ctrl+K note hits, `DashboardView.openNote` and `QuickCaptureBar` still work without code changes (or minimal changes to use `store.selectNote`).

## 5. Verification (local, homelab)

- [x] 5.1 `npx -y @fission-ai/openspec@latest validate redesign-notes-calm-editorial` passes.
- [x] 5.2 `pnpm install && pnpm --filter @myland/desktop check` — 0 errors, 0 warnings.
- [x] 5.3 `pnpm --filter @myland/desktop test` and `pnpm --filter @myland/ui test` pass.
- [x] 5.4 `pnpm verify` (Rust fmt/clippy/test, ui+desktop check/test, web build) passes with zero errors/warnings.
- [x] 5.5 ADR 0003 static audit on `views/NotesView.svelte` and `components/notes/`: `rg -n "#000\b|#000000|backdrop-filter|font-size:\s*(\d|1[0-2])px|text-transform:\s*uppercase"` returns nothing; no violet hex/hsl.
- [x] 5.6 Playwright (ad-hoc script, not committed; `pnpm dev:desktop` → http://localhost:1420, web-fallback demo data), screenshots in **dark and light** at **1280×720**, **1440×900** and **800×900**:
  - default layout (AC-1): no tab bar/inspector/graph/split/toolbar; text column centered;
  - list sort + search `altyapı` + `Sabitler` + no-match state (AC-2, AC-3);
  - `Yeni not` → title focused → type → Enter → body focused → status `Kaydediliyor…` → `Kaydedildi`, no global banner (AC-4, AC-5);
  - edit note A, click note B within 900 ms, re-open A → A's text persisted, B untouched (AC-5);
  - read mode with checklist toggle, code `Kopyala`, XSS note content escaped (AC-6);
  - focus mode on/off (AC-7); delete → confirm modal → cancel → delete → next note selected (AC-8);
  - Settings → simulated offline → Notes read-only, writes disabled, `Salt okunur` (AC-9);
  - Ctrl+K note hit opens note; dashboard quick note appears in list (AC-10);
  - keyboard-only pass with visible focus rings (AC-11).
- [x] 5.7 Attach screenshots to the MN-93 issue via `multica issue comment add --attachment`, then move the issue to `auto_review` with the PR link.
