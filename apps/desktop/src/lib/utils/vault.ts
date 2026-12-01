import type { Note } from '../api/client.js';

export interface WikiLinkRef {
  raw: string;
  target: string;
  alias: string | null;
  displayText: string;
  lineIndex: number;
}

export interface BacklinkEntry {
  note: Note;
  snippet: string;
  lineNumber: number;
}

export interface OutgoingLinkEntry {
  target: string;
  displayText: string;
  resolvedNote: Note | null;
}

export interface OutlineHeading {
  level: 1 | 2 | 3;
  text: string;
  slug: string;
  lineIndex: number;
}

export interface FolderTreeNode {
  name: string;
  path: string;
  children: FolderTreeNode[];
  notes: Note[];
  totalNoteCount: number;
}

export interface FolderTreeResult {
  folders: FolderTreeNode[];
  rootNotes: Note[];
  allFolderPaths: string[];
}

export interface GraphNode {
  id: string;
  title: string;
  folder: string | null;
  tags: string[];
  pinned: boolean;
  missing: boolean;
  degree: number;
  x: number;
  y: number;
}

export interface GraphEdge {
  id: string;
  source: string;
  target: string;
  kind: 'wikilink' | 'tag';
  label?: string;
}

export interface KnowledgeGraphData {
  nodes: GraphNode[];
  edges: GraphEdge[];
  width: number;
  height: number;
}

export interface GraphFilters {
  folder?: string | null;
  tag?: string | null;
  includeOrphans?: boolean;
  includeTagEdges?: boolean;
  mode?: 'mini' | 'full';
}

export interface NoteStats {
  words: number;
  chars: number;
  readingMinutes: number;
}

/**
 * Normalizes a folder path into a safe, clean slash-delimited string or null.
 * Rejects traversal (`..`), backslashes, and empty segments.
 */
export function normalizeFolderPath(raw: string | null | undefined): string | null {
  if (!raw) return null;
  const trimmed = raw.trim().replace(/^\/+|\/+$/g, '');
  if (!trimmed) return null;
  if (trimmed.includes('..') || trimmed.includes('\\') || trimmed.includes('//')) {
    return null;
  }
  const segments = trimmed
    .split('/')
    .map((s) => s.trim())
    .filter(Boolean);
  if (segments.length === 0) return null;
  const joined = segments.join('/');
  return joined.length <= 120 ? joined : joined.slice(0, 120);
}

/**
 * Validates a folder path input and returns an error string when invalid.
 */
export function validateFolderPath(raw: string): string | null {
  const trimmed = raw.trim();
  if (!trimmed) return null;
  if (trimmed.length > 120) {
    return 'Klasör yolu en fazla 120 karakter olabilir.';
  }
  if (trimmed.includes('..') || trimmed.includes('\\')) {
    return 'Klasör yolunda ".." veya ters eğik çizgi kullanılamaz.';
  }
  if (trimmed.startsWith('/') || trimmed.endsWith('/') || trimmed.includes('//')) {
    return 'Klasör yolu "/" ile başlayamaz, bitemez ve ardışık "//" içeremez.';
  }
  return null;
}

/**
 * Generates deterministic URL/DOM-safe heading slugs supporting Turkish characters.
 */
export function slugifyHeading(text: string): string {
  const trMap: Record<string, string> = {
    ç: 'c',
    ğ: 'g',
    ı: 'i',
    İ: 'i',
    ö: 'o',
    ş: 's',
    ü: 'u',
    Ç: 'c',
    Ğ: 'g',
    Ö: 'o',
    Ş: 's',
    Ü: 'u',
  };

  const replaced = text
    .trim()
    .split('')
    .map((ch) => trMap[ch] ?? ch)
    .join('')
    .toLowerCase();

  const slug = replaced
    .replace(/[^a-z0-9\s-]/g, '')
    .replace(/\s+/g, '-')
    .replace(/-+/g, '-')
    .replace(/^-|-$/g, '');

  return slug || 'bolum';
}

/**
 * Extracts all `[[Target]]` and `[[Target|Alias]]` wiki-links outside fenced code blocks.
 */
