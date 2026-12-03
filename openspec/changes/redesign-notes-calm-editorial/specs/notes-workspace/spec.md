## ADDED Requirements

### Requirement: Two-region notes layout

The Notes screen SHALL consist of at most two regions: a collapsible note list and a note canvas, filling the full width and height of the shell content area below the top bar (no surrounding card, page padding or 1320px content cap). It SHALL NOT render an open-note tab bar, an inspector, a knowledge graph, a split view or a persistent formatting toolbar.

#### Scenario: Default layout on a laptop viewport

- **WHEN** the user opens Notes (`G N`) at 1280×720 or 1440×900 with at least one note
- **THEN** only the note list and the note canvas are visible, edge to edge below the top bar
- **AND** the document column is centered with a maximum width of 720px and at least 48px free space on each side at 1280px

#### Scenario: No horizontal overflow

- **WHEN** a note contains a very long title, very long code lines or very long tags
- **THEN** the page does not scroll horizontally; long titles are truncated with an ellipsis in the list and code blocks scroll inside their own block

### Requirement: Compact app navigation on Notes

While the Notes route is active at viewport widths below 1440px, the main app sidebar SHALL render as its collapsed icon rail without changing the user's stored sidebar preference; leaving Notes SHALL restore the stored state.

#### Scenario: Rail on laptop widths

- **WHEN** the stored sidebar preference is expanded and the user opens Notes at 1280px
- **THEN** the app sidebar shows the icon rail
- **WHEN** the user navigates to the dashboard
- **THEN** the sidebar is expanded again and the stored preference is unchanged

### Requirement: Note list content and ordering

The note list SHALL show every non-deleted note as a borderless row with the title (or `Başlıksız not`), a 2-line plain-text preview with Markdown syntax removed, and a muted meta line with the relative date (`tabular-nums`) and folder name. Rows SHALL be grouped under sentence-case section labels in this order: `Sabitlenenler`, `Bugün`, `Dün`, `Son 7 gün`, `Bu ay`, `Daha eski`, omitting empty groups; within a group notes SHALL be ordered by `updated_at` descending.

#### Scenario: Grouping and sorting

- **WHEN** the vault contains pinned notes and unpinned notes updated today, yesterday and 40 days ago
- **THEN** the list shows `Sabitlenenler`, `Bugün`, `Dün`, `Daha eski` in that order, each newest-first, and pinned notes appear only under `Sabitlenenler`

#### Scenario: Clean preview

- **WHEN** a note's content starts with `# Başlık\n- [ ] **Görev** [[Diğer Not|Kısa]] ` + "`kod`"
- **THEN** the preview text contains `Başlık Görev Kısa kod` without `#`, `- [ ]`, `**`, `[[`, `|` or backticks

#### Scenario: Active row

- **WHEN** a note is open in the canvas
- **THEN** its row is visually marked as active and exposes `aria-current="true"`

### Requirement: Search and filtering

The list SHALL provide one search field (magnifier icon, no visible border until hover or focus) that filters by title, content, folder and tags, case-insensitively using Turkish locale rules, on every input. It SHALL provide filter chips `Tümü`, `Sabitler`, `Klasör` and `Etiket`; `Klasör` and `Etiket` SHALL open a custom popover listbox (not a native select) with keyboard support. When nothing matches, the list SHALL show `Eşleşen not bulunamadı` with a `Filtreleri temizle` action.

#### Scenario: Turkish case-insensitive search

- **WHEN** the user types `İSTANBUL` and a note's content contains `istanbul`
- **THEN** that note remains in the list

#### Scenario: Pinned scope

- **WHEN** the user selects `Sabitler`
- **THEN** only pinned notes are listed

#### Scenario: Folder or tag filter

- **WHEN** the user picks `Altyapı` from the `Klasör` popover
- **THEN** notes in `Altyapı` and its sub-folders are listed, others are hidden, and the chip reads `Altyapı` with a clear control
- **WHEN** the user picks `vps` from the `Etiket` popover
- **THEN** only notes tagged `vps` are listed

#### Scenario: No match

- **WHEN** no note matches the active search and filters
- **THEN** the list shows `Eşleşen not bulunamadı` and a `Filtreleri temizle` action that resets search and filters

### Requirement: One-click note creation

While online, the list header SHALL offer a `Yeni not` action that creates a note immediately, selects it and focuses the empty document title (placeholder `Başlıksız not`). Pressing `Enter` in the title SHALL start editing the first body block without inserting a newline in the title.

#### Scenario: Create and start typing

- **WHEN** the user clicks `Yeni not` while online
- **THEN** a note is created via the existing notes API, becomes active, and the title is focused and empty
- **WHEN** the user types a title and presses `Enter`
- **THEN** an empty body block is in edit state with the placeholder `Yazmaya başla…`

### Requirement: Editorial note canvas

