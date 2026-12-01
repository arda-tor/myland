<script lang="ts">
  import { Badge, Button, Card, Input, PageHeader, StatusBadge } from '@myland/ui';
  import type { MyLandAppStore } from '../lib/state/appStore.svelte.js';
  import { formatDateTime } from '../lib/utils/dates.js';

  interface Props {
    store: MyLandAppStore;
  }

  let { store }: Props = $props();

  let serverUrl = $state('');
  let authMode = $state<'login' | 'setup'>('login');
  let email = $state('');
  let displayName = $state('');
  let password = $state('');

  const authDisabled = $derived(
    store.client.supportsOfflineSimulation && store.isOfflineReadOnly
  );

  const totalCachedRecords = $derived(
    store.tasks.length +
      store.habits.length +
      store.notes.length +
      store.transactions.length +
      store.subscriptions.length +
      store.documents.length
  );

  $effect(() => {
    if (!serverUrl && store.syncStatus.server_url) {
      serverUrl = store.syncStatus.server_url;
    }
  });

  async function handleSaveServerUrl(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    await store.updateServerUrl(serverUrl);
  }

  async function handleAuthSubmit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (authMode === 'setup') {
      const ok = await store.setup({
        email: email.trim(),
        display_name: displayName.trim(),
        password,
      });
      if (ok) password = '';
    } else {
      const ok = await store.login({
        email: email.trim(),
        password,
      });
      if (ok) password = '';
    }
  }
</script>

<PageHeader
  eyebrow="Sistem"
  title="Ayarlar ve bağlantı"
  subtitle="VPS sunucu bağlantısını, oturum bilgilerini, tema tercihini ve çevrimdışı önbellek durumunu yönetin."
/>

