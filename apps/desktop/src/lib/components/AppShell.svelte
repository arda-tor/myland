<script lang="ts">
  import { onMount } from 'svelte';
  import type { Snippet } from 'svelte';
  import ServiceIcon from './ServiceIcon.svelte';
  import { defaultModuleRegistry, type PersonalServiceId, type ShellRoute } from '../modules/registry.js';
  import type { MyLandAppStore } from '../state/appStore.svelte.js';
  import { daysUntil, formatFullTurkishDate } from '../utils/dates.js';

  interface Props {
    store: MyLandAppStore;
    children: Snippet;
  }

  let { store, children }: Props = $props();

  const allServices = defaultModuleRegistry.listAll();
  const formattedToday = formatFullTurkishDate();

  const ROUTE_TITLES: Record<ShellRoute, string> = {
    dashboard: 'Ana Panel',
    services: 'Hizmetler',
    tasks: 'Görevler ve Alışkanlıklar',
    notes: 'Notlar',
    finance: 'Finans ve Abonelikler',
    documents: 'Belge ve Evrak Arşivi',
    settings: 'Ayarlar',
  };

  const SHORT_NAMES: Record<PersonalServiceId, string> = {
    tasks: 'Görevler',
    notes: 'Notlar',
    finance: 'Finans',
    documents: 'Belgeler',
  };

  const SERVICE_SHORTCUTS: Record<PersonalServiceId, string> = {
    tasks: 'G T',
    notes: 'G N',
    finance: 'G F',
    documents: 'G B',
  };

  const activeBreadcrumb = $derived(ROUTE_TITLES[store.route]);

  const serviceCounters = $derived.by<Record<PersonalServiceId, number>>(() => {
    const openTasks = store.tasks.filter((t) => t.status !== 'done').length;
    const totalNotes = store.notes.length;
    const upcomingSubs = store.subscriptions.filter((sub) => {
      if (!sub.active) return false;
      const diff = daysUntil(sub.next_renewal_date);
      return diff !== null && diff <= 30;
    }).length;
    const expiringDocs = store.documents.filter((doc) => {
      const diff = daysUntil(doc.expires_on);
      return diff !== null && diff <= 30;
    }).length;

    return {
      tasks: openTasks,
      notes: totalNotes,
      finance: upcomingSubs,
      documents: expiringDocs,
    };
  });
  let compactViewport = $state(false);
  const railOnNotes = $derived(store.route === 'notes' && compactViewport);
  const sidebarCollapsed = $derived(store.sidebarCollapsed || railOnNotes);

  onMount(() => {
    const media = matchMedia('(min-width: 1440px)');
    const update = () => (compactViewport = !media.matches);
    update();
    media.addEventListener('change', update);
    return () => media.removeEventListener('change', update);
  });
</script>

