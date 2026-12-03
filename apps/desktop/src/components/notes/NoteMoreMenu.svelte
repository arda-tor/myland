<script lang="ts">
  import ActionMenu from './ActionMenu.svelte';

  interface Props {
    readOnly: boolean;
    sourceMode: boolean;
    onFolder: () => void;
    onTags: () => void;
    onSource: () => void;
    onInfo: () => void;
    onDelete: () => void;
  }

  let { readOnly, sourceMode, onFolder, onTags, onSource, onInfo, onDelete }: Props = $props();
  const items = $derived([
    { label: 'Klasörü değiştir', disabled: readOnly, action: onFolder },
    { label: 'Etiketler', disabled: readOnly, action: onTags },
    { label: sourceMode ? 'Belgeye dön' : 'Markdown kaynağı', disabled: readOnly, action: onSource },
    { label: 'Not bilgileri', action: onInfo },
    { label: 'Sil', disabled: readOnly, action: onDelete },
  ]);
</script>

<ActionMenu label="Diğer işlemler" glyph="⋯" {items} />