The canvas SHALL render a thin document header, a borderless 40px bold title, a muted meta line (`#etiket` items, `Etiket ekle`, `Son düzenleme <tarih>`) and the body. Body text SHALL be 18px with line height 1.75 in a column of at most 720px. No properties form SHALL be shown.

#### Scenario: Canvas structure

- **WHEN** a note is active
- **THEN** one document header, the title, the meta line and the rendered body are shown and no form panel or form-styled input box is visible

#### Scenario: Document typography

- **WHEN** a note with headings, lists, a quote, a callout, a code block, a table and a checklist is shown
- **THEN** each uses a dedicated document style (custom list and checkbox markers, hairline table rules, `--surface` code background) with vertical spacing between blocks of at least 0.75em

### Requirement: Quiet document header

The document header SHALL contain only: the list toggle (focus mode) or `Notlar` back action on narrow screens, a folder breadcrumb (e.g. `Altyapı › Sunucu`, or `Klasör ekle` when none), the save status, a pin toggle and a `⋯` menu with `Klasörü değiştir`, `Etiketler`, `Markdown kaynağı`, `Not bilgileri` and `Sil`. Its icon actions SHALL be visually quiet (muted until hover or focus) while keeping 44px targets.

#### Scenario: Header contents

- **WHEN** a note is active while online
- **THEN** the header shows exactly the list toggle, breadcrumb, status, pin and `⋯`
- **AND** opening `⋯` shows `Klasörü değiştir`, `Etiketler`, `Markdown kaynağı`, `Not bilgileri` and `Sil`

### Requirement: Live document editing

The body SHALL open as a rendered document, never as a raw Markdown text box. Clicking or focusing a rendered block SHALL turn only that block into an editor showing its Markdown source with syntax markers dimmed and the caret at the clicked position (or the block end). Leaving the block SHALL render it again. Clicking checkboxes, links or copy buttons SHALL NOT enter edit state.

#### Scenario: Open a note

- **WHEN** the user opens a note containing headings, a checklist and a callout
- **THEN** all blocks are rendered and no `#`, `- [ ]` or `> [!` characters are visible

#### Scenario: Edit one block

- **WHEN** the user clicks inside a paragraph
- **THEN** only that paragraph shows its Markdown source with the caret at the clicked word, and the other blocks stay rendered
- **WHEN** the user presses `Escape`
- **THEN** the paragraph renders again and the change is scheduled for autosave

#### Scenario: Source fidelity

- **WHEN** the user edits one block and leaves it
- **THEN** the saved Markdown differs from the original only inside that block

### Requirement: Keyboard writing flow

While a block is edited, `Enter` SHALL split or continue the writing flow (new paragraph after paragraphs and headings, same marker in lists, ending a list on an empty item), `Shift+Enter` SHALL insert a line break, `Backspace` in an empty block SHALL remove it, `ArrowUp`/`ArrowDown` at the block edges SHALL move to the adjacent block, and `Ctrl/Cmd+B`, `Ctrl/Cmd+I`, `Ctrl/Cmd+E` SHALL toggle bold, italic and inline code.

#### Scenario: Continue a checklist

- **WHEN** the user is at the end of `- [ ] Süt al` and presses `Enter`
- **THEN** a new line `- [ ] ` is inserted with the caret after it
- **WHEN** the user presses `Enter` again on the empty item
- **THEN** the empty item is removed and a new paragraph block is edited

#### Scenario: Navigate between blocks

- **WHEN** the caret is on the last line of a block and the user presses `ArrowDown`
- **THEN** the next block enters edit state with the caret on its first line

#### Scenario: Remove an empty block

- **WHEN** the edited block is empty and the user presses `Backspace`
- **THEN** the block is removed and the previous block is edited with the caret at its end

### Requirement: Block type menu

The edited block SHALL show a quiet handle in the left gutter that opens a menu to convert the block to `Metin`, `Başlık 1`, `Başlık 2`, `Başlık 3`, `Madde listesi`, `Yapılacaklar`, `Alıntı` or `Kod bloğu`, preserving the block's text.

#### Scenario: Convert to checklist

- **WHEN** the user converts a two-line paragraph `Süt al\nEkmek al` to `Yapılacaklar`
- **THEN** the block source becomes `- [ ] Süt al\n- [ ] Ekmek al`

### Requirement: Markdown source mode

The `⋯` menu SHALL offer `Markdown kaynağı`, which replaces the document body with a single full-height plain-text editor of the whole Markdown using a monospace font; selecting it again (or `Belgeye dön`) SHALL return to the live document. The choice SHALL NOT persist across notes.

#### Scenario: Toggle source mode

- **WHEN** the user selects `Markdown kaynağı`
- **THEN** the whole note source is editable in one text area and changes are autosaved
- **WHEN** the user selects `Belgeye dön`
- **THEN** the rendered live document is shown again