<div class="stack-lg">
  <div class="grid-two">
    <Card title="Profil, bağlantı ve eşitleme">
      {#snippet headerActions()}
        <StatusBadge online={store.isOnline} syncing={store.syncing} />
      {/snippet}

      <div class="stack-md">
        <dl class="meta-list">
          <div class="meta-row">
            <dt>Çalışma ortamı</dt>
            <dd>
              <Badge
                tone="neutral"
                label={store.client.runtimeMode === 'tauri'
                  ? 'Tauri v2 Masaüstü (SQLite WAL + FTS5)'
                  : 'Tarayıcı Önizleme (Yerel Önbellek)'}
              />
            </dd>
          </div>
          <div class="meta-row">
            <dt>Yerel önbellek</dt>
            <dd class="tabular">{totalCachedRecords} kayıt</dd>
          </div>
          <div class="meta-row">
            <dt>Son eşitleme</dt>
            <dd class="tabular">{formatDateTime(store.syncStatus.last_synced_at)}</dd>
          </div>
          <div class="meta-row">
            <dt>Oturum durumu</dt>
            <dd>{store.syncStatus.authenticated ? 'Etkin oturum' : 'Oturum kapalı'}</dd>
          </div>
        </dl>

        <form class="stack-md" onsubmit={handleSaveServerUrl}>
          <Input
            label="VPS sunucu adresi"
            placeholder="https://myland.ornek.com"
            bind:value={serverUrl}
          />
          <div class="row-inline">
            <Button variant="secondary" type="submit">Adresi kaydet</Button>
            <Button
              variant="primary"
              disabled={store.syncing}
              onclick={() => store.syncNow()}
            >
              Şimdi eşitle
            </Button>
          </div>
        </form>
      </div>
    </Card>

    <Card title="Görünüm, kısayollar ve çevrimdışı test">
      <div class="stack-md">
        <div class="stack-sm">
          <p class="section-label">Tema tercihi</p>
          <p class="text-muted">
            Varsayılan koyu akşam teması veya yüksek okunurluklu açık gündüz teması arasında geçiş yapın.
          </p>
          <div class="row-inline">
            <Button
              variant={store.theme === 'dark' ? 'primary' : 'secondary'}
              onclick={() => store.setTheme('dark')}
            >
              Koyu tema
            </Button>
            <Button
              variant={store.theme === 'light' ? 'primary' : 'secondary'}
              onclick={() => store.setTheme('light')}
            >
              Açık tema
            </Button>
          </div>
        </div>

        <div class="sim-divider stack-sm">
          <p class="section-label">Kısayol tuşlarını göster (M)</p>
          <p class="text-muted">
            Klavye kısayol rozetlerini arayüzde görünür yapın veya gizleyin. Kısayollar gizliyken de çalışmaya devam eder.
          </p>
          <div class="row-inline">
            <Button
              variant={!store.showShortcutHints ? 'primary' : 'secondary'}
              onclick={() => store.setShortcutHints(false)}
            >
              Gizli
            </Button>
            <Button
              variant={store.showShortcutHints ? 'primary' : 'secondary'}
              onclick={() => store.setShortcutHints(true)}
            >
              Göster
            </Button>
          </div>
        </div>

        {#if store.client.supportsOfflineSimulation}
          <div class="sim-divider stack-sm">
            <p class="section-label">Çevrimdışı salt okunur mod testi</p>
            <p class="text-muted">
              Tarayıcı önizlemesinde VPS erişimi kesildiğinde okuma/arama davranışını ve yazma korumasını test edin.
            </p>
            <div class="row-inline">
              <Button
                variant={store.isOnline ? 'primary' : 'secondary'}
                onclick={() => store.setSimulatedOffline(false)}
              >
                Çevrimiçi yap
              </Button>
              <Button
                variant={store.isOfflineReadOnly ? 'primary' : 'secondary'}
                onclick={() => store.setSimulatedOffline(true)}
              >
                Çevrimdışı dene
              </Button>
            </div>
          </div>
        {/if}
      </div>
    </Card>
  </div>

  <Card
    title="Sunucu kimlik doğrulaması"
    subtitle="Tek kullanıcılı kişisel MyLand sunucusuna giriş yapın veya ilk kurulumu tamamlayın."
  >
    {#snippet headerActions()}
      <div class="row-inline">
        <Button
          variant={authMode === 'login' ? 'primary' : 'secondary'}
          onclick={() => (authMode = 'login')}
        >
          Giriş yap
        </Button>
        <Button
          variant={authMode === 'setup' ? 'primary' : 'secondary'}
          onclick={() => (authMode = 'setup')}
        >
          İlk kurulum
        </Button>
      </div>
    {/snippet}

    <form class="auth-form stack-md" onsubmit={handleAuthSubmit}>
      <div class="form-grid">
        <Input
          label="E-posta adresi"
          type="email"
          placeholder="kullanici@ornek.com"
          required
          disabled={authDisabled}
          bind:value={email}
        />
        {#if authMode === 'setup'}
          <Input
            label="Görünen ad"
            placeholder="Arda Tor"
            required
            disabled={authDisabled}
            bind:value={displayName}
          />
        {/if}
        <Input
          label="Parola"
          type="password"
          hint={authMode === 'setup' ? 'En az 12 karakter olmalıdır.' : undefined}
          required
          disabled={authDisabled}
          bind:value={password}
        />
      </div>

      <div class="row-between">
        <Button variant="secondary" onclick={() => store.logout(false)}>
          Oturumu kapat
        </Button>
        <Button variant="primary" type="submit" disabled={authDisabled}>
          {authMode === 'setup' ? 'Kurulumu tamamla' : 'Oturum aç'}
        </Button>
      </div>
    </form>
  </Card>
</div>

<style>
  .meta-list {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    margin: 0;
  }

  .meta-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    padding-bottom: var(--s-2);
    border-bottom: 1px solid var(--line);
    font-size: var(--t-small);
  }

  .meta-row dt {
    color: var(--muted);
  }

  .meta-row dd {
    margin: 0;
    color: var(--ink);
    font-weight: 500;
  }

  .section-label {
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
  }

  .sim-divider {
    padding-top: var(--s-4);
    border-top: 1px solid var(--line);
  }

  .auth-form {
    max-width: 720px;
  }
</style>
