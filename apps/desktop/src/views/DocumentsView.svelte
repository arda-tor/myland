<script lang="ts">
  import {
    Badge,
    Button,
    Card,
    EmptyState,
    Input,
    Modal,
    PageHeader,
    Select,
    Textarea,
  } from '@myland/ui';
  import type { MyLandAppStore } from '../lib/state/appStore.svelte.js';
  import { formatCountdown, formatFileSize, formatIsoDate } from '../lib/utils/dates.js';

  interface Props {
    store: MyLandAppStore;
  }

  let { store }: Props = $props();

  let categoryFilter = $state('all');
  let modalOpen = $state(false);
  let title = $state('');
  let category = $state('Sözleşme');
  let fileName = $state('');
  let expiresOn = $state('');
  let notes = $state('');
  let formError = $state<string | undefined>(undefined);

  const categories = $derived.by(() => {
    const set = new Set<string>(['Sözleşme', 'Garanti', 'Kimlik', 'Sigorta', 'Fatura']);
    for (const doc of store.documents) {
      set.add(doc.category);
    }
    return Array.from(set).sort((a, b) => a.localeCompare(b, 'tr'));
  });

  const filteredDocuments = $derived(
    store.documents.filter((doc) => categoryFilter === 'all' || doc.category === categoryFilter)
  );

  async function handleCreateDocument(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!title.trim() || !category.trim()) {
      formError = 'Belge başlığı ve kategori zorunludur.';
      return;
    }
    formError = undefined;
    const created = await store.createDocument({
      title: title.trim(),
      category: category.trim(),
      file_name: fileName.trim() || null,
      mime_type: fileName.toLowerCase().endsWith('.png')
        ? 'image/png'
        : fileName.toLowerCase().endsWith('.jpg') || fileName.toLowerCase().endsWith('.jpeg')
          ? 'image/jpeg'
          : 'application/pdf',
      expires_on: expiresOn || null,
      notes: notes.trim() || null,
    });
    if (created) {
      title = '';
      fileName = '';
      expiresOn = '';
      notes = '';
      modalOpen = false;
    }
  }
</script>

<PageHeader
  eyebrow="Bilgi ve Arşiv"
  title="Belge ve evrak arşivi"
  subtitle="Sözleşme, garanti ve resmi belgelerinizi geçerlilik tarihi hatırlatmalarıyla düzenleyin."
>
  {#snippet actions()}
    <Button
      variant="primary"
      disabled={store.isOfflineReadOnly}
      onclick={() => (modalOpen = true)}
    >
      Yeni belge kaydı
    </Button>
  {/snippet}
</PageHeader>

<Card title="Arşiv kayıtları">
  {#snippet headerActions()}
    <Badge tone="neutral" label={`${filteredDocuments.length} belge`} />
  {/snippet}

  <div class="stack-md">
    <div class="doc-filter">
      <Select
        label="Kategori filtresi"
        bind:value={categoryFilter}
        options={[
          { value: 'all', label: 'Tüm kategoriler' },
          ...categories.map((cat) => ({ value: cat, label: cat })),
        ]}
      />
    </div>

    {#if filteredDocuments.length === 0}
      <EmptyState
        title="Belge kaydı bulunmuyor"
        description="Garanti, sözleşme veya sigorta belgelerinizi eklediğinizde son geçerlilik tarihleri burada izlenir."
      />
    {:else}
      <ul class="list-plain">
        {#each filteredDocuments as doc (doc.id)}
          {@const countdown = formatCountdown(doc.expires_on)}
          <li class="list-row doc-row">
            <div class="stack-sm doc-row__main">
              <div class="row-inline">
                <span class="doc-title">{doc.title}</span>
                <Badge tone="neutral" label={doc.category} />
                <Badge tone={countdown.tone} label={countdown.label} />
              </div>

              <p class="text-label tabular">
                Dosya: {doc.file_name} ({doc.mime_type}, {formatFileSize(doc.size_bytes)})
                {#if doc.expires_on}
                  · Bitiş: {formatIsoDate(doc.expires_on)}
                {/if}
              </p>

              <p class="text-label doc-hash">
                SHA-256: {doc.sha256.slice(0, 16)}
              </p>

              {#if doc.notes}
                <p class="text-muted">{doc.notes}</p>
              {/if}
            </div>

            <Button
              variant="secondary"
              disabled={store.isOfflineReadOnly}
              onclick={() => store.deleteDocument(doc.id)}
            >
              Sil
            </Button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</Card>

<Modal
  bind:open={modalOpen}
  title="Yeni belge kaydı"
  description="Belge üst bilgisini ve son geçerlilik tarihini kaydedin."
>
  <form id="create-doc-form" class="stack-md" onsubmit={handleCreateDocument}>
    <Input
      label="Belge başlığı"
      placeholder="Örneğin: Konut Sigortası Poliçesi"
      required
      error={formError}
      bind:value={title}
    />
    <div class="form-grid">
      <Input
        label="Kategori"
        placeholder="Örneğin: Sözleşme, Garanti, Kimlik"
        required
        bind:value={category}
      />
      <Input label="Son geçerlilik / garanti tarihi" type="date" bind:value={expiresOn} />
    </div>
    <Input
      label="Dosya adı"
      placeholder="Örneğin: police-2026.pdf"
      bind:value={fileName}
    />
    <Textarea
      label="Notlar"
      rows={3}
      placeholder="Poliçe numarası, yetkili servis veya yenileme notu..."
      bind:value={notes}
    />
  </form>
  {#snippet footer()}
    <Button variant="secondary" onclick={() => (modalOpen = false)}>Vazgeç</Button>
    <Button
      variant="primary"
      disabled={store.isOfflineReadOnly}
      onclick={() => {
        const form = document.getElementById('create-doc-form') as HTMLFormElement | null;
        form?.requestSubmit();
      }}
    >
      Kaydet
    </Button>
  {/snippet}
</Modal>

<style>
  .doc-filter {
    max-width: 280px;
  }

  .doc-row {
    align-items: flex-start;
  }

  .doc-row__main {
    min-width: 0;
    flex: 1;
  }

  .doc-title {
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
  }

  .doc-hash {
    font-family: var(--font-mono);
  }
</style>