### Requirement: Inline folder and tag editing

The folder SHALL be edited from the header breadcrumb (or `⋯ → Klasörü değiştir`) in a popover combobox of existing folders that also accepts a new path; tags SHALL be edited inline in the meta line or via `⋯ → Etiketler`. Invalid folder paths SHALL be rejected with a Turkish inline error, clearing the folder SHALL send `clear_folder: true`, and tags SHALL be trimmed, unique, 1–40 characters and at most 20 per note.

#### Scenario: Invalid folder path

- **WHEN** the user enters `../gizli` as folder
- **THEN** the field shows `Klasör yolunda ".." veya ters eğik çizgi kullanılamaz.`, is marked `aria-invalid="true"`, and no save request containing that folder is sent

#### Scenario: Clear folder

- **WHEN** the user clears the folder of a note that had folder `Kişisel`
- **THEN** the next save sends `clear_folder: true` and the note ends up without a folder

#### Scenario: Tag limits

- **WHEN** the user adds a duplicate tag or a 41-character tag or a 21st tag
- **THEN** the tag is not added and a short inline message explains why

### Requirement: Autosave and save status

While online, changes to the title, body, folder and tags of the active note SHALL be saved automatically 900 ms after the last change, and `Ctrl+S` / `Cmd+S` SHALL save pending changes immediately without opening the browser save dialog. Before the active note changes and when the Notes view is left, pending changes SHALL be flushed to the note they belong to. Saves SHALL NOT set the global notice banner.

#### Scenario: Debounced autosave

- **WHEN** the user types in the body and stops for 900 ms
- **THEN** exactly one update request is sent for that note with the changed fields, the status shows `Kaydediliyor…` then `Kaydedildi`, and no global notice banner appears

#### Scenario: Immediate save

- **WHEN** the user presses `Ctrl+S` with pending changes
- **THEN** the update request is sent without waiting for the debounce and the browser save dialog does not open

#### Scenario: Fast switching does not cross-write

- **WHEN** the user edits note A and selects note B within 900 ms
- **THEN** A's pending changes are saved to A, B's canvas shows B's stored content, and no request writes A's text into B or B's text into A

#### Scenario: Late response does not overwrite newer typing

- **WHEN** a save for note A is in flight and the user keeps typing in A
- **THEN** the response does not replace the editor contents, and the newer text is saved by a follow-up request after the in-flight one completes

#### Scenario: Empty title

- **WHEN** the user clears the title field and changes are saved
- **THEN** the request sends title `Başlıksız not` (never an empty title) while the field itself stays empty with the placeholder

#### Scenario: Save failure keeps the draft

- **WHEN** an autosave fails because of a network or server error
- **THEN** the editor keeps the user's text, the status shows `Kaydedilemedi` with `Tekrar dene`, and the next edit, `Ctrl+S` or `Tekrar dene` retries the save

### Requirement: Save status indicator

The canvas SHALL show a polite live save status for the active note: `Kaydediliyor…` while changes are pending or in flight, `Kaydedildi` after a successful save, `Kaydedilemedi` with a `Tekrar dene` action after a failure, and `Salt okunur` while offline.

#### Scenario: Status transitions

- **WHEN** the user edits the active note online
- **THEN** the status reads `Kaydediliyor…` until the save succeeds and then `Kaydedildi`
- **AND** the status element is announced politely to assistive technology

### Requirement: Interactive rendered blocks

Rendered blocks SHALL be rendered XSS-safely (raw HTML escaped, no script execution). Checklist items SHALL toggle on click while online and be saved immediately; offline they SHALL be disabled. Code blocks SHALL have a working `Kopyala` action. `[[Başlık]]` / `[[Başlık|Takma ad]]` links to existing notes SHALL open that note; links to missing notes SHALL render as non-interactive muted text.

#### Scenario: XSS payload

- **WHEN** a note contains `<script>alert(1)</script>` and `<img src=x onerror=alert(1)>`
- **THEN** the rendered document shows them as escaped text and no script or image element is created

#### Scenario: Checklist toggle

- **WHEN** the user clicks an unchecked `- [ ] Süt al` item online
- **THEN** the line becomes `- [x] Süt al`, an update request is sent immediately and the status shows `Kaydedildi` afterwards

#### Scenario: Code copy

- **WHEN** the user clicks `Kopyala` on a code block
- **THEN** the code text is written to the clipboard and the button briefly reads `Kopyalandı`

#### Scenario: Wiki link

- **WHEN** the user clicks `[[MyLand VPS Yedekleme Planı]]` and that note exists
- **THEN** pending changes are flushed and that note becomes active

### Requirement: Focus mode

The canvas SHALL provide a list toggle that hides the note list and lets the canvas take the full width with the text column still centered; toggling again SHALL restore the list. The state SHALL persist across sessions.

