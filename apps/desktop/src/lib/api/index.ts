import type { MyLandClient } from './client.js';
import { TauriMyLandClient } from './tauriAdapter.js';
import { WebFallbackMyLandClient } from './webFallbackAdapter.js';

export * from './client.js';
export { TauriMyLandClient } from './tauriAdapter.js';
export { WebFallbackMyLandClient } from './webFallbackAdapter.js';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export function createMyLandClient(): MyLandClient {
  if (isTauriRuntime()) {
    return new TauriMyLandClient();
  }
  return new WebFallbackMyLandClient();
}
