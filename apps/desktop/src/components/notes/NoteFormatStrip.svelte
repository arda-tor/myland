<script lang="ts">
  import type { FormatKind } from '../../lib/notes/markdownEdit.js';

  let { onFormat }: { onFormat: (kind: FormatKind) => void } = $props();
  const formats: { kind: FormatKind; label: string }[] = [
    { kind: 'heading', label: 'Başlık' },
    { kind: 'bold', label: 'Kalın' },
    { kind: 'italic', label: 'İtalik' },
    { kind: 'bullet', label: 'Liste' },
    { kind: 'task', label: 'Yapılacak' },
    { kind: 'code', label: 'Kod' },
  ];
</script>

<div role="group" aria-label="Markdown biçimlendirme">
  {#each formats as { kind, label } (kind)}
    <button type="button" onclick={() => onFormat(kind)}>{label}</button>
  {/each}
</div>

<style>
  div { display: flex; flex-wrap: wrap; gap: var(--s-1); margin-bottom: var(--s-2); }
  button {
    padding-inline: var(--s-2);
    min-height: var(--btn-h);
    border: 0;
    border-radius: var(--r-btn);
    background: var(--surface);
    color: var(--ink);
    font: inherit;
    font-size: var(--t-small);
    cursor: pointer;
  }
  button:hover { background: var(--hover-bg); }
</style>