<div class:shell--notes={store.route === 'notes'} class="shell {sidebarCollapsed ? 'shell--collapsed' : ''}">
  <aside
    class="sidebar {sidebarCollapsed ? 'sidebar--collapsed' : ''}"
    aria-label="Ana gezinme"
  >
    <div class="sidebar__top">
      <div class="sidebar__brand">
        <div class="sidebar__mark" aria-hidden="true">ML</div>
        {#if !sidebarCollapsed}
          <div class="sidebar__brand-text">
            <span class="sidebar__title">MyLand</span>
            <span class="sidebar__subtitle">Komuta merkezi</span>
          </div>
        {/if}
      </div>

      {#if !railOnNotes}
        <button
          type="button"
          class="rail-toggle"
          aria-label={sidebarCollapsed ? 'Kenar çubuğunu genişlet' : 'Kenar çubuğunu daralt'}
          aria-expanded={!sidebarCollapsed}
          title={sidebarCollapsed ? 'Kenar çubuğunu genişlet' : 'Kenar çubuğunu daralt'}
          onclick={() => store.toggleSidebar()}
        >
          <ServiceIcon
            name={sidebarCollapsed ? 'panel-left-open' : 'panel-left-close'}
            size={18}
          />
          {#if store.showShortcutHints && !sidebarCollapsed}
            <kbd class="rail-kbd rail-kbd--tiny">[</kbd>
          {/if}
        </button>
      {/if}
    </div>

    <div class="sidebar__capture">
      <button
        type="button"
        class="quick-add-btn {sidebarCollapsed ? 'quick-add-btn--collapsed' : ''}"
        disabled={store.isOfflineReadOnly}
        title={store.isOfflineReadOnly
          ? 'Çevrimdışı salt okunur modda kapalı'
          : 'Hızlı kayıt ekle'}
        aria-label="Hızlı kayıt ekle"
        onclick={() => store.focusQuickCapture()}
      >
        <span class="quick-add-btn__left">
          <ServiceIcon name="plus" size={18} />
          {#if !sidebarCollapsed}
            <span>Hızlı Ekle</span>
          {/if}
        </span>
        {#if store.showShortcutHints && !sidebarCollapsed}
          <kbd class="rail-kbd">C</kbd>
        {/if}
      </button>
    </div>

    <nav class="sidebar__nav">
      <div class="sidebar__section">
        {#if !sidebarCollapsed}
          <p class="sidebar__heading">GENEL</p>
        {/if}
        <div class="sidebar__group">
          <button
            type="button"
            class="nav-item {store.route === 'dashboard' ? 'nav-item--active' : ''}"
            aria-current={store.route === 'dashboard' ? 'page' : undefined}
            title="Ana Panel"
            onclick={() => store.navigate('dashboard')}
          >
            <span class="nav-item__left">
              <ServiceIcon name="layout-grid" size={18} />
              {#if !sidebarCollapsed}
                <span>Ana Panel</span>
              {/if}
            </span>
            {#if store.showShortcutHints && !sidebarCollapsed}
              <kbd class="rail-kbd">G D</kbd>
            {/if}
          </button>

          <button
            type="button"
            class="nav-item {store.route === 'services' ? 'nav-item--active' : ''}"
            aria-current={store.route === 'services' ? 'page' : undefined}
            title="Hizmetler"
            onclick={() => store.navigate('services')}
          >
            <span class="nav-item__left">
              <ServiceIcon name="compass" size={18} />
              {#if !sidebarCollapsed}
                <span>Hizmetler</span>
              {/if}
            </span>
            {#if store.showShortcutHints && !sidebarCollapsed}
              <kbd class="rail-kbd">G H</kbd>
            {/if}
          </button>
        </div>
      </div>

      <div class="sidebar__section">
        {#if !sidebarCollapsed}
          <p class="sidebar__heading">HİZMETLER</p>
        {/if}
        <div class="sidebar__group">
          {#each allServices as service (service.id)}
            {@const count = serviceCounters[service.id]}
            <button
              type="button"
              class="nav-item {store.route === service.route ? 'nav-item--active' : ''}"
              aria-current={store.route === service.route ? 'page' : undefined}
              title={`${service.name} (${count})`}
              onclick={() => store.navigate(service.route)}
            >
              <span class="nav-item__left">
                <ServiceIcon name={service.icon} size={18} />
                {#if !sidebarCollapsed}
                  <span>{SHORT_NAMES[service.id]}</span>
                {/if}
              </span>
              {#if !sidebarCollapsed}
                <span class="nav-item__right">
                  {#if store.showShortcutHints}
                    <kbd class="rail-kbd">{SERVICE_SHORTCUTS[service.id]}</kbd>
                  {/if}
                  <span
                    class="nav-counter tabular {service.id === 'documents' && count > 0
                      ? 'nav-counter--warn'
                      : ''}"
                  >
                    {count}
                  </span>
                </span>
              {/if}
            </button>
          {/each}
        </div>
      </div>
    </nav>

    <div class="sidebar__footer">
      <div class="sidebar__footer-actions">
        <button
          type="button"
          class="nav-item"
          aria-label={store.theme === 'dark' ? 'Açık temaya geç' : 'Koyu temaya geç'}
          title={store.theme === 'dark' ? 'Açık temaya geç' : 'Koyu temaya geç'}
          onclick={() => store.toggleTheme()}
        >
          <span class="nav-item__left">
            <ServiceIcon name={store.theme === 'dark' ? 'sun' : 'moon'} size={18} />
            {#if !sidebarCollapsed}
              <span>{store.theme === 'dark' ? 'Açık tema' : 'Koyu tema'}</span>
            {/if}
          </span>
        </button>

        <button
          type="button"
          class="nav-item {store.route === 'settings' ? 'nav-item--active' : ''}"
          aria-current={store.route === 'settings' ? 'page' : undefined}
          title="Ayarlar"
          onclick={() => store.navigate('settings')}
        >
          <span class="nav-item__left">
            <ServiceIcon name="settings" size={18} />
            {#if !sidebarCollapsed}
              <span>Ayarlar</span>
            {/if}
          </span>
          {#if store.showShortcutHints && !sidebarCollapsed}
            <kbd class="rail-kbd">G S</kbd>
          {/if}
        </button>
      </div>
    </div>
  </aside>

  <div class="shell__main">
    <header class="topbar">
      <div class="topbar__left">
        <div class="breadcrumb" aria-label="Sayfa konumu">
          <span class="breadcrumb__root">MyLand</span>
          <span class="breadcrumb__sep" aria-hidden="true">/</span>
          <span class="breadcrumb__current">{activeBreadcrumb}</span>
        </div>
        <span class="topbar__date-sep" aria-hidden="true">·</span>
        <time class="topbar__date">{formattedToday}</time>
      </div>

      <button
        type="button"
        class="search-trigger"
        onclick={() => {
          store.commandPaletteOpen = true;
        }}
        aria-label="Hızlı arama ve komut paletini aç"
      >
        <span class="search-trigger__left">
          <ServiceIcon name="search" size={16} />
          <span>Hizmet, görev, not veya belge ara...</span>
        </span>
        {#if store.showShortcutHints}
          <kbd class="search-trigger__kbd">Ctrl+K</kbd>
        {/if}
      </button>
    </header>

    {#if store.isOfflineReadOnly}
      <div class="banner banner--warning" role="status">
        <ServiceIcon name="lock" size={16} />
        <span>
          Çevrimdışı salt okunur mod aktif. Yerel önbellekteki tüm grafik, ısı haritası ve kayıtları
          görüntüleyip arayabilirsiniz; yeni kayıt ve düzenleme işlemleri bağlantı kurulduğunda açılır.
        </span>
      </div>
    {/if}

    {#if store.errorMessage}
      <div class="banner banner--danger" role="alert">
        <span>{store.errorMessage}</span>
        <button type="button" class="banner__dismiss" onclick={() => store.clearBanners()}>
          Kapat
        </button>
      </div>
    {:else if store.noticeMessage}
      <div class="banner banner--info" role="status">
        <span>{store.noticeMessage}</span>
        <button type="button" class="banner__dismiss" onclick={() => store.clearBanners()}>
          Kapat
        </button>
      </div>
    {/if}

    <main class="content">
      <div class="content__inner">
        {@render children()}
      </div>
    </main>
  </div>
</div>

<style>
  .shell {
    display: grid;
    grid-template-columns: var(--rail-w, 248px) minmax(0, 1fr);
    min-height: 100vh;
    background-color: var(--bg);
    color: var(--ink);
  }

  .shell--collapsed {
    grid-template-columns: var(--rail-collapsed-w, 68px) minmax(0, 1fr);
  }

  .sidebar {
    position: sticky;
    top: 0;
    height: 100vh;
    display: flex;
    flex-direction: column;
    gap: var(--s-4);
    padding: var(--s-3);
    background-color: var(--surface);
    border-right: 1px solid var(--line);
    overflow-y: auto;
    overflow-x: hidden;
  }

  .sidebar--collapsed {
    align-items: center;
    padding: var(--s-3) var(--s-2);
  }

  .sidebar__top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
    min-height: var(--row-h, 44px);
    padding-bottom: var(--s-3);
    border-bottom: 1px solid var(--line);
    width: 100%;
  }

  .sidebar--collapsed .sidebar__top {
    flex-direction: column;
    gap: var(--s-2);
  }

  .sidebar__brand {
    display: flex;
    align-items: center;
    gap: var(--s-3);
    min-width: 0;
  }

  .sidebar__mark {
    width: 34px;
    height: 34px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--r-md);
    background-color: var(--action);
    color: var(--action-ink);
    font-size: var(--t-small);
    font-weight: 600;
    letter-spacing: 0.02em;
    flex-shrink: 0;
  }

  .sidebar__brand-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .sidebar__title {
    font-size: var(--t-body);
    font-weight: 600;
    line-height: 1.2;
    color: var(--ink);
  }

  .sidebar__subtitle {
    font-size: var(--t-label);
    color: var(--muted);
    white-space: nowrap;
  }

  .rail-toggle {
    flex-shrink: 0;
    min-width: var(--btn-h);
    height: var(--btn-h);
    padding: 0 var(--s-2);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--s-1);
    border-radius: var(--r-btn);
    border: 1px solid transparent;
    background-color: transparent;
    color: var(--muted);
    cursor: pointer;
  }

  .rail-toggle:hover {
    background-color: var(--hover-bg);
    color: var(--ink);
    border-color: var(--line);
  }

  .sidebar__capture {
    width: 100%;
  }

  .quick-add-btn {
    width: 100%;
    min-height: var(--btn-h);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
    padding: 0 var(--s-3);
    border-radius: var(--r-btn);
    border: 1px solid var(--action);
    background-color: var(--action);
    color: var(--action-ink);
    font-size: var(--t-small);
    font-weight: 600;
    cursor: pointer;
  }

  .quick-add-btn:hover:not(:disabled) {
    background-color: var(--action-hover);
    border-color: var(--action-hover);
  }

  .quick-add-btn:disabled {
    opacity: 0.48;
    cursor: not-allowed;
  }

  .quick-add-btn--collapsed {
    justify-content: center;
    padding: 0;
  }

  .quick-add-btn__left {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
  }

  .quick-add-btn .rail-kbd {
    border-color: color-mix(in oklab, var(--action-ink) 32%, transparent);
    background-color: color-mix(in oklab, var(--action-ink) 12%, transparent);
    color: var(--action-ink);
  }

  .sidebar__nav {
    display: flex;
    flex-direction: column;
    gap: var(--s-4);
    flex: 1;
    width: 100%;
  }

  .sidebar__section {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    width: 100%;
  }

  .sidebar__heading {
    font-size: var(--t-label);
    font-weight: 600;
    letter-spacing: 0.04em;
    color: var(--muted);
    padding: var(--s-1) var(--s-3);
  }

  .sidebar__group {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 100%;
  }

  .nav-item {
    width: 100%;
    min-height: var(--row-h, 44px);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
    padding: 0 var(--s-3);
    border-radius: var(--r-md);
    border: 1px solid transparent;
    background-color: transparent;
    color: var(--muted);
    font-size: var(--t-body);
    font-weight: 500;
    text-align: left;
    cursor: pointer;
  }

  .sidebar--collapsed .nav-item {
    justify-content: center;
    padding: 0;
  }

  .nav-item__left {
    display: inline-flex;
    align-items: center;
    gap: var(--s-3);
    min-width: 0;
  }

  .nav-item__right {
    display: inline-flex;
    align-items: center;
    gap: var(--s-1);
    flex-shrink: 0;
  }

  .nav-item:hover {
    background-color: var(--hover-bg);
    color: var(--ink);
  }

  .nav-item--active {
    background-color: var(--action-soft);
    color: var(--ink);
    border-color: color-mix(in oklab, var(--action) 38%, transparent);
  }

  .nav-counter {
    min-width: 24px;
    padding: 2px var(--s-2);
    border-radius: var(--r-sm);
    background-color: var(--card);
    border: 1px solid var(--line);
    color: var(--muted);
    font-size: var(--t-label);
    font-weight: 600;
    text-align: center;
  }

  .nav-counter--warn {
    background-color: var(--status-warning-bg);
    color: var(--status-warning-ink);
    border-color: color-mix(in oklab, var(--status-warning) 36%, transparent);
  }

  .rail-kbd {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 2px 6px;
    border-radius: var(--r-sm);
    border: 1px solid var(--line);
    background-color: var(--card);
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: var(--t-label);
    line-height: 1.1;
    white-space: nowrap;
  }

  .rail-kbd--tiny {
    padding: 1px 5px;
  }

  .sidebar__footer {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    padding-top: var(--s-3);
    border-top: 1px solid var(--line);
    width: 100%;
  }

  .sidebar__footer-actions {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 100%;
  }

  .shell__main {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .topbar {
    position: sticky;
    top: 0;
    z-index: 20;
    min-height: var(--topbar-h, 52px);
    display: flex;
    flex-wrap: nowrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
    padding: var(--s-1) var(--s-5);
    background-color: var(--bg);
    border-bottom: 1px solid var(--line);
  }

  .topbar__left {
    display: flex;
    align-items: center;
    gap: var(--s-2);
    min-width: 0;
    flex-shrink: 1;
  }

  .breadcrumb {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    font-size: var(--t-small);
    white-space: nowrap;
  }

  .breadcrumb__root {
    color: var(--muted);
    font-weight: 500;
  }

  .breadcrumb__sep,
  .topbar__date-sep {
    color: var(--muted);
  }

  .breadcrumb__current {
    color: var(--ink);
    font-weight: 600;
  }

  .topbar__date {
    font-size: var(--t-small);
    color: var(--muted);
    white-space: nowrap;
  }

  .search-trigger {
    margin-left: auto;
    width: 100%;
    max-width: 340px;
    min-width: 180px;
    min-height: var(--btn-h);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
    padding: 0 var(--s-3);
    border-radius: var(--r-md);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--muted);
    font-size: var(--t-small);
    cursor: pointer;
    text-align: left;
  }

  .search-trigger:hover {
    border-color: color-mix(in oklab, var(--ink) 32%, transparent);
    color: var(--ink);
  }

  .search-trigger__left {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .search-trigger__kbd {
    padding: 2px var(--s-2);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--card);
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: var(--t-label);
    flex-shrink: 0;
  }

  .banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    padding: var(--s-2) var(--s-5);
    border-bottom: 1px solid var(--line);
    font-size: var(--t-small);
    line-height: 1.45;
  }

  .banner--warning {
    justify-content: flex-start;
    background-color: var(--status-warning-bg);
    color: var(--status-warning-ink);
  }

  .banner--danger {
    background-color: var(--status-danger-bg);
    color: var(--status-danger-ink);
  }

  .banner--info {
    background-color: var(--action-soft);
    color: var(--action-soft-ink);
  }

  .banner__dismiss {
    min-height: var(--btn-h);
    padding: 0 var(--s-3);
    border-radius: var(--r-sm);
    border: 1px solid currentColor;
    background-color: transparent;
    color: inherit;
    font-size: var(--t-label);
    font-weight: 500;
    cursor: pointer;
    flex-shrink: 0;
  }

  .content {
    flex: 1;
    padding: var(--s-5);
    min-width: 0;
    overflow-x: clip;
  }

  .content__inner {
    width: 100%;
    max-width: 1320px;
    margin: 0 auto;
    min-width: 0;
  }

  .shell--notes .content { padding: 0; min-height: 0; }
  .shell--notes .content__inner { max-width: none; height: 100%; }

  @media (min-width: 901px) {
    .shell--notes { height: 100dvh; min-height: 0; }
    .shell--notes .shell__main { min-height: 0; }
  }

  @media (max-width: 960px) {
    .topbar__date,
    .topbar__date-sep {
      display: none;
    }
  }

  @media (max-width: 900px) {
    .shell,
    .shell--collapsed {
      grid-template-columns: 1fr;
    }

    .sidebar,
    .sidebar--collapsed {
      position: static;
      height: auto;
      border-right: none;
      border-bottom: 1px solid var(--line);
      align-items: stretch;
    }

    .topbar {
      flex-wrap: wrap;
    }

    .search-trigger {
      max-width: none;
      margin-left: 0;
    }

    .shell--notes .topbar { position: static; }

    .shell--notes .sidebar {
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto auto;
      align-items: center;
      gap: var(--s-1);
    }

    .shell--notes .sidebar__top {
      flex-direction: row;
      justify-content: flex-start;
      padding-bottom: 0;
      border-bottom: 0;
    }

    .shell--notes .rail-toggle { margin-inline-start: auto; }
    .shell--notes .sidebar__capture { grid-area: 1 / 3; }
    .shell--notes .sidebar__footer { grid-area: 1 / 2; }
    .shell--notes .sidebar__nav { grid-area: 2 / 1 / auto / -1; }
    .shell--notes .sidebar__section,
    .shell--notes .sidebar__group { display: contents; }

    .shell--notes .sidebar__nav {
      display: flex;
      flex-flow: row wrap;
      gap: var(--s-1);
    }

    .shell--notes .sidebar__heading,
    .shell--notes .nav-item__right { display: none; }
    .shell--notes .nav-item {
      width: auto;
      min-width: var(--btn-h);
      padding-inline: var(--s-2);
      font-size: var(--t-small);
    }
    .shell--notes .nav-item__left { gap: var(--s-2); }
    .shell--notes .sidebar__footer { margin: 0; padding: 0; border: 0; }
    .shell--notes .sidebar__footer-actions { flex-direction: row; }
    .shell--notes .quick-add-btn--collapsed { min-width: var(--btn-h); }

    .topbar,
    .content,
    .banner {
      padding-left: var(--s-4);
      padding-right: var(--s-4);
    }
  }

  @media (max-width: 500px) {
    .shell--notes .sidebar__subtitle,
    .shell--notes .rail-kbd { display: none; }
  }
</style>
