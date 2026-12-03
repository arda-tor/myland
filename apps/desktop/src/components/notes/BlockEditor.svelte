<script lang="ts">
  import { tick } from 'svelte';
  import { headingPattern, type BlockKind, type BlockStyle } from '../../lib/notes/blocks.js';
  import BlockMenu from './BlockMenu.svelte';

  interface Props {
    source: string;
    kind: BlockKind;
    onChange: (value: string) => void;
    onConvert: (kind: BlockStyle) => void;
    onKey: (event: KeyboardEvent, field: HTMLTextAreaElement) => void;
    onExit: () => void;
  }

  let { source, kind, onChange, onConvert, onKey, onExit }: Props = $props();
  let field = $state<HTMLTextAreaElement>();
  const value = $derived(source.replace(/\r\n/g, '\n'));
  const level = $derived(headingPattern.exec(source.split(/\r?\n/, 1)[0].trim())?.[1].length
    ?? /^(#{1,3})[\t ]/.exec(source.trimStart())?.[1].length ?? 1);
  const fragments = $derived.by(() => {
    const marker = /^(?:[\t ]*)(?:#{1,3}[\t ]|[-*][\t ](?:\[[ xX]\][\t ]?)?|\d+[.)][\t ]|>[\t ]?(?:\[!\w+\])?|```[^\n]*)|\*\*|\*|`|\[\[|\]\]|\|/gm;
    const spans: { source: string; dim: boolean }[] = [];
    let start = 0;
    for (const match of value.matchAll(marker)) {
      if (match.index > start) spans.push({ source: value.slice(start, match.index), dim: false });
      spans.push({ source: match[0], dim: true });
      start = match.index + match[0].length;
    }
    spans.push({ source: value.slice(start), dim: false });
    return spans;
  });

  export async function focus(start?: number, end = start) {
    await tick();
    if (!field) return;
    field.focus({ preventScroll: true });
    field.setSelectionRange(start ?? field.value.length, end ?? field.value.length);
    field.scrollIntoView({ block: 'nearest' });
  }
</script>

<div class="block-editor" data-kind={kind} data-level={level} onfocusout={(event) => {
  if (event.relatedTarget instanceof Node && event.currentTarget.contains(event.relatedTarget)) return;
  onExit();
}}>
  <div class="handle"><BlockMenu {onConvert} /></div>
  <div class="writing">
    <div class="writing-text mirror" aria-hidden="true">{#each fragments as fragment}<span class:syn={fragment.dim}>{fragment.source}</span>{/each}{' '}</div>
    <textarea class="writing-text" bind:this={field} rows="1" value={value}
      aria-label="Not bloğunu düzenle" placeholder="Yazmaya başla…"
      oninput={(event) => onChange(event.currentTarget.value)}
      onkeydown={(event) => onKey(event, event.currentTarget)}></textarea>
  </div>
</div>

<style>
  .block-editor { position: relative; }
  .handle { position: absolute; inset-inline-end: 100%; inset-block-start: 0; z-index: 1; }
  .writing { display: grid; min-width: 0; }
  .writing-text { grid-area: 1 / 1; min-height: var(--row-h); min-width: 0; width: 100%; margin: 0; padding: 0;
    border: 0; border-radius: var(--r-sm); white-space: pre-wrap; overflow-wrap: anywhere; tab-size: 4;
    font: inherit; letter-spacing: inherit; text-align: start; }
  textarea.writing-text { background: transparent; color: transparent; caret-color: var(--ink); resize: none; overflow: hidden; }
  textarea::placeholder { color: var(--muted); opacity: 1; }
  textarea::selection { color: var(--ink); background: var(--action-soft); }
  .mirror { pointer-events: none; }
  .syn { color: var(--muted); }
  [data-kind='heading'] { font-weight: 650; line-height: 1.28; letter-spacing: -0.02em; }
  [data-level='1'][data-kind='heading'] { font-size: var(--t-stat); }
  [data-level='2'][data-kind='heading'] { font-size: var(--t-doc-h2); }
  [data-level='3'][data-kind='heading'] { font-size: var(--t-doc-h3); }
  [data-kind='code'] { font-family: var(--font-mono); font-size: var(--t-code); }
  @media (max-width: 900px) { .handle { inset-inline-end: auto; inset-inline-start: calc(-1 * var(--s-6)); } }
</style>