export function extractWikiLinks(markdown: string): WikiLinkRef[] {
  const lines = markdown.split(/\r?\n/);
  const refs: WikiLinkRef[] = [];
  let inFence = false;

  for (let lineIndex = 0; lineIndex < lines.length; lineIndex += 1) {
    const line = lines[lineIndex];
    if (line.trim().startsWith('```')) {
      inFence = !inFence;
      continue;
    }
    if (inFence) continue;

    const pattern = /\[\[([^\]|\n]+?)(?:\|([^\]\n]+?))?\]\]/g;
    let match: RegExpExecArray | null = pattern.exec(line);
    while (match !== null) {
      const target = match[1].trim();
      const alias = match[2] ? match[2].trim() : null;
      if (target.length > 0) {
        refs.push({
          raw: match[0],
          target,
          alias,
          displayText: alias || target,
          lineIndex,
        });
      }
      match = pattern.exec(line);
    }
  }
  return refs;
}

/**
 * Resolves a note by exact title match using case-insensitive Turkish locale collation.
 */
export function resolveNoteByTitle(notes: readonly Note[], target: string): Note | null {
  const normalizedTarget = target.trim().toLocaleLowerCase('tr-TR');
  if (!normalizedTarget) return null;
  return (
    notes.find((note) => note.title.trim().toLocaleLowerCase('tr-TR') === normalizedTarget) ?? null
  );
}

/**
 * Computes all notes that link to `activeNote` via `[[Title]]` or `[[Title|Alias]]`.
 */
export function computeBacklinks(notes: readonly Note[], activeNote: Note | null): BacklinkEntry[] {
  if (!activeNote) return [];
  const activeKey = activeNote.title.trim().toLocaleLowerCase('tr-TR');
  const results: BacklinkEntry[] = [];

  for (const candidate of notes) {
    if (candidate.id === activeNote.id) continue;
    const links = extractWikiLinks(candidate.content_markdown);
    const matching = links.find(
      (link) => link.target.trim().toLocaleLowerCase('tr-TR') === activeKey
    );
    if (matching) {
      const lines = candidate.content_markdown.split(/\r?\n/);
      const rawLine = (lines[matching.lineIndex] ?? '').trim();
      const snippet = rawLine.length > 110 ? `${rawLine.slice(0, 109)}…` : rawLine;
      results.push({
        note: candidate,
        snippet,
        lineNumber: matching.lineIndex + 1,
      });
    }
  }

  return results.sort((a, b) => b.note.updated_at.localeCompare(a.note.updated_at));
}

/**
 * Computes unique outgoing wiki-links from `activeNote`, marking resolved vs missing targets.
 */
export function computeOutgoingLinks(
  notes: readonly Note[],
  activeNote: Note | null
): OutgoingLinkEntry[] {
  if (!activeNote) return [];
  const links = extractWikiLinks(activeNote.content_markdown);
  const seen = new Set<string>();
  const entries: OutgoingLinkEntry[] = [];

  for (const link of links) {
    const key = link.target.toLocaleLowerCase('tr-TR');
    if (seen.has(key)) continue;
    seen.add(key);
    entries.push({
      target: link.target,
      displayText: link.displayText,
      resolvedNote: resolveNoteByTitle(notes, link.target),
    });
  }

  return entries;
}

/**
 * Extracts `H1`/`H2`/`H3` headings with deterministic, collision-free slugs matching `markdown.ts`.
 */
