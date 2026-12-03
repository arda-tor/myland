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

  let awaitingGoto = false;
  let gotoTimer: ReturnType<typeof setTimeout> | null = null;

  onMount(() => {
    void store.initialize();
    return () => {
      if (gotoTimer) clearTimeout(gotoTimer);
    };
  });

  function isEditableTarget(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) return false;
    const tag = target.tagName;
    if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return true;
    return target.isContentEditable;
  }

  function resetGotoChord(): void {
    awaitingGoto = false;
    if (gotoTimer) {
      clearTimeout(gotoTimer);
      gotoTimer = null;
    }
  }

  function handleGlobalKeydown(event: KeyboardEvent): void {
    if (event.metaKey || event.ctrlKey || event.altKey) return;
    if (store.commandPaletteOpen) return;
    if (isEditableTarget(event.target)) return;

    // Avoid firing navigation chords when a modal or drawer dialog is open
    if (typeof document !== 'undefined' && document.querySelector('[role="dialog"]')) {
      return;
    }

    const key = event.key.toLowerCase();

    if (awaitingGoto) {
      const gotoMap: Record<string, ShellRoute> = {
        d: 'dashboard',
        h: 'services',
        t: 'tasks',
        n: 'notes',
        f: 'finance',
        b: 'documents',
        s: 'settings',
      };
      const targetRoute = gotoMap[key];
      resetGotoChord();
      if (targetRoute) {
        event.preventDefault();
        store.navigate(targetRoute);
      }
      return;
    }

    if (event.key === '[') {
      event.preventDefault();
      store.toggleSidebar();
      return;
    }

    if (key === 'm') {
      event.preventDefault();
      store.toggleShortcutHints();
      return;
    }

    if (key === 'c') {
      if (!store.isOfflineReadOnly) {
        event.preventDefault();
        store.focusQuickCapture();
      }
      return;
    }

    if (key === 'g') {
      awaitingGoto = true;
      gotoTimer = setTimeout(() => {
        awaitingGoto = false;
        gotoTimer = null;
      }, 800);
    }
  }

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
        description: 'Kişisel komuta merkezi ve günlük özet',
        shortcut: 'G D',
        keywords: ['ana', 'panel', 'özet', 'komuta'],
      },
      {
        id: 'route:services',
        label: 'Hizmetler kataloğu',
        category: 'Gezinme',
        description: 'Tüm kişisel hizmet modüllerini görüntüle',
        shortcut: 'G H',
        keywords: ['hizmetler', 'dizin', 'katalog'],
      },
      ...defaultModuleRegistry.listAll().map((service) => ({
        id: `route:${service.route}`,
        label: service.name,
        category: service.category,
        description: service.shortDescription,
        shortcut:
          service.id === 'tasks'
            ? 'G T'
            : service.id === 'notes'
              ? 'G N'
              : service.id === 'finance'
                ? 'G F'
                : 'G B',
        keywords: [...service.keywords],
      })),
      {
        id: 'route:settings',
        label: 'Ayarlar ve bağlantı',
        category: 'Sistem',
        description: 'Sunucu adresi, eşitleme ve tema ayarları',
        shortcut: 'G S',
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
        store.selectNote(entityId, true);
      }
      if (mod === 'tasks' || mod === 'notes' || mod === 'finance' || mod === 'documents') {
        store.navigate(mod);
      }
    }
  }
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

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