#### Scenario: Toggle focus mode

- **WHEN** the user activates the list toggle
- **THEN** the note list is hidden, the toggle exposes `aria-pressed="true"` and the label `Listeyi göster`
- **WHEN** the user activates it again
- **THEN** the list is visible again

### Requirement: Delete confirmation

Deleting a note SHALL only happen after explicit confirmation in a modal dialog titled `Not silinsin mi?` naming the note, with `Vazgeç` and `Notu sil` actions; focus moves into the dialog and no key press other than activating `Notu sil` deletes the note. After deletion the next note in the current visible list order (else the previous one, else none) SHALL become active and pending autosave for the deleted note SHALL be discarded.

#### Scenario: Confirm delete

- **WHEN** the user selects `Sil` from `⋯` and confirms with `Notu sil`
- **THEN** the note is deleted through the API, it disappears from the list, and the following note becomes active (or the empty state is shown when none remain)

#### Scenario: Cancel delete

- **WHEN** the user selects `Sil` and then `Vazgeç` or presses `Escape`
- **THEN** no delete request is sent and the note stays active

### Requirement: Offline read-only behavior

When the app is in `OfflineReadOnly` mode the Notes screen SHALL list, search, filter and read all cached notes, and SHALL disable note creation, title/body/folder/tag editing, pinning, checklist toggling, block editing, formatting, source mode and deletion. Blocks SHALL stay rendered and never enter edit state, and the save status SHALL read `Salt okunur`. No write request SHALL be attempted while offline.

#### Scenario: Offline browsing

- **WHEN** the app is offline read-only and the user opens Notes
- **THEN** all cached notes are listed and searchable, the active note is shown as a rendered document with no block entering edit state, `Yeni not`, pin, `Sil` and checklist inputs are disabled, and the status reads `Salt okunur`

#### Scenario: Going offline with unsaved changes

- **WHEN** connectivity drops while the active note has unsaved changes
- **THEN** the text stays visible in the canvas, the status shows `Kaydedilemedi`, and editing is locked until the app is online again

### Requirement: Empty states

The Notes screen SHALL show a calm empty state when the vault has no notes (`Henüz not yok` with an `İlk notunu oluştur` action while online) and SHALL never render an empty editor without a note.

#### Scenario: Empty vault

- **WHEN** the vault contains no notes (first use or the last note was deleted)
- **THEN** the canvas shows the empty state with `İlk notunu oluştur`, which behaves like `Yeni not`

### Requirement: MyLand integrations

Selecting a note from the `Ctrl+K` command palette, the dashboard, or a note created by dashboard Quick Capture SHALL open the Notes screen with that note active and visible in the list. If the Notes screen is already open and the note is hidden by the current filters, the filters SHALL be cleared.

#### Scenario: Open from Ctrl+K

- **WHEN** the user picks a note hit in `Ctrl+K`
- **THEN** Notes opens with that note active in the canvas and highlighted in the list

#### Scenario: Quick capture

- **WHEN** the user creates a note with dashboard `Hızlı not` and navigates to Notes
- **THEN** the new note is listed and openable

### Requirement: Responsive layout

At widths ≤ 900px the Notes screen SHALL show either the list or the canvas, not both; selecting a note SHALL show the canvas, and the canvas action strip SHALL offer a `Notlar` back action instead of the list toggle.

#### Scenario: Narrow screen navigation

- **WHEN** the viewport is 800px wide and the user taps a note in the list
- **THEN** the canvas replaces the list, and tapping `Notlar` returns to the list with no horizontal overflow

### Requirement: Design-taste and accessibility compliance

The Notes screen SHALL comply with ADR 0003 in both `dark` and `light` themes: only `@myland/ui` tokens; no violet or lavender hues (OKLCH 270°–330°); no `#000`; no `backdrop-filter`; at most two box levels; no text below 13px and body text of at least 16px; interactive targets of at least 44px; sentence-case Turkish labels; dates in `tabular-nums`; transitions of 120–200 ms disabled under `prefers-reduced-motion: reduce`.

#### Scenario: Style audit

- **WHEN** the new Notes source files are scanned
- **THEN** they contain no `#000`, no `backdrop-filter`, no `font-size` below 13px, no hard-coded violet colors, and no all-caps label text

### Requirement: Keyboard and assistive access

Every input on the Notes screen SHALL have a visible label or `aria-label`. All actions SHALL be reachable by keyboard with a visible `:focus-visible` ring, and the `⋯` menu SHALL support `ArrowUp`, `ArrowDown`, `Enter` and `Escape`.

#### Scenario: Keyboard-only use

- **WHEN** the user navigates with `Tab`, `Enter`, arrows and `Escape` only
- **THEN** they can search, open a note, edit title and body, open `⋯`, delete with confirmation and toggle focus mode, with a visible focus ring at every step

