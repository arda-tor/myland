<script lang="ts">
  import type { Note } from '../../lib/api/index.js';
  import { buildKnowledgeGraph, type GraphNode } from '../../lib/utils/vault.js';

  interface Props {
    notes: readonly Note[];
    activeNoteId?: string | null;
    mode?: 'mini' | 'full';
    allFolders?: readonly string[];
    allTags?: readonly string[];
    readOnly?: boolean;
    onSelectNote?: (noteId: string) => void;
    onCreateMissingNote?: (title: string) => void;
  }

  let {
    notes,
    activeNoteId = null,
    mode = 'mini',
    allFolders = [],
    allTags = [],
    readOnly = false,
    onSelectNote,
    onCreateMissingNote,
  }: Props = $props();

  let folderFilter = $state('');
  let tagFilter = $state('');
  let includeOrphans = $state(true);
  let includeTagEdges = $state(true);

  let hoveredNodeId = $state<string | null>(null);
  let zoom = $state(1);
  let panX = $state(0);
  let panY = $state(0);
  let customOffsets = $state<Record<string, { dx: number; dy: number }>>({});

  let svgEl = $state<SVGSVGElement | null>(null);
  let draggingNodeId = $state<string | null>(null);
  let panning = $state(false);
  let dragMoved = false;
  let dragStartClientX = 0;
  let dragStartClientY = 0;
  let dragOriginX = 0;
  let dragOriginY = 0;

  const graph = $derived(
    buildKnowledgeGraph(notes, activeNoteId, {
      mode,
      folder: mode === 'full' && folderFilter ? folderFilter : null,
      tag: mode === 'full' && tagFilter ? tagFilter : null,
      includeOrphans: mode === 'full' ? includeOrphans : true,
      includeTagEdges: mode === 'full' ? includeTagEdges : true,
    })
  );

  const positionedNodes = $derived.by(() =>
    graph.nodes.map((node) => {
      const offset = customOffsets[node.id];
      return offset
        ? { ...node, x: node.x + offset.dx, y: node.y + offset.dy }
        : node;
    })
  );

  const nodeById = $derived(new Map(positionedNodes.map((n) => [n.id, n])));

  const connectedToHovered = $derived.by(() => {
    if (!hoveredNodeId) return null;
    const set = new Set<string>([hoveredNodeId]);
    for (const edge of graph.edges) {
      if (edge.source === hoveredNodeId) set.add(edge.target);
      if (edge.target === hoveredNodeId) set.add(edge.source);
    }
    return set;
  });

  function nodeRadius(node: GraphNode): number {
    if (mode === 'mini') {
      return node.id === activeNoteId ? 8 : 6;
    }
    const base = node.id === activeNoteId ? 10 : 7;
    return Math.min(15, base + Math.min(5, node.degree));
  }

  function resetView(): void {
    zoom = 1;
    panX = 0;
    panY = 0;
    customOffsets = {};
  }

  function stepZoom(delta: number): void {
    zoom = Math.max(0.55, Math.min(2.2, Number((zoom + delta).toFixed(2))));
  }

  function handleSvgPointerDown(event: PointerEvent): void {
    if (mode !== 'full') return;
    if ((event.target as Element)?.closest('[data-graph-node]')) return;
    panning = true;
    dragMoved = false;
    dragStartClientX = event.clientX;
    dragStartClientY = event.clientY;
    dragOriginX = panX;
    dragOriginY = panY;
    svgEl?.setPointerCapture(event.pointerId);
  }

  function handleNodePointerDown(event: PointerEvent, node: GraphNode): void {
    if (mode !== 'full') return;
    event.stopPropagation();
    draggingNodeId = node.id;
    dragMoved = false;
    dragStartClientX = event.clientX;
    dragStartClientY = event.clientY;
    const existing = customOffsets[node.id] ?? { dx: 0, dy: 0 };
    dragOriginX = existing.dx;
    dragOriginY = existing.dy;
    svgEl?.setPointerCapture(event.pointerId);
  }

  function handleSvgPointerMove(event: PointerEvent): void {
    if (mode !== 'full') return;
    if (!panning && !draggingNodeId) return;

    const dxScreen = event.clientX - dragStartClientX;
    const dyScreen = event.clientY - dragStartClientY;
    if (Math.hypot(dxScreen, dyScreen) > 4) {
      dragMoved = true;
    }

    const rect = svgEl?.getBoundingClientRect();
    const scaleX = rect && rect.width > 0 ? graph.width / rect.width : 1;
    const scaleY = rect && rect.height > 0 ? graph.height / rect.height : 1;

    if (panning) {
      panX = dragOriginX + dxScreen * scaleX;
      panY = dragOriginY + dyScreen * scaleY;
    } else if (draggingNodeId) {
      const id = draggingNodeId;
      customOffsets = {
        ...customOffsets,
        [id]: {
          dx: dragOriginX + (dxScreen * scaleX) / zoom,
          dy: dragOriginY + (dyScreen * scaleY) / zoom,
        },
      };
    }
  }

  function handleSvgPointerUp(event: PointerEvent): void {
    if (panning || draggingNodeId) {
      panning = false;
      draggingNodeId = null;
      if (svgEl?.hasPointerCapture(event.pointerId)) {
        svgEl.releasePointerCapture(event.pointerId);
      }
    }
  }

  function handleNodeActivate(node: GraphNode): void {
    if (dragMoved) {
      dragMoved = false;
      return;
    }
    if (node.missing) {
      if (!readOnly) {
        onCreateMissingNote?.(node.title);
      }
      return;
    }
    onSelectNote?.(node.id);
  }

  function handleWheel(event: WheelEvent): void {
    if (mode !== 'full') return;
    event.preventDefault();
    stepZoom(event.deltaY < 0 ? 0.12 : -0.12);
  }

  function truncateLabel(text: string, maxLen: number): string {
    return text.length > maxLen ? `${text.slice(0, maxLen - 1)}…` : text;
  }

  function miniLabelAnchor(node: GraphNode): 'start' | 'middle' | 'end' {
    if (mode !== 'mini') return 'middle';
    if (node.x < graph.width * 0.36) return 'start';
    if (node.x > graph.width * 0.64) return 'end';
    return 'middle';
  }

  function miniLabelX(node: GraphNode): number {
    if (mode !== 'mini') return node.x;
    if (node.x < graph.width * 0.36) return Math.max(8, node.x - 10);
    if (node.x > graph.width * 0.64) return Math.min(graph.width - 8, node.x + 10);
    return node.x;
  }
