## Why

The current Notes / Knowledge Vault screen in `apps/desktop` (`NotesView.svelte` + `VaultExplorer`, `VaultEditor`, `VaultInspector`, `KnowledgeGraph`) feels overwhelming and unattractive (user feedback on MN-93). It opens up to 5 simultaneous columns, stacks 6 toolbar layers (tab bar, 9-button action bar, open properties form, 10-button Markdown toolbar, status bar) above the text, uses a boxed IDE/form look, needs a manual "Kaydet" flow, and deletes a note on a single click with no confirmation. The user approved rebuilding the Notes experience from scratch.

Related issue: MN-93.

## Revision 2 (2026-12-03)

The first implementation (PR #1) was rejected by the user as "too standard, not clean to read, cramped". Revision 2 keeps the data layer (quiet store writes, per-note autosave, delete confirmation, offline guard) and replaces the presentation: notes open as a **rendered live document** edited block by block (no raw Markdown by default), the Notes route goes **full-bleed** with the app sidebar shown as a rail below 1440px, the list gets date grouping and custom filter popovers instead of native form controls, and the document gets a dedicated editorial typography system (40px title, 18px/1.75 body, 720px column). Still no new dependency and no backend change.

## What Changes

- **BREAKING (UI only):** Remove the 3-pane vault UI: `VaultExplorer.svelte`, `VaultEditor.svelte`, `VaultInspector.svelte`, `KnowledgeGraph.svelte`, the open-note tab bar, backlinks/outgoing/outline/graph panels, and the default split editor.
- Rebuild `NotesView.svelte` as a **two-region layout**: a collapsible **note list** (search, `Tümü` / `Sabitler`, one folder/tag filter, "Yeni not", clean preview rows) and a centered **editorial note canvas** (one quiet action strip, borderless title, one-line inline meta row, `~70ch` single text column, `Yaz` / `Oku` toggle, optional on-demand formatting strip, focus mode).
- Replace manual save with **debounced autosave** (900 ms) + `Ctrl/Cmd+S` immediate save + flush on note switch / view leave, with a quiet save-status indicator instead of the global notice banner.
- Add **delete confirmation** via `@myland/ui` `Modal`.
- Add a **silent note write path** in `MyLandAppStore` (no banner, no full 8-endpoint refresh on every keystroke save) and remove the now-unused tab state (`openNoteIds`, `openNoteTab`, `closeNoteTab`).
- Replace Obsidian-specific helpers in `lib/utils/vault.ts` with a small `lib/notes/` module (list filtering/sorting/preview, draft patch building, autosave controller, Markdown edit helpers) and update unit tests.
- Keep the XSS-safe renderer (`lib/utils/markdown.ts`), including checklists, code copy and `[[Wiki]]` links (resolved links open the note; no graph/backlinks panel).

## Non-goals

- No backend change: `/api/v1/notes`, PostgreSQL schema, `crates/myland-core`, `crates/myland-local`, Tauri commands stay as-is.
- No knowledge graph, no multi-tab browsing, no backlinks panel.
- No media upload, version history, sharing, trash screen, slash menu, export.
- No offline write queue (ADR 0002: writes stay online-only).
- No new third-party editor dependency (plain `<textarea>` + existing renderer).

## Capabilities

### New Capabilities

- `notes-workspace`: The Notes screen behavior — two-region layout, note list (search/filter/sort/preview), editorial canvas (title, inline meta, write/read modes, formatting helpers, checklist + code copy + wiki links), focus mode, autosave and save status, delete confirmation, offline read-only behavior, integrations (Ctrl+K, Quick Capture, dashboard), responsive behavior, and ADR 0003 design-taste constraints.

### Modified Capabilities

_None — there are no existing OpenSpec specs in this repository (`openspec/specs/` is empty)._

## Impact

- **Code (`apps/desktop` only):** `src/views/NotesView.svelte` (rewrite), `src/components/notes/*` (4 files deleted, ~5 new), `src/lib/notes/*` (new), `src/lib/utils/vault.ts` (deleted; kept helpers moved), `src/lib/utils/markdown.ts` + `src/lib/api/webFallbackAdapter.ts` (import path update), `src/lib/state/appStore.svelte.ts` (silent note writes, quiet option, tab state removal), `src/lib/__tests__/vault.test.ts` → replaced by `notes*.test.ts`.
- **APIs / data:** None. Uses existing `listNotes` / `createNote` / `updateNote` / `deleteNote` and the existing `Note` / `UpdateNoteRequest` contracts (incl. `clear_folder`).
- **Dependencies:** None added. Uses `@myland/ui` (`Button`, `Modal`, `EmptyState`, `Input`) and tokens.
- **Risks:** autosave race conditions on fast note switching (mitigated by per-note pending queue + draft-is-source-of-truth rule); stale dashboard counters after silent saves (mitigated by one refresh when leaving the Notes view); loss of features some users may expect (graph/backlinks) — intentional per PRD.

## PR Strategy

PR Strategy: Standard PR — one branch, one PR against `main`, organized in logical commits (notes lib + store → components → NotesView wiring + legacy removal → tests/verification).
