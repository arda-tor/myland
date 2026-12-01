export type PersonalServiceId =
  | 'tasks'
  | 'notes'
  | 'finance'
  | 'documents';

export type ShellRoute =
  | 'dashboard'
  | 'services'
  | 'settings'
  | PersonalServiceId;

export type ServiceCategory =
  | 'Verimlilik'
  | 'Bilgi ve Arşiv'
  | 'Finansal Takip';

export type ServiceIconName =
  | 'check-square'
  | 'file-text'
  | 'wallet'
  | 'folder-archive';

export interface PersonalServiceDefinition {
  readonly id: PersonalServiceId;
  readonly name: string;
  readonly category: ServiceCategory;
  readonly shortDescription: string;
  readonly icon: ServiceIconName;
  readonly route: PersonalServiceId;
  readonly favoriteDefault: boolean;
  readonly keywords: readonly string[];
}

const BUILTIN_SERVICES: readonly PersonalServiceDefinition[] = [
  {
    id: 'tasks',
    name: 'Görevler ve Alışkanlıklar',
    category: 'Verimlilik',
    shortDescription:
      'Günlük görevleri önceliklendirin ve haftalık alışkanlık serilerini takip edin.',
    icon: 'check-square',
    route: 'tasks',
    favoriteDefault: true,
    keywords: ['görev', 'alışkanlık', 'yapılacak', 'hedef', 'seri'],
  },
  {
    id: 'notes',
    name: 'Notlar ve Bilgi Kasası',
    category: 'Bilgi ve Arşiv',
    shortDescription:
      'Markdown notlarını etiketlerle düzenleyin, sabitleyin ve çevrimdışı arayın.',
    icon: 'file-text',
    route: 'notes',
    favoriteDefault: true,
    keywords: ['not', 'markdown', 'bilgi', 'etiket', 'arşiv'],
  },
  {
    id: 'finance',
    name: 'Finans ve Abonelikler',
    category: 'Finansal Takip',
    shortDescription:
      'TRY, USD ve EUR gelir-gider hareketlerini ve yaklaşan abonelik yenilemelerini izleyin.',
    icon: 'wallet',
    route: 'finance',
    favoriteDefault: true,
    keywords: ['finans', 'gelir', 'gider', 'abonelik', 'bütçe', 'fatura'],
  },
  {
    id: 'documents',
    name: 'Belge ve Evrak Arşivi',
    category: 'Bilgi ve Arşiv',
    shortDescription:
      'Sözleşme, garanti ve resmi belgeleri son geçerlilik tarihleriyle saklayın.',
    icon: 'folder-archive',
    route: 'documents',
    favoriteDefault: true,
    keywords: ['belge', 'evrak', 'garanti', 'sözleşme', 'pasaport', 'dosya'],
  },
];

export class ModuleRegistry {
  private readonly modules = new Map<PersonalServiceId, PersonalServiceDefinition>();

  constructor(initial: readonly PersonalServiceDefinition[] = BUILTIN_SERVICES) {
    for (const item of initial) {
      this.register(item);
    }
  }

  register(service: PersonalServiceDefinition): void {
    this.modules.set(service.id, service);
  }

  listAll(): PersonalServiceDefinition[] {
    return Array.from(this.modules.values());
  }

  getById(id: PersonalServiceId): PersonalServiceDefinition | undefined {
    return this.modules.get(id);
  }

  listByCategory(): Map<ServiceCategory, PersonalServiceDefinition[]> {
    const grouped = new Map<ServiceCategory, PersonalServiceDefinition[]>();
    for (const service of this.modules.values()) {
      const existing = grouped.get(service.category) ?? [];
      existing.push(service);
      grouped.set(service.category, existing);
    }
    return grouped;
  }

  defaultFavorites(): PersonalServiceId[] {
    return this.listAll()
      .filter((service) => service.favoriteDefault)
      .map((service) => service.id);
  }

  search(query: string): PersonalServiceDefinition[] {
    const normalized = query.trim().toLocaleLowerCase('tr-TR');
    if (normalized.length === 0) {
      return this.listAll();
    }
    return this.listAll().filter((service) => {
      const haystack = [
        service.name,
        service.category,
        service.shortDescription,
        ...service.keywords,
      ]
        .join(' ')
        .toLocaleLowerCase('tr-TR');
      return haystack.includes(normalized);
    });
  }
}

export const defaultModuleRegistry = new ModuleRegistry();