</script>

<div class="graph-shell graph-shell--{mode}">
  {#if mode === 'full'}
    <div class="graph-toolbar">
      <div class="graph-filters">
        <div class="graph-filter-field">
          <label class="graph-label" for="graph-folder-filter">Klasör</label>
          <select id="graph-folder-filter" class="graph-select" bind:value={folderFilter}>
            <option value="">Tüm klasörler</option>
            {#each allFolders as folder (folder)}
              <option value={folder}>{folder}</option>
            {/each}
          </select>
        </div>

        <div class="graph-filter-field">
          <label class="graph-label" for="graph-tag-filter">Etiket</label>
          <select id="graph-tag-filter" class="graph-select" bind:value={tagFilter}>
            <option value="">Tüm etiketler</option>
            {#each allTags as tag (tag)}
              <option value={tag}>#{tag}</option>
            {/each}
          </select>
        </div>

        <button
          type="button"
          class="graph-toggle {includeOrphans ? 'graph-toggle--active' : ''}"
          aria-pressed={includeOrphans}
          onclick={() => (includeOrphans = !includeOrphans)}
        >
          Yetimler
        </button>

        <button
          type="button"
          class="graph-toggle {includeTagEdges ? 'graph-toggle--active' : ''}"
          aria-pressed={includeTagEdges}
          onclick={() => (includeTagEdges = !includeTagEdges)}
        >
          Etiket bağları
        </button>
      </div>

      <div class="graph-zoom-controls">
        <button
          type="button"
          class="graph-icon-btn"
          aria-label="Uzaklaştır"
          onclick={() => stepZoom(-0.15)}
        >
          −
        </button>
        <span class="graph-zoom-label tabular">%{Math.round(zoom * 100)}</span>
        <button
          type="button"
          class="graph-icon-btn"
          aria-label="Yakınlaştır"
          onclick={() => stepZoom(0.15)}
        >
          +
        </button>
        <button type="button" class="graph-toggle" onclick={resetView}>
          Sıfırla
        </button>
      </div>
    </div>
  {/if}

  <div class="graph-canvas graph-canvas--{mode}">
    {#if positionedNodes.length === 0}
      <p class="graph-empty">Bu filtreyle eşleşen not bağlantısı bulunmuyor.</p>
    {:else}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <svg
        bind:this={svgEl}
        class="graph-svg {mode === 'full' ? 'graph-svg--interactive' : ''}"
        viewBox={`0 0 ${graph.width} ${graph.height}`}
        role="img"
        aria-label={mode === 'mini' ? 'Yerel not bağlantı grafiği' : 'Tüm bilgi kasası bağlantı grafiği'}
        onpointerdown={handleSvgPointerDown}
        onpointermove={handleSvgPointerMove}
        onpointerup={handleSvgPointerUp}
        onpointercancel={handleSvgPointerUp}
        onwheel={handleWheel}
      >
        <g
          transform={mode === 'full'
            ? `translate(${panX + graph.width / 2} ${panY + graph.height / 2}) scale(${zoom}) translate(${-graph.width / 2} ${-graph.height / 2})`
            : undefined}
        >
          {#each graph.edges as edge (edge.id)}
            {@const src = nodeById.get(edge.source)}
            {@const dst = nodeById.get(edge.target)}
            {#if src && dst}
              {@const highlighted =
                hoveredNodeId !== null &&
                (edge.source === hoveredNodeId || edge.target === hoveredNodeId)}
              {@const dimmed = hoveredNodeId !== null && !highlighted}
              <line
                x1={src.x}
                y1={src.y}
                x2={dst.x}
                y2={dst.y}
                class="graph-edge graph-edge--{edge.kind} {highlighted
                  ? 'graph-edge--highlight'
                  : ''} {dimmed ? 'graph-edge--dim' : ''}"
              />
            {/if}
          {/each}

          {#each positionedNodes as node (node.id)}
            {@const r = nodeRadius(node)}
            {@const isActive = node.id === activeNoteId}
            {@const isDimmed = connectedToHovered !== null && !connectedToHovered.has(node.id)}
            <g
              data-graph-node={node.id}
              class="graph-node {isActive ? 'graph-node--active' : ''} {node.missing
                ? 'graph-node--missing'
                : node.pinned
                  ? 'graph-node--pinned'
                  : ''} {isDimmed ? 'graph-node--dim' : ''}"
              role="button"
              tabindex="0"
              aria-label={node.missing
                ? `${node.title} (eksik not)`
                : `${node.title} notuna git`}
              onmouseenter={() => (hoveredNodeId = node.id)}
              onmouseleave={() => (hoveredNodeId = null)}
              onpointerdown={(e) => handleNodePointerDown(e, node)}
              onclick={() => handleNodeActivate(node)}
              onkeydown={(e) => {
                if (e.key === 'Enter' || e.key === ' ') {
                  e.preventDefault();
                  handleNodeActivate(node);
                }
              }}
            >
              {#if isActive}
                <circle cx={node.x} cy={node.y} r={r + 5} class="graph-node__halo" />
              {/if}
              <circle cx={node.x} cy={node.y} {r} class="graph-node__circle" />
              <text
                x={miniLabelX(node)}
                y={node.y + r + (mode === 'mini' ? 14 : 15)}
                text-anchor={miniLabelAnchor(node)}
                class="graph-node__label"
              >
                {truncateLabel(node.title, mode === 'mini' ? 13 : 24)}
              </text>
              <title>
                {node.title}{node.folder ? ` (${node.folder})` : ''}{node.missing
                  ? ' — Eksik bağlantı'
                  : ''}
              </title>
            </g>
          {/each}
        </g>
      </svg>
    {/if}
  </div>

  {#if mode === 'full'}
    <div class="graph-legend">
      <span class="legend-item">
        <span class="legend-dot legend-dot--active" aria-hidden="true"></span>
        <span>Aktif not</span>
      </span>
      <span class="legend-item">
        <span class="legend-dot legend-dot--pinned" aria-hidden="true"></span>
        <span>Sabit not</span>
      </span>
      <span class="legend-item">
        <span class="legend-dot legend-dot--missing" aria-hidden="true"></span>
        <span>Eksik bağlantı</span>
      </span>
      <span class="legend-item tabular">
        {positionedNodes.length} düğüm · {graph.edges.length} bağlantı
      </span>
    </div>
  {/if}
</div>

<style>
  .graph-shell {
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
    min-width: 0;
    max-width: 100%;
  }

  .graph-toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--s-3);
    padding-bottom: var(--s-3);
    border-bottom: 1px solid var(--line);
  }

  .graph-filters {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--s-2);
  }

  .graph-filter-field {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
  }

  .graph-label {
    font-size: var(--t-label);
    font-weight: 500;
    color: var(--muted);
  }

  .graph-select {
    min-height: var(--btn-h);
    padding: 0 var(--s-3);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--ink);
    font-size: var(--t-small);
  }

  .graph-toggle,
  .graph-icon-btn {
    min-height: var(--btn-h);
    min-width: var(--btn-h);
    padding: 0 var(--s-3);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--muted);
    font-size: var(--t-small);
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
  }

  .graph-toggle:hover,
  .graph-icon-btn:hover {
    color: var(--ink);
    background-color: var(--hover-bg);
  }

  .graph-toggle--active {
    background-color: var(--action-soft);
    color: var(--ink);
    border-color: var(--action);
  }

  .graph-zoom-controls {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
  }

  .graph-zoom-label {
    font-size: var(--t-label);
    color: var(--muted);
    min-width: 44px;
    text-align: center;
  }

  .graph-canvas {
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background-color: var(--surface);
    overflow: hidden;
  }

  .graph-canvas--mini {
    height: 184px;
  }

  .graph-canvas--full {
    height: clamp(380px, 58vh, 560px);
  }

  .graph-empty {
    padding: var(--s-5);
    font-size: var(--t-small);
    color: var(--muted);
  }

  .graph-svg {
    width: 100%;
    height: 100%;
    display: block;
    user-select: none;
  }

  .graph-svg--interactive {
    cursor: grab;
  }

  .graph-svg--interactive:active {
    cursor: grabbing;
  }

  .graph-edge {
    transition: opacity var(--m-in) var(--ease);
  }

  .graph-edge--wikilink {
    stroke: var(--line-strong);
    stroke-width: 1.6;
  }

  .graph-edge--tag {
    stroke: var(--line);
    stroke-width: 1.2;
    stroke-dasharray: 4 3;
  }

  .graph-edge--highlight {
    stroke: var(--action);
    stroke-width: 2.2;
  }

  .graph-edge--dim {
    opacity: 0.2;
  }

  .graph-node {
    cursor: pointer;
    transition: opacity var(--m-in) var(--ease);
  }

  .graph-node--dim {
    opacity: 0.28;
  }

  .graph-node__halo {
    fill: var(--action-soft);
    stroke: var(--action);
    stroke-width: 1.2;
  }

  .graph-node__circle {
    fill: var(--card-elevated);
    stroke: var(--ink);
    stroke-width: 1.8;
  }

  .graph-node--active .graph-node__circle {
    fill: var(--action);
    stroke: var(--action);
  }

  .graph-node--pinned .graph-node__circle {
    fill: var(--status-success-bg);
    stroke: var(--status-success);
  }

  .graph-node--missing .graph-node__circle {
    fill: var(--surface);
    stroke: var(--status-warning);
    stroke-dasharray: 3 2;
  }

  .graph-node__label {
    fill: var(--ink);
    font-size: 13px;
    font-family: var(--font-sans);
    font-weight: 500;
    pointer-events: none;
  }

  .graph-node--missing .graph-node__label {
    fill: var(--muted);
  }

  .graph-legend {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    font-size: var(--t-label);
    color: var(--muted);
  }

  .legend-item {
    display: inline-flex;
    align-items: center;
    gap: var(--s-1);
  }

  .legend-dot {
    width: 10px;
    height: 10px;
    border-radius: 999px;
    border: 1.5px solid var(--ink);
  }

  .legend-dot--active {
    background-color: var(--action);
    border-color: var(--action);
  }

  .legend-dot--pinned {
    background-color: var(--status-success);
    border-color: var(--status-success);
  }

  .legend-dot--missing {
    background-color: transparent;
    border-color: var(--status-warning);
    border-style: dashed;
  }

  @media (prefers-reduced-motion: reduce) {
    .graph-edge,
    .graph-node {
      transition: none;
    }
  }
</style>
