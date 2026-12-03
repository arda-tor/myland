## ADDED Requirements

### Requirement: Two-region notes layout

The Notes screen SHALL consist of at most two regions: a collapsible note list and a note canvas. It SHALL NOT render an open-note tab bar, a persistent right-side inspector, a knowledge graph, a split editor/preview view, or a persistent multi-button Markdown toolbar.

#### Scenario: Default layout on a laptop viewport

- **WHEN** the user opens Notes (`G N`) at 1280×720 or 1440×900 with at least one note
- **THEN** only the note list and the note canvas are visible
- **AND** no tab bar, inspector, graph, split view or persistent formatting toolbar is rendered
- **AND** the canvas occupies the majority of the available content width and the text column is centered with a maximum width of about 70ch

#### Scenario: No horizontal overflow

- **WHEN** a note contains a very long title, very long code lines or very long tags
- **THEN** the page does not scroll horizontally; long titles are truncated with an ellipsis in the list and code blocks scroll inside their own block

### Requirement: Note list content and ordering

The note list SHALL show every non-deleted note as a row containing the title (or `Başlıksız not` when empty), a 1–2 line plain-text preview with Markdown syntax removed, a relative date rendered with `tabular-nums`, a pin marker when pinned, and at most two tag chips. Pinned notes SHALL be listed first; within each group notes SHALL be ordered by `updated_at` descending.

#### Scenario: Sorting

- **WHEN** the vault contains pinned and unpinned notes with different `updated_at`
- **THEN** all pinned notes appear before unpinned notes, each group ordered newest-first

#### Scenario: Clean preview

- **WHEN** a note's content starts with `# Başlık\n- [ ] **Görev** [[Diğer Not|Kısa]] ` + "`kod`"
- **THEN** the preview text contains `Başlık Görev Kısa kod` without `#`, `- [ ]`, `**`, `[[`, `|` or backticks

#### Scenario: Active row

- **WHEN** a note is open in the canvas
- **THEN** its row is visually marked as active and exposes `aria-current="true"`

### Requirement: Search and filtering

The list SHALL provide one search field that filters by title, content, folder and tags, case-insensitively using Turkish locale rules, updating on every input. It SHALL provide an `Tümü` / `Sabitler` scope switch and one optional filter selector listing existing folders and tags. When the filters match nothing, the list SHALL show `Eşleşen not bulunamadı` with a control that clears all filters.

#### Scenario: Turkish case-insensitive search

- **WHEN** the user types `İSTANBUL` and a note's content contains `istanbul`
- **THEN** that note remains in the list

#### Scenario: Pinned scope

- **WHEN** the user selects `Sabitler`
- **THEN** only pinned notes are listed

#### Scenario: Folder or tag filter

- **WHEN** the user selects folder `Altyapı`
- **THEN** notes in `Altyapı` and its sub-folders (e.g. `Altyapı/Sunucu`) are listed and others are hidden
- **WHEN** the user selects tag `vps`
- **THEN** only notes with the tag `vps` are listed

#### Scenario: No match

- **WHEN** no note matches the active search and filters
- **THEN** the list shows `Eşleşen not bulunamadı` and a `Filtreleri temizle` action that resets search, scope and filter

### Requirement: One-click note creation

While online, the list SHALL offer a primary `Yeni not` action that creates a note immediately, selects it, places it at the top of its group and focuses the canvas title field with an empty value and placeholder `Başlıksız not`. Pressing `Enter` in the title field SHALL move focus to the body editor without inserting a newline.

#### Scenario: Create and start typing

- **WHEN** the user clicks `Yeni not` while online
- **THEN** a note is created via the existing notes API, it becomes the active note, and the title field is focused and empty
- **WHEN** the user types a title and presses `Enter`
- **THEN** focus moves to the body editor at its start

### Requirement: Editorial note canvas

The canvas SHALL render, top to bottom: a single quiet action strip, a borderless page title using the `--t-h1` scale, one inline meta row (folder, tags, last updated date) and the body in one centered column about 65–72ch wide with line height 1.65–1.75 and body text of at least 16px. A separate properties form SHALL NOT be shown.

#### Scenario: Canvas structure

- **WHEN** a note is active
- **THEN** exactly one action strip is rendered above the title and no properties form panel is visible

### Requirement: Single action strip

The canvas action strip SHALL contain only: the list toggle (focus mode), the save status text, a `Yaz` / `Oku` toggle, a pin toggle, an `Aa` formatting toggle (write mode only) and a `⋯` menu with `Klasör`, `Etiketler`, `Not bilgileri` and `Sil`.

#### Scenario: Strip contents

- **WHEN** a note is active in write mode while online
- **THEN** the strip shows exactly the list toggle, status, `Yaz` / `Oku`, pin, `Aa` and `⋯`
- **AND** opening `⋯` shows `Klasör`, `Etiketler`, `Not bilgileri` and `Sil`

#### Scenario: Formatting on demand

- **WHEN** the user is in write mode and has not enabled `Aa`
- **THEN** no formatting buttons are visible
- **WHEN** the user enables `Aa`
- **THEN** a slim strip with `Başlık`, `Kalın`, `İtalik`, `Liste`, `Yapılacak`, `Kod` appears and each action edits the selection in the body editor
- **AND** `Ctrl/Cmd+B` and `Ctrl/Cmd+I` apply bold and italic in the body editor regardless of the strip state

#### Scenario: Write / read mode

- **WHEN** the user switches to `Oku`
- **THEN** the body is rendered with the safe Markdown renderer in the same centered column
- **AND** the chosen mode is remembered across note switches and app restarts; a newly created note always opens in `Yaz`

### Requirement: Inline folder and tag editing

Folder and tags SHALL be editable from the inline meta row (and from the matching `⋯` menu items, which focus those controls). Folder input SHALL suggest existing folders, SHALL reject paths containing `..`, `\`, `//`, a leading or trailing `/`, or more than 120 characters with a Turkish inline error, and clearing it SHALL send `clear_folder: true`. Tags SHALL be trimmed, de-duplicated, 1–40 characters each and at most 20 per note.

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

### Requirement: Interactive read mode

In read mode the body SHALL be rendered XSS-safely (raw HTML escaped, no script execution). Checklist items SHALL toggle on click while online and be saved immediately; offline they SHALL be disabled. Code blocks SHALL have a working `Kopyala` action. `[[Başlık]]` / `[[Başlık|Takma ad]]` links to existing notes SHALL open that note; links to missing notes SHALL render as non-interactive muted text.

#### Scenario: XSS payload

- **WHEN** a note contains `<script>alert(1)</script>` and `<img src=x onerror=alert(1)>`
- **THEN** read mode shows them as escaped text and no script or image element is created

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

When the app is in `OfflineReadOnly` mode the Notes screen SHALL list, search, filter and read all cached notes, and SHALL disable note creation, title/body/folder/tag editing, pinning, checklist toggling, formatting and deletion. The canvas SHALL open in read mode and the save status SHALL read `Salt okunur`. No write request SHALL be attempted while offline.

#### Scenario: Offline browsing

- **WHEN** the app is offline read-only and the user opens Notes
- **THEN** all cached notes are listed and searchable, the active note is shown in read mode, `Yeni not`, pin, `Sil` and checklist inputs are disabled, and the status reads `Salt okunur`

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
