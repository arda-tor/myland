<script lang="ts">
  import { Badge, Button, Card, EmptyState, Input, PageHeader } from '@myland/ui';
  import ServiceIcon from '../lib/components/ServiceIcon.svelte';
  import { defaultModuleRegistry, type PersonalServiceDefinition, type ServiceCategory } from '../lib/modules/registry.js';
  import type { MyLandAppStore } from '../lib/state/appStore.svelte.js';

  interface Props {
    store: MyLandAppStore;
  }

  let { store }: Props = $props();

  let searchQuery = $state('');

  const filteredServices = $derived(defaultModuleRegistry.search(searchQuery));

  const groupedCategories = $derived.by(() => {
    const groups = new Map<ServiceCategory, PersonalServiceDefinition[]>();
    for (const service of filteredServices) {
      const list = groups.get(service.category) ?? [];
      list.push(service);
      groups.set(service.category, list);
    }
    return Array.from(groups.entries());
  });
</script>

<PageHeader
  eyebrow="Kişisel e-Devlet Dizini"
  title="Hizmetler kataloğu"
  subtitle="Tüm kişisel modüllere kategorilere göre erişin ve sık kullandıklarınızı kenar çubuğuna sabitleyin."
/>

<div class="catalog-search">
  <Input
    label="Hizmet ara"
    placeholder="Örneğin: görev, finans, belge, not..."
    bind:value={searchQuery}
  />
</div>

{#if groupedCategories.length === 0}
  <EmptyState
    title="Eşleşen hizmet bulunamadı"
    description="Farklı bir anahtar kelime deneyin veya arama alanını temizleyin."
  >
    {#snippet action()}
      <Button variant="secondary" onclick={() => (searchQuery = '')}>Aramayı temizle</Button>
    {/snippet}
  </EmptyState>
{:else}
  <div class="stack-lg">
    {#each groupedCategories as [category, services] (category)}
      <section class="stack-md" aria-label={category}>
        <div class="row-between">
          <h2 class="category-title">{category}</h2>
          <Badge tone="neutral" label={`${services.length} hizmet`} />
        </div>

        <div class="grid-services">
          {#each services as service (service.id)}
            {@const isFav = store.isFavorite(service.id)}
            <Card title={service.name} subtitle={service.shortDescription}>
              {#snippet headerActions()}
                <Button
                  variant="secondary"
                  iconOnly
                  ariaLabel={isFav ? `${service.name} favorilerden çıkar` : `${service.name} favorilere ekle`}
                  ariaPressed={isFav}
                  title={isFav ? 'Favorilerden çıkar' : 'Favorilere ekle'}
                  onclick={() => store.toggleFavorite(service.id)}
                >
                  <ServiceIcon name="star" size={18} filled={isFav} />
                </Button>
              {/snippet}

              <div class="service-card-footer">
                <span class="service-icon-tag">
                  <ServiceIcon name={service.icon} size={18} />
                  <span>{service.category}</span>
                </span>
                <Button variant="primary" onclick={() => store.navigate(service.route)}>
                  Hizmeti aç
                </Button>
              </div>
            </Card>
          {/each}
        </div>
      </section>
    {/each}
  </div>
{/if}

<style>
  .catalog-search {
    max-width: 420px;
    margin-bottom: var(--s-5);
  }

  .category-title {
    font-size: var(--t-h3);
    font-weight: 500;
    color: var(--ink);
  }

  .service-card-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    padding-top: var(--s-3);
    border-top: 1px solid var(--line);
  }

  .service-icon-tag {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    font-size: var(--t-small);
    color: var(--muted);
  }
</style>
