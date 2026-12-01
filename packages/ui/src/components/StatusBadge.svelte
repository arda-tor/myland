<script lang="ts">
  interface Props {
    online: boolean;
    syncing?: boolean;
    onlineLabel?: string;
    offlineLabel?: string;
    syncingLabel?: string;
    class?: string;
  }

  let {
    online,
    syncing = false,
    onlineLabel = 'Çevrimiçi',
    offlineLabel = 'Çevrimdışı · Salt okunur',
    syncingLabel = 'Eşitleniyor',
    class: className = ''
  }: Props = $props();

  const statusTone = $derived(syncing ? 'syncing' : online ? 'online' : 'offline');
  const statusText = $derived(syncing ? syncingLabel : online ? onlineLabel : offlineLabel);
</script>

<span class="status-badge status-badge--{statusTone} {className}" role="status" aria-live="polite">
  <span class="status-badge__dot" aria-hidden="true"></span>
  <span class="status-badge__text">{statusText}</span>
</span>

<style>
  .status-badge {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    min-height: 32px;
    padding: var(--s-1) var(--s-3);
    border-radius: var(--r-sm);
    border: 1px solid var(--line);
    font-size: var(--t-label);
    font-weight: 500;
    line-height: 1.3;
    white-space: nowrap;
  }

  .status-badge__dot {
    width: 8px;
    height: 8px;
    border-radius: 999px;
    flex-shrink: 0;
  }

  .status-badge--online {
    background-color: var(--status-success-bg);
    color: var(--status-success-ink);
    border-color: color-mix(in oklab, var(--status-success) 34%, transparent);
  }

  .status-badge--online .status-badge__dot {
    background-color: var(--status-success);
  }

  .status-badge--offline {
    background-color: var(--status-warning-bg);
    color: var(--status-warning-ink);
    border-color: color-mix(in oklab, var(--status-warning) 36%, transparent);
  }

  .status-badge--offline .status-badge__dot {
    background-color: var(--status-warning);
  }

  .status-badge--syncing {
    background-color: var(--action-soft);
    color: var(--action-soft-ink);
    border-color: color-mix(in oklab, var(--action) 34%, transparent);
  }

  .status-badge--syncing .status-badge__dot {
    background-color: var(--action);
  }
</style>
