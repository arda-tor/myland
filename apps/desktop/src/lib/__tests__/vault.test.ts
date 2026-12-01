import { describe, expect, it } from 'vitest';
import { OfflineReadOnlyError, WebFallbackMyLandClient } from '../api/index.js';
import {
  buildFolderTree,
  buildKnowledgeGraph,
  computeBacklinks,
  computeNoteStats,
  computeOutgoingLinks,
  extractOutline,
  extractWikiLinks,
  normalizeFolderPath,
  resolveNoteByTitle,
  toggleMarkdownChecklistLine,
  validateFolderPath,
} from '../utils/vault.js';

describe('Obsidian Vault utilities', () => {
  it('extracts wiki-links with and without aliases while ignoring fenced code blocks', () => {
    const md = [
      'Bkz. [[MyLand VPS Yedekleme Planı]] ve [[Sunucu Kurtarma Kontrol Listesi|Kurtarma]].',
      '```md',
      '[[Kod Icindekini Yoksay]]',
      '```',
      'Eksik: [[Ev Ağ Diyagramı]].',
    ].join('\n');

    const links = extractWikiLinks(md);
    expect(links).toHaveLength(3);
    expect(links[0].target).toBe('MyLand VPS Yedekleme Planı');
    expect(links[0].alias).toBeNull();
    expect(links[1].target).toBe('Sunucu Kurtarma Kontrol Listesi');
    expect(links[1].alias).toBe('Kurtarma');
    expect(links[1].displayText).toBe('Kurtarma');
    expect(links[2].target).toBe('Ev Ağ Diyagramı');
  });

  it('resolves Turkish titles, computes backlinks, outgoing links, and outline slugs', async () => {
    const client = new WebFallbackMyLandClient();
    const notes = await client.listNotes();
    expect(notes).toHaveLength(8);

    const backupNote = resolveNoteByTitle(notes, 'myland vps yedekleme planı');
    expect(backupNote?.title).toBe('MyLand VPS Yedekleme Planı');

    const backlinks = computeBacklinks(notes, backupNote);
    expect(backlinks.length).toBeGreaterThanOrEqual(3);
    expect(backlinks.some((b) => b.note.title === 'Sunucu Kurtarma Kontrol Listesi')).toBe(true);

    const outgoing = computeOutgoingLinks(notes, backupNote);
    expect(outgoing.some((o) => o.resolvedNote !== null)).toBe(true);
    expect(outgoing.some((o) => o.target === 'Ev Ağ Diyagramı' && o.resolvedNote === null)).toBe(
      true
    );

    const outline = extractOutline('# Başlık\n## Otomatik Akış\n### Yedekleme Komutu\n## Otomatik Akış');
    expect(outline.map((h) => h.slug)).toEqual([
      'h-baslik',
      'h-otomatik-akis',
      'h-yedekleme-komutu',
      'h-otomatik-akis-2',
    ]);
  });

  it('builds nested folder trees, validates folder paths, and constructs deterministic knowledge graph', async () => {
    const client = new WebFallbackMyLandClient();
    const notes = await client.listNotes();

    const tree = buildFolderTree(notes, ['Projeler/Arşiv']);
    const infra = tree.folders.find((f) => f.path === 'Altyapı');
    expect(infra).toBeDefined();
    expect(infra?.children.some((c) => c.path === 'Altyapı/Sunucu')).toBe(true);
    expect(infra?.totalNoteCount).toBe(3);
    expect(tree.rootNotes.length).toBe(1);
    expect(tree.allFolderPaths).toContain('Projeler/Arşiv');

    expect(normalizeFolderPath(' Altyapı/Sunucu ')).toBe('Altyapı/Sunucu');
    expect(normalizeFolderPath('   ')).toBeNull();
    expect(validateFolderPath('../etc')).not.toBeNull();
    expect(validateFolderPath('a\\b')).not.toBeNull();
    expect(validateFolderPath('a//b')).not.toBeNull();

    const fullGraph = buildKnowledgeGraph(notes, notes[0].id, { mode: 'full' });
    expect(fullGraph.nodes.length).toBeGreaterThanOrEqual(8);
    expect(fullGraph.edges.some((e) => e.kind === 'wikilink')).toBe(true);
    expect(fullGraph.nodes.some((n) => n.missing)).toBe(true);

    const miniGraph = buildKnowledgeGraph(notes, notes[0].id, { mode: 'mini' });
    expect(miniGraph.nodes.some((n) => n.id === notes[0].id)).toBe(true);
    expect(miniGraph.nodes.length).toBeLessThanOrEqual(fullGraph.nodes.length);
  });

  it('computes stats, toggles checklists, and blocks note folder writes when offline', async () => {
    const stats = computeNoteStats('Bir iki üç dört beş.');
    expect(stats.words).toBe(5);
    expect(stats.readingMinutes).toBe(1);

    const toggled = toggleMarkdownChecklistLine('- [ ] Birinci\n- [x] İkinci', 0);
    expect(toggled).toBe('- [x] Birinci\n- [x] İkinci');
    expect(toggleMarkdownChecklistLine(toggled, 1)).toBe('- [x] Birinci\n- [ ] İkinci');

    const client = new WebFallbackMyLandClient();
    const folderHits = await client.universalSearch('Altyapı');
    expect(folderHits.length).toBeGreaterThan(0);

    await client.setSimulatedOffline(true);
    await expect(
      client.createNote({
        title: 'Offline klasörlü not',
        content_markdown: 'Test',
        tags: [],
        folder: 'Kişisel',
      })
    ).rejects.toBeInstanceOf(OfflineReadOnlyError);
  });

  it('preserves open note tabs in MyLandAppStore across route switches and prunes deleted notes', async () => {
    const { MyLandAppStore } = await import('../state/appStore.svelte.js');
    const store = new MyLandAppStore(new WebFallbackMyLandClient());
    await store.initialize();

    const [first, second] = store.notes;
    store.openNoteTab(first.id);
    store.openNoteTab(second.id);
    expect(store.openNoteIds).toEqual([first.id, second.id]);

    // Switch away and back — open tabs stay intact
    store.navigate('dashboard');
    store.navigate('settings');
    store.navigate('notes');
    expect(store.openNoteIds).toEqual([first.id, second.id]);

    // Deleting a note prunes it from openNoteIds automatically
    await store.deleteNote(second.id);
    expect(store.openNoteIds).not.toContain(second.id);
  });
});
