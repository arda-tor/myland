<script lang="ts">
  import type { Snippet } from 'svelte';
  import { Button, StatusBadge } from '@myland/ui';
  import ServiceIcon from './ServiceIcon.svelte';
  import { defaultModuleRegistry } from '../modules/registry.js';
  import type { MyLandAppStore } from '../state/appStore.svelte.js';

  interface Props {
    store: MyLandAppStore;
    children: Snippet;
  }

  let { store, children }: Props = $props();

  const favoriteServices = $derived(
    store.favorites
      .map((id) => defaultModuleRegistry.getById(id))
      .filter((item): item is NonNullable<typeof item> => item !== undefined)
  );
</script>

<div class="shell">
  <aside class="sidebar" aria-label="Ana gezinme">
    <div class="sidebar__brand">
      <div class="sidebar__mark" aria-hidden="true">ML</div>
      <div class="sidebar__brand-text">
        <span class="sidebar__title">MyLand</span>
        <span class="sidebar__subtitle">Kişisel kontrol merkezi</span>
      </div>
    </div>

    <nav class="sidebar__nav">
      <div class="sidebar__group">
        <button
          type="button"
          class="nav-item {store.route === 'dashboard' ? 'nav-item--active' : ''}"
          aria-current={store.route === 'dashboard' ? 'page' : undefined}
          onclick={() => store.navigate('dashboard')}
        >
          <ServiceIcon name="layout-grid" />
          <span>Ana Panel</span>
        </button>

        <button
          type="button"
          class="nav-item {store.route === 'services' ? 'nav-item--active' : ''}"
          aria-current={store.route === 'services' ? 'page' : undefined}
          onclick={() => store.navigate('services')}
        >
          <ServiceIcon name="compass" />
          <span>Hizmetler</span>
        </button>
      </div>

      <div class="sidebar__section">
        <p class="sidebar__heading">Favori hizmetler</p>
        {#if favoriteServices.length === 0}
          <p class="sidebar__empty">Hizmetler dizininden favori ekleyin.</p>
        {:else}
          <div class="sidebar__group">
            {#each favoriteServices as service (service.id)}
              <button
                type="button"
                class="nav-item {store.route === service.route ? 'nav-item--active' : ''}"
                aria-current={store.route === service.route ? 'page' : undefined}
                onclick={() => store.navigate(service.route)}
              >
                <ServiceIcon name={service.icon} />
                <span>{service.name}</span>
              </button>
            {/each}
          </div>
        {/if}
      </div>
    </nav>

    <div class="sidebar__footer">
      <button
        type="button"
        class="nav-item {store.route === 'settings' ? 'nav-item--active' : ''}"
        aria-current={store.route === 'settings' ? 'page' : undefined}
        onclick={() => store.navigate('settings')}
      >
        <ServiceIcon name="settings" />
        <span>Ayarlar</span>
      </button>
    </div>
  </aside>

  <div class="shell__main">
    <header class="topbar">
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
        <kbd class="search-trigger__kbd">Ctrl+K</kbd>
      </button>

      <div class="topbar__actions">
        <StatusBadge online={store.isOnline} syncing={store.syncing} />

        {#if store.client.supportsOfflineSimulation}
          <Button
            variant="secondary"
            onclick={() => store.setSimulatedOffline(!store.isOfflineReadOnly)}
            ariaLabel={store.isOfflineReadOnly
              ? 'Çevrimiçi moda dön'
              : 'Çevrimdışı salt okunur modu dene'}
          >
            {store.isOfflineReadOnly ? 'Çevrimiçi yap' : 'Çevrimdışı dene'}
          </Button>
        {/if}

        <Button
          variant="secondary"
          disabled={store.syncing}
          onclick={() => store.syncNow()}
          ariaLabel="Sunucuyla eşitle"
          title="Sunucuyla eşitle"
        >
          <ServiceIcon name="refresh" size={16} />
          <span>Eşitle</span>
        </Button>

        <Button
          variant="secondary"
          iconOnly
          onclick={() => store.toggleTheme()}
          ariaLabel={store.theme === 'dark' ? 'Açık temaya geç' : 'Koyu temaya geç'}
          title={store.theme === 'dark' ? 'Açık tema' : 'Koyu tema'}
        >
          <ServiceIcon name={store.theme === 'dark' ? 'sun' : 'moon'} size={18} />
        </Button>
      </div>
    </header>

    {#if store.isOfflineReadOnly}
      <div class="banner banner--warning" role="status">
        <ServiceIcon name="lock" size={16} />
        <span>
          Çevrimdışı salt okunur mod aktif. Yerel önbellekteki tüm kayıtları görüntüleyebilir ve
          arayabilirsiniz; yeni ekleme, düzenleme ve silme işlemleri bağlantı kurulduğunda açılır.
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
    grid-template-columns: 264px minmax(0, 1fr);
    min-height: 100vh;
    background-color: var(--bg);
    color: var(--ink);
  }

  .sidebar {
    position: sticky;
    top: 0;
    height: 100vh;
    display: flex;
    flex-direction: column;
    gap: var(--s-5);
    padding: var(--s-5) var(--s-4);
    background-color: var(--surface);
    border-right: 1px solid var(--line);
    overflow-y: auto;
  }

  .sidebar__brand {
    display: flex;
    align-items: center;
    gap: var(--s-3);
    padding-bottom: var(--s-4);
    border-bottom: 1px solid var(--line);
  }

  .sidebar__mark {
    width: 38px;
    height: 38px;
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
    line-height: 1.25;
    color: var(--ink);
  }

  .sidebar__subtitle {
    font-size: var(--t-label);
    color: var(--muted);
  }

  .sidebar__nav {
    display: flex;
    flex-direction: column;
    gap: var(--s-5);
    flex: 1;
  }

  .sidebar__section {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
  }

  .sidebar__heading {
    font-size: var(--t-label);
    font-weight: 500;
    color: var(--muted);
    padding: 0 var(--s-3);
  }

  .sidebar__empty {
    font-size: var(--t-small);
    color: var(--muted);
    padding: 0 var(--s-3);
  }

  .sidebar__group {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
  }

  .sidebar__footer {
    padding-top: var(--s-4);
    border-top: 1px solid var(--line);
  }

  .nav-item {
    width: 100%;
    min-height: var(--btn-h);
    display: flex;
    align-items: center;
    gap: var(--s-3);
    padding: var(--s-2) var(--s-3);
    border-radius: var(--r-md);
    border: 1px solid transparent;
    background-color: transparent;
    color: var(--muted);
    font-size: var(--t-body);
    font-weight: 500;
    text-align: left;
    cursor: pointer;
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

  .shell__main {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .topbar {
    position: sticky;
    top: 0;
    z-index: 20;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
    padding: var(--s-4) var(--s-6);
    background-color: var(--bg);
    border-bottom: 1px solid var(--line);
  }

  .search-trigger {
    flex: 1 1 280px;
    max-width: 460px;
    min-height: var(--btn-h);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    padding: 0 var(--s-4);
    border-radius: var(--r-md);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--muted);
    font-size: var(--t-body);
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

  .topbar__actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s-3);
  }

  .banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    padding: var(--s-3) var(--s-6);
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
    padding: var(--s-6);
  }

  .content__inner {
    width: 100%;
    max-width: 1200px;
    margin: 0 auto;
  }

  @media (max-width: 960px) {
    .shell {
      grid-template-columns: 1fr;
    }

    .sidebar {
      position: static;
      height: auto;
      border-right: none;
      border-bottom: 1px solid var(--line);
    }

    .topbar,
    .content,
    .banner {
      padding-left: var(--s-4);
      padding-right: var(--s-4);
    }
  }
</style>
