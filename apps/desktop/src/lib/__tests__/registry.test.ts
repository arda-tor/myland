import { describe, expect, it } from 'vitest';
import { defaultModuleRegistry, ModuleRegistry } from '../modules/registry.js';

describe('Personal e-Devlet ModuleRegistry', () => {
  it('registers all four v1 personal services with default favorites', () => {
    const all = defaultModuleRegistry.listAll();
    expect(all.map((s) => s.id)).toEqual(['tasks', 'notes', 'finance', 'documents']);
    expect(defaultModuleRegistry.defaultFavorites()).toEqual([
      'tasks',
      'notes',
      'finance',
      'documents',
    ]);
  });

  it('groups services cleanly by Turkish category', () => {
    const grouped = defaultModuleRegistry.listByCategory();
    expect(grouped.get('Verimlilik')?.map((s) => s.id)).toEqual(['tasks']);
    expect(grouped.get('Bilgi ve Arşiv')?.map((s) => s.id)).toEqual(['notes', 'documents']);
    expect(grouped.get('Finansal Takip')?.map((s) => s.id)).toEqual(['finance']);
  });

  it('searches services using Turkish keywords and descriptions', () => {
    const financeHits = defaultModuleRegistry.search('abonelik');
    expect(financeHits.map((s) => s.id)).toEqual(['finance']);

    const docHits = defaultModuleRegistry.search('garanti');
    expect(docHits.map((s) => s.id)).toEqual(['documents']);

    const customRegistry = new ModuleRegistry([]);
    customRegistry.register({
      id: 'tasks',
      name: 'Görevler',
      category: 'Verimlilik',
      shortDescription: 'Günlük planlama',
      icon: 'check-square',
      route: 'tasks',
      favoriteDefault: false,
      keywords: ['plan'],
    });
    expect(customRegistry.defaultFavorites()).toEqual([]);
    expect(customRegistry.getById('tasks')?.name).toBe('Görevler');
  });
});
