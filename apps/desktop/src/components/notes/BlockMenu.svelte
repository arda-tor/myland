<script lang="ts">
  import type { BlockStyle } from '../../lib/notes/blocks.js';
  import ActionMenu from './ActionMenu.svelte';

  let { onConvert }: { onConvert: (kind: BlockStyle) => void } = $props();
  const styles: { label: string; kind: BlockStyle }[] = [
    { label: 'Metin', kind: 'paragraph' },
    { label: 'Başlık 1', kind: 'heading1' },
    { label: 'Başlık 2', kind: 'heading2' },
    { label: 'Başlık 3', kind: 'heading3' },
    { label: 'Madde listesi', kind: 'bullet' },
    { label: 'Yapılacaklar', kind: 'task' },
    { label: 'Alıntı', kind: 'quote' },
    { label: 'Kod bloğu', kind: 'code' },
  ];
</script>

<ActionMenu label="Blok türü" glyph="⁝" align="start"
  items={styles.map(({ label, kind }) => ({ label, action: () => onConvert(kind) }))} />
