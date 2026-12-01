<script lang="ts">
  import { onMount } from 'svelte';
  import { CommandPalette, type CommandItem } from '@myland/ui';
  import AppShell from './lib/components/AppShell.svelte';
  import { defaultModuleRegistry, type ShellRoute } from './lib/modules/registry.js';
  import { MyLandAppStore } from './lib/state/appStore.svelte.js';
  import DashboardView from './views/DashboardView.svelte';
  import DocumentsView from './views/DocumentsView.svelte';
  import FinanceView from './views/FinanceView.svelte';
  import NotesView from './views/NotesView.svelte';
  import ServicesView from './views/ServicesView.svelte';
  import SettingsView from './views/SettingsView.svelte';
  import TasksView from './views/TasksView.svelte';

  const store = new MyLandAppStore();

  onMount(() => {
    void store.initialize();
  });

  function moduleLabel(moduleId: string): string {
    if (moduleId === 'tasks') return 'Görevler';
    if (moduleId === 'notes') return 'Notlar';
    if (moduleId === 'finance') return 'Finans';
    if (moduleId === 'documents') return 'Belgeler';
    return 'Hizmet';
  }

  const commandItems = $derived.by<CommandItem[]>(() => {
    const navItems: CommandItem[] = [
      {
        id: 'route:dashboard',
        label: 'Ana Panel',
        category: 'Gezinme',
        description: 'Özet göstergeler ve günlük görünüm',
        keywords: ['ana', 'panel', 'özet'],
      },
      {
        id: 'route:services',
        label: 'Hizmetler kataloğu',
        category: 'Gezinme',
        description: 'Tüm kişisel hizmet modüllerini görüntüle',
        keywords: ['hizmetler', 'dizin', 'katalog'],
      },
      ...defaultModuleRegistry.listAll().map((service) => ({
        id: `route:${service.route}`,
        label: service.name,
        category: service.category,
        description: service.shortDescription,
        keywords: [...service.keywords],
      })),
      {
        id: 'route:settings',
        label: 'Ayarlar ve bağlantı',
        category: 'Sistem',
        description: 'Sunucu adresi, eşitleme ve tema ayarları',
        keywords: ['ayarlar', 'bağlantı', 'tema', 'çevrimdışı'],
      },
    ];

    if (!store.commandQuery.trim()) {
      return navItems;
    }

    const queryLower = store.commandQuery.trim().toLocaleLowerCase('tr-TR');
    const matchingNav = navItems.filter((item) => {
      const hay = [item.label, item.category ?? '', item.description ?? '', ...(item.keywords ?? [])]
        .join(' ')
        .toLocaleLowerCase('tr-TR');
      return hay.includes(queryLower);
    });

    const hitItems: CommandItem[] = store.searchHits.map((hit) => ({
      id: `hit:${hit.module}:${hit.id}`,
      label: hit.title,
      category: moduleLabel(hit.module),
      description: hit.snippet,
      badge: store.isOfflineReadOnly ? 'Önbellek' : undefined,
    }));

    return [...hitItems, ...matchingNav];
  });

  function handleCommandSelect(item: CommandItem): void {
    if (item.id.startsWith('route:')) {
      const route = item.id.slice('route:'.length) as ShellRoute;
      store.navigate(route);
      return;
    }
    if (item.id.startsWith('hit:')) {
      const [, mod, entityId] = item.id.split(':');
      if (mod === 'notes' && entityId) {
        store.selectedNoteId = entityId;
      }
      if (mod === 'tasks' || mod === 'notes' || mod === 'finance' || mod === 'documents') {
        store.navigate(mod);
      }
    }
  }
</script>

<AppShell {store}>
  {#if store.route === 'dashboard'}
    <DashboardView {store} />
  {:else if store.route === 'services'}
    <ServicesView {store} />
  {:else if store.route === 'tasks'}
    <TasksView {store} />
  {:else if store.route === 'notes'}
    <NotesView {store} />
  {:else if store.route === 'finance'}
    <FinanceView {store} />
  {:else if store.route === 'documents'}
    <DocumentsView {store} />
  {:else if store.route === 'settings'}
    <SettingsView {store} />
  {/if}
</AppShell>

<CommandPalette
  bind:open={store.commandPaletteOpen}
  bind:query={store.commandQuery}
  items={commandItems}
  filterLocally={false}
  onquerychange={(q) => void store.runUniversalSearch(q)}
  onselect={handleCommandSelect}
/>