export function extractOutline(markdown: string): OutlineHeading[] {
  const lines = markdown.split(/\r?\n/);
  const headings: OutlineHeading[] = [];
  const slugCounts = new Map<string, number>();
  let inFence = false;

  for (let lineIndex = 0; lineIndex < lines.length; lineIndex += 1) {
    const line = lines[lineIndex].trim();
    if (line.startsWith('```')) {
      inFence = !inFence;
      continue;
    }
    if (inFence) continue;

    const match = /^(#{1,3})\s+(.+)$/.exec(line);
    if (!match) continue;
    const level = match[1].length as 1 | 2 | 3;
    const text = match[2].trim();
    const baseSlug = slugifyHeading(text);
    const seen = slugCounts.get(baseSlug) ?? 0;
    slugCounts.set(baseSlug, seen + 1);
    const slug = seen === 0 ? `h-${baseSlug}` : `h-${baseSlug}-${seen + 1}`;

    headings.push({ level, text, slug, lineIndex });
  }
  return headings;
}

/**
 * Builds a deterministic nested folder tree from notes and user-created empty folders.
 */
export function buildFolderTree(
  notes: readonly Note[],
  extraFolders: readonly string[] = []
): FolderTreeResult {
  const folderMap = new Map<string, FolderTreeNode>();
  const rootNotes: Note[] = [];

  const ensureFolder = (folderPath: string): FolderTreeNode => {
    const existing = folderMap.get(folderPath);
    if (existing) return existing;

    const parts = folderPath.split('/');
    const name = parts[parts.length - 1];
    const node: FolderTreeNode = {
      name,
      path: folderPath,
      children: [],
      notes: [],
      totalNoteCount: 0,
    };
    folderMap.set(folderPath, node);

    if (parts.length > 1) {
      const parentPath = parts.slice(0, -1).join('/');
      const parent = ensureFolder(parentPath);
      if (!parent.children.some((c) => c.path === folderPath)) {
        parent.children.push(node);
      }
    }
    return node;
  };

  for (const extra of extraFolders) {
    const normalized = normalizeFolderPath(extra);
    if (normalized) {
      ensureFolder(normalized);
    }
  }

  for (const note of notes) {
    const normalized = normalizeFolderPath(note.folder);
    if (!normalized) {
      rootNotes.push(note);
    } else {
      const folderNode = ensureFolder(normalized);
      folderNode.notes.push(note);
    }
  }

  const sortNotes = (arr: Note[]): void => {
    arr.sort((a, b) => {
      if (a.pinned !== b.pinned) return a.pinned ? -1 : 1;
      return b.updated_at.localeCompare(a.updated_at);
    });
  };

  sortNotes(rootNotes);

  const finalizeNode = (node: FolderTreeNode): number => {
    sortNotes(node.notes);
    node.children.sort((a, b) => a.name.localeCompare(b.name, 'tr'));
    let total = node.notes.length;
    for (const child of node.children) {
      total += finalizeNode(child);
    }
    node.totalNoteCount = total;
    return total;
  };

  const topLevelFolders = Array.from(folderMap.values())
    .filter((node) => !node.path.includes('/'))
    .sort((a, b) => a.name.localeCompare(b.name, 'tr'));

  for (const folder of topLevelFolders) {
    finalizeNode(folder);
  }

  const allFolderPaths = Array.from(folderMap.keys()).sort((a, b) => a.localeCompare(b, 'tr'));

  return {
    folders: topLevelFolders,
    rootNotes,
    allFolderPaths,
  };
}

/**
 * Builds deterministic interactive SVG Knowledge Graph data for both `mini` (local ego)
 * and `full` (vault-wide) modes.
 */
export function buildKnowledgeGraph(
  notes: readonly Note[],
  activeNoteId?: string | null,
  filters: GraphFilters = {}
): KnowledgeGraphData {
  const mode = filters.mode ?? 'full';
  const includeOrphans = filters.includeOrphans ?? true;
  const includeTagEdges = filters.includeTagEdges ?? true;

  const filteredNotes = notes.filter((note) => {
    if (filters.folder) {
      const nf = normalizeFolderPath(note.folder);
      if (!nf || (nf !== filters.folder && !nf.startsWith(`${filters.folder}/`))) {
        return false;
      }
    }
    if (filters.tag && !note.tags.includes(filters.tag)) {
      return false;
    }
    return true;
  });

  const nodeMap = new Map<string, GraphNode>();
  for (const note of filteredNotes) {
    nodeMap.set(note.id, {
      id: note.id,
      title: note.title,
      folder: note.folder,
      tags: note.tags,
      pinned: note.pinned,
      missing: false,
      degree: 0,
      x: 0,
      y: 0,
    });
  }

  const edges: GraphEdge[] = [];
  const edgeKeys = new Set<string>();

  for (const note of filteredNotes) {
    const links = extractWikiLinks(note.content_markdown);
    for (const link of links) {
      const targetNote = resolveNoteByTitle(filteredNotes, link.target);
      if (targetNote && targetNote.id !== note.id) {
        const key = `wl:${note.id}->${targetNote.id}`;
        if (!edgeKeys.has(key)) {
          edgeKeys.add(key);
          edges.push({
            id: key,
            source: note.id,
            target: targetNote.id,
            kind: 'wikilink',
          });
        }
      } else if (!resolveNoteByTitle(notes, link.target)) {
        const missingId = `missing:${link.target.toLocaleLowerCase('tr-TR')}`;
        if (!nodeMap.has(missingId)) {
          nodeMap.set(missingId, {
            id: missingId,
            title: link.target,
            folder: null,
            tags: [],
            pinned: false,
            missing: true,
            degree: 0,
            x: 0,
            y: 0,
          });
        }
        const key = `wl:${note.id}->${missingId}`;
        if (!edgeKeys.has(key)) {
          edgeKeys.add(key);
          edges.push({
            id: key,
            source: note.id,
            target: missingId,
            kind: 'wikilink',
          });
        }
      }
    }
  }

  if (includeTagEdges) {
    for (let i = 0; i < filteredNotes.length; i += 1) {
      for (let j = i + 1; j < filteredNotes.length; j += 1) {
        const a = filteredNotes[i];
        const b = filteredNotes[j];
        const sharedTag = a.tags.find((tag) => b.tags.includes(tag));
        if (sharedTag) {
          const hasWikiEdge =
            edgeKeys.has(`wl:${a.id}->${b.id}`) || edgeKeys.has(`wl:${b.id}->${a.id}`);
          if (!hasWikiEdge) {
            const key = `tag:${a.id}<->${b.id}`;
            if (!edgeKeys.has(key)) {
              edgeKeys.add(key);
              edges.push({
                id: key,
                source: a.id,
                target: b.id,
                kind: 'tag',
                label: `#${sharedTag}`,
              });
            }
          }
        }
      }
    }
  }

  // Compute node degrees
  for (const edge of edges) {
    const src = nodeMap.get(edge.source);
    const dst = nodeMap.get(edge.target);
    if (src) src.degree += 1;
    if (dst) dst.degree += 1;
  }

  let selectedNodes = Array.from(nodeMap.values());
  let selectedEdges = edges;

  if (mode === 'mini' && activeNoteId && nodeMap.has(activeNoteId)) {
    const neighborIds = new Set<string>([activeNoteId]);
    for (const edge of edges) {
      if (edge.source === activeNoteId) neighborIds.add(edge.target);
      if (edge.target === activeNoteId) neighborIds.add(edge.source);
    }
    selectedNodes = selectedNodes.filter((n) => neighborIds.has(n.id));
    selectedEdges = edges.filter(
      (e) => neighborIds.has(e.source) && neighborIds.has(e.target)
    );
  } else if (!includeOrphans) {
    const connectedIds = new Set<string>();
    for (const edge of edges) {
      connectedIds.add(edge.source);
      connectedIds.add(edge.target);
    }
    selectedNodes = selectedNodes.filter(
      (n) => connectedIds.has(n.id) || n.id === activeNoteId
    );
  }

  // Deterministic radial + force-relaxed layout (zero Math.random)
  const width = mode === 'mini' ? 260 : 840;
  const height = mode === 'mini' ? 196 : 520;
  const cx = width / 2;
  const cy = height / 2;

  selectedNodes.sort((a, b) => {
    if (a.id === activeNoteId) return -1;
    if (b.id === activeNoteId) return 1;
    if (b.degree !== a.degree) return b.degree - a.degree;
    return a.title.localeCompare(b.title, 'tr');
  });

  if (mode === 'mini') {
    const centerNode = selectedNodes.find((n) => n.id === activeNoteId) ?? selectedNodes[0];
    const outer = selectedNodes.filter((n) => n.id !== centerNode?.id);
    if (centerNode) {
      centerNode.x = cx;
      centerNode.y = cy;
    }
    const rx = width * 0.27;
    const ry = height * 0.29;
    outer.forEach((node, idx) => {
      const angle = (idx / Math.max(1, outer.length)) * Math.PI * 2 - Math.PI / 2;
      node.x = Math.round(cx + Math.cos(angle) * rx);
      node.y = Math.round(cy + Math.sin(angle) * ry);
    });
  } else {
    const rx = width * 0.35;
    const ry = height * 0.34;
    selectedNodes.forEach((node, idx) => {
      if (idx === 0 && selectedNodes.length > 3) {
        node.x = cx;
        node.y = cy;
      } else {
        const ringIdx = selectedNodes.length > 3 ? idx - 1 : idx;
        const ringTotal = Math.max(1, selectedNodes.length > 3 ? selectedNodes.length - 1 : selectedNodes.length);
        const angle = (ringIdx / ringTotal) * Math.PI * 2 - Math.PI / 2;
        const scale = ringIdx % 2 === 0 ? 1 : 0.72;
        node.x = Math.round(cx + Math.cos(angle) * rx * scale);
        node.y = Math.round(cy + Math.sin(angle) * ry * scale);
      }
    });

    // Light deterministic relaxation iterations for balanced spacing
    const byId = new Map(selectedNodes.map((n) => [n.id, n]));
    for (let iter = 0; iter < 18; iter += 1) {
      const disp = new Map<string, { dx: number; dy: number }>();
      for (const n of selectedNodes) {
        disp.set(n.id, { dx: 0, dy: 0 });
      }
      for (let i = 0; i < selectedNodes.length; i += 1) {
        for (let j = i + 1; j < selectedNodes.length; j += 1) {
          const a = selectedNodes[i];
          const b = selectedNodes[j];
          const dx = a.x - b.x;
          const dy = a.y - b.y;
          const dist = Math.max(24, Math.hypot(dx, dy));
          const repulse = 1400 / dist;
          const ux = dx / dist;
          const uy = dy / dist;
          const da = disp.get(a.id);
          const db = disp.get(b.id);
          if (da && db) {
            da.dx += ux * repulse;
            da.dy += uy * repulse;
            db.dx -= ux * repulse;
            db.dy -= uy * repulse;
          }
        }
      }
      for (const edge of selectedEdges) {
        const a = byId.get(edge.source);
        const b = byId.get(edge.target);
        if (!a || !b) continue;
        const dx = b.x - a.x;
        const dy = b.y - a.y;
        const dist = Math.max(1, Math.hypot(dx, dy));
        const targetDist = edge.kind === 'wikilink' ? 135 : 175;
        const pull = (dist - targetDist) * 0.08;
        const ux = dx / dist;
        const uy = dy / dist;
        const da = disp.get(a.id);
        const db = disp.get(b.id);
        if (da && db) {
          da.dx += ux * pull;
          da.dy += uy * pull;
          db.dx -= ux * pull;
          db.dy -= uy * pull;
        }
      }
      for (const n of selectedNodes) {
        const d = disp.get(n.id);
        if (!d) continue;
        n.x = Math.round(Math.max(58, Math.min(width - 58, n.x + Math.max(-18, Math.min(18, d.dx * 0.25)))));
        n.y = Math.round(Math.max(46, Math.min(height - 46, n.y + Math.max(-18, Math.min(18, d.dy * 0.25)))));
      }
    }
  }

  return {
    nodes: selectedNodes,
    edges: selectedEdges,
    width,
    height,
  };
}

/**
 * Computes word count, character count, and estimated reading time in minutes.
 */
export function computeNoteStats(markdown: string): NoteStats {
  const chars = markdown.length;
  const trimmed = markdown.trim();
  const words = trimmed ? trimmed.split(/\s+/).length : 0;
  const readingMinutes = words === 0 ? 0 : Math.max(1, Math.ceil(words / 200));
  return { words, chars, readingMinutes };
}

/**
 * Toggles a Markdown checklist line (`- [ ]` <-> `- [x]`) at the given 0-based line index.
 */
export function toggleMarkdownChecklistLine(markdown: string, lineIndex: number): string {
  const lines = markdown.split(/\r?\n/);
  if (lineIndex < 0 || lineIndex >= lines.length) {
    return markdown;
  }
  const line = lines[lineIndex];
  if (/^(\s*[-*]\s+)\[ \](\s+.*)$/.test(line)) {
    lines[lineIndex] = line.replace(/^(\s*[-*]\s+)\[ \](\s+.*)$/, '$1[x]$2');
  } else if (/^(\s*[-*]\s+)\[[xX]\](\s+.*)$/.test(line)) {
    lines[lineIndex] = line.replace(/^(\s*[-*]\s+)\[[xX]\](\s+.*)$/, '$1[ ]$2');
  }
  return lines.join('\n');
}
