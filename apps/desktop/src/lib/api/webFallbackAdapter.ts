import { daysUntil, todayIsoDate } from '../utils/dates.js';
import type { Currency } from '../utils/money.js';
import {
  ClientApiError,
  OfflineReadOnlyError,
  type AuthResponse,
  type ConnectivityState,
  type CreateDocumentRequest,
  type CreateHabitLogRequest,
  type CreateHabitRequest,
  type CreateNoteRequest,
  type CreateSubscriptionRequest,
  type CreateTaskRequest,
  type CreateTransactionRequest,
  type CurrencyTotals,
  type DashboardSummary,
  type DocumentRecord,
  type Habit,
  type HabitLog,
  type LoginRequest,
  type MyLandClient,
  type Note,
  type ReminderItem,
  type SearchHit,
  type SetupRequest,
  type Subscription,
  type SyncStatus,
  type Task,
  type Transaction,
  type UpdateDocumentRequest,
  type UpdateHabitRequest,
  type UpdateNoteRequest,
  type UpdateSubscriptionRequest,
  type UpdateTaskRequest,
  type UpdateTransactionRequest,
} from './client.js';

function nextId(prefix: string): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID();
  }
  return `${prefix}-${Date.now()}-${Math.floor(Math.random() * 100_000)}`;
}

function offsetDate(daysFromToday: number): string {
  const d = new Date();
  d.setDate(d.getDate() + daysFromToday);
  const year = d.getFullYear();
  const month = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${year}-${month}-${day}`;
}

interface CacheState {
  tasks: Task[];
  habits: Habit[];
  habitLogs: HabitLog[];
  notes: Note[];
  transactions: Transaction[];
  subscriptions: Subscription[];
  documents: DocumentRecord[];
}

function createInitialDemoCache(): CacheState {
  const now = new Date().toISOString();
  const habitWalkId = '01950000-0000-7000-8000-000000000101';
  const habitReadId = '01950000-0000-7000-8000-000000000102';

  return {
    tasks: [
      {
        id: '01950000-0000-7000-8000-000000000001',
        title: 'Pasaport yenileme randevusu al',
        description: 'Biyometrik fotoğraf ve harç dekontunu hazırla.',
        status: 'in_progress',
        priority: 'high',
        due_date: offsetDate(4),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000002',
        title: 'Elektrik ve internet otomatik ödeme kontrolü',
        description: 'Aylık fatura limitlerini banka ekranından doğrula.',
        status: 'todo',
        priority: 'medium',
        due_date: offsetDate(9),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000003',
        title: 'Sunucu PostgreSQL yedek doğrulaması',
        description: 'Haftalık pg_dump arşivinin geri yükleme testi tamamlandı.',
        status: 'done',
        priority: 'low',
        due_date: todayIsoDate(),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
    ],
    habits: [
      {
        id: habitWalkId,
        name: '30 dakika yürüyüş',
        target_per_week: 5,
        active: true,
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: habitReadId,
        name: 'Teknik okuma',
        target_per_week: 4,
        active: true,
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
    ],
    habitLogs: [
      {
        id: '01950000-0000-7000-8000-000000000201',
        habit_id: habitWalkId,
        logged_date: offsetDate(-2),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000202',
        habit_id: habitWalkId,
        logged_date: offsetDate(-1),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000203',
        habit_id: habitReadId,
        logged_date: todayIsoDate(),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
    ],
    notes: [
      {
        id: '01950000-0000-7000-8000-000000000301',
        title: 'MyLand VPS Yedekleme Planı',
        content_markdown:
          '# Günlük Yedekleme\n\n- PostgreSQL `pg_dump` çıktısı şifreli arşive alınır.\n- Belgeler dizini haftalık rsync ile ikinci diske aktarılır.\n- **Kurtarma testi** her ayın ilk pazar günü yapılır.',
        tags: ['sunucu', 'altyapı'],
        pinned: true,
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000302',
        title: 'Ev Taşınma Kontrol Listesi',
        content_markdown:
          '## Abonelik Devri\n\n- Doğalgaz ve elektrik sayaç fotoğrafı\n- Fiber internet nakil başvurusu\n- Adres kayıt bildirimi',
        tags: ['ev', 'resmi'],
        pinned: false,
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
    ],
    transactions: [
      {
        id: '01950000-0000-7000-8000-000000000401',
        kind: 'income',
        amount: { minor_units: 6_500_000, currency: 'TRY' },
        category: 'Maaş',
        description: 'Aylık düzenli gelir',
        occurred_on: offsetDate(-5),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000402',
        kind: 'expense',
        amount: { minor_units: 1_850_000, currency: 'TRY' },
        category: 'Kira',
        description: 'Aylık konut kirası',
        occurred_on: offsetDate(-3),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000403',
        kind: 'expense',
        amount: { minor_units: 342_500, currency: 'TRY' },
        category: 'Market',
        description: 'Haftalık mutfak harcaması',
        occurred_on: offsetDate(-1),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000404',
        kind: 'expense',
        amount: { minor_units: 1_200, currency: 'EUR' },
        category: 'Sunucu',
        description: 'VPS barındırma gideri',
        occurred_on: offsetDate(-2),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
    ],
    subscriptions: [
      {
        id: '01950000-0000-7000-8000-000000000501',
        name: 'Hetzner Bulut Sunucu',
        amount: { minor_units: 899, currency: 'EUR' },
        billing_cycle: 'monthly',
        next_renewal_date: offsetDate(11),
        active: true,
        notes: 'MyLand VPS ana sunucu',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000502',
        name: 'Fiber İnternet',
        amount: { minor_units: 59_900, currency: 'TRY' },
        billing_cycle: 'monthly',
        next_renewal_date: offsetDate(6),
        active: true,
        notes: '100 Mbps limitsiz paket',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
    ],
    documents: [
      {
        id: '01950000-0000-7000-8000-000000000601',
        title: 'Kira Sözleşmesi 2026',
        category: 'Sözleşme',
        file_name: 'kira-sozlesmesi-2026.pdf',
        mime_type: 'application/pdf',
        size_bytes: 412_880,
        sha256: '4f3a9c8e12b709c41f78e2309b5169d124a9f0c41e21d9f8a1223b56c7701d9e',
        expires_on: offsetDate(22),
        notes: 'Yıllık yenileme görüşmesi için 30 gün önceden hatırlatma.',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000602',
        title: 'Dizüstü Bilgisayar Garanti Belgesi',
        category: 'Garanti',
        file_name: 'laptop-garanti.pdf',
        mime_type: 'application/pdf',
        size_bytes: 189_440,
        sha256: '9c1d4b88e2f0a34177b129e044f5c78a12930b61e44d5f809c2b33a7e0f12445',
        expires_on: offsetDate(195),
        notes: '24 ay yetkili servis garantisi.',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
    ],
  };
}

/**
 * Browser preview & web fallback adapter.
 *
 * Mirrors the exact Offline Read-Only contract of `MyLandLocalEngine`:
 * - All reads and universal search serve from local cached state offline.
 * - Every write mutation strictly checks connectivity and throws `OfflineReadOnlyError`
 *   without mutating cached state when `connectivity === 'offline_read_only'`.
 */
export class WebFallbackMyLandClient implements MyLandClient {
  readonly runtimeMode = 'web' as const;
  readonly supportsOfflineSimulation = true;

  private cache: CacheState;
  private connectivity: ConnectivityState = 'online';
  private serverUrl: string;
  private authenticated = true;
  private lastCursor: string | null;
  private lastSyncedAt: string | null;

  constructor(options?: { initialOffline?: boolean; serverUrl?: string }) {
    this.cache = createInitialDemoCache();
    this.serverUrl = options?.serverUrl ?? 'http://127.0.0.1:8080';
    this.connectivity = options?.initialOffline ? 'offline_read_only' : 'online';
    const now = new Date().toISOString();
    this.lastCursor = now;
    this.lastSyncedAt = now;
  }

  private ensureOnline(): void {
    if (this.connectivity !== 'online') {
      throw new OfflineReadOnlyError();
    }
  }

  async bootstrap(): Promise<SyncStatus> {
    return this.getSyncStatus();
  }

  async syncNow(): Promise<SyncStatus> {
    if (this.connectivity === 'online') {
      const now = new Date().toISOString();
      this.lastCursor = now;
      this.lastSyncedAt = now;
    }
    return this.getSyncStatus();
  }

  async getSyncStatus(): Promise<SyncStatus> {
    return {
      connectivity: this.connectivity,
      last_cursor: this.lastCursor,
      last_synced_at: this.lastSyncedAt,
      server_url: this.serverUrl,
      authenticated: this.authenticated,
    };
  }

  async setServerUrl(serverUrl: string): Promise<SyncStatus> {
    const trimmed = serverUrl.trim();
    if (!trimmed) {
      throw new ClientApiError('validation_error', 'Sunucu adresi boş olamaz.', 400);
    }
    this.serverUrl = trimmed.replace(/\/+$/, '');
    return this.getSyncStatus();
  }

  async setSimulatedOffline(offline: boolean): Promise<SyncStatus> {
    this.connectivity = offline ? 'offline_read_only' : 'online';
    if (!offline) {
      const now = new Date().toISOString();
      this.lastCursor = now;
      this.lastSyncedAt = now;
    }
    return this.getSyncStatus();
  }

  async setup(req: SetupRequest): Promise<AuthResponse> {
    this.ensureOnline();
    if (!req.email.trim() || !req.display_name.trim() || req.password.length < 12) {
      throw new ClientApiError(
        'validation_error',
        'Geçerli e-posta, ad ve en az 12 karakterlik parola girin.',
        400
      );
    }
    this.authenticated = true;
    const now = new Date().toISOString();
    return {
      tokens: {
        access_token: 'demo-access-token',
        refresh_token: 'demo-refresh-token',
        token_type: 'Bearer',
        expires_in_seconds: 900,
      },
      user: {
        id: nextId('user'),
        email: req.email.trim(),
        display_name: req.display_name.trim(),
        created_at: now,
      },
    };
  }

  async login(req: LoginRequest): Promise<AuthResponse> {
    this.ensureOnline();
    if (!req.email.trim() || !req.password) {
      throw new ClientApiError('validation_error', 'E-posta ve parola gerekli.', 400);
    }
    this.authenticated = true;
    const now = new Date().toISOString();
    return {
      tokens: {
        access_token: 'demo-access-token',
        refresh_token: 'demo-refresh-token',
        token_type: 'Bearer',
        expires_in_seconds: 900,
      },
      user: {
        id: nextId('user'),
        email: req.email.trim(),
        display_name: 'Arda Tor',
        created_at: now,
      },
    };
  }

  async logout(clearLocalCache = false): Promise<void> {
    this.authenticated = false;
    if (clearLocalCache) {
      this.cache = {
        tasks: [],
        habits: [],
        habitLogs: [],
        notes: [],
        transactions: [],
        subscriptions: [],
        documents: [],
      };
    }
  }

  async getDashboardSummary(): Promise<DashboardSummary> {
    const today = todayIsoDate();
    const [yearStr, monthStr] = today.split('-');
    const openTasks = this.cache.tasks.filter((t) => t.status !== 'done').length;
    const completedToday = this.cache.tasks.filter(
      (t) => t.status === 'done' && t.updated_at.slice(0, 10) === today
    ).length;

    const sevenDaysAgo = offsetDate(-6);
    const habitLogsThisWeek = this.cache.habitLogs.filter(
      (log) => log.logged_date >= sevenDaysAgo
    ).length;

    const totalsMap = new Map<Currency, CurrencyTotals>();
    for (const tx of this.cache.transactions) {
      if (tx.occurred_on.startsWith(`${yearStr}-${monthStr}`)) {
        const current = totalsMap.get(tx.amount.currency) ?? {
          currency: tx.amount.currency,
          income_minor_units: 0,
          expense_minor_units: 0,
          net_minor_units: 0,
        };
        if (tx.kind === 'income') {
          current.income_minor_units += tx.amount.minor_units;
        } else {
          current.expense_minor_units += tx.amount.minor_units;
        }
        current.net_minor_units = current.income_minor_units - current.expense_minor_units;
        totalsMap.set(tx.amount.currency, current);
      }
    }

    const upcomingReminders: ReminderItem[] = [];
    for (const task of this.cache.tasks) {
      if (task.status !== 'done' && task.due_date) {
        const diff = daysUntil(task.due_date);
        if (diff !== null && diff <= 14) {
          upcomingReminders.push({
            id: task.id,
            module: 'tasks',
            kind: 'task_due',
            title: task.title,
            due_date: task.due_date,
            days_remaining: diff,
          });
        }
      }
    }
    for (const sub of this.cache.subscriptions) {
      if (sub.active) {
        const diff = daysUntil(sub.next_renewal_date);
        if (diff !== null && diff <= 30) {
          upcomingReminders.push({
            id: sub.id,
            module: 'finance',
            kind: 'subscription_renewal',
            title: sub.name,
            due_date: sub.next_renewal_date,
            days_remaining: diff,
          });
        }
      }
    }
    for (const doc of this.cache.documents) {
      if (doc.expires_on) {
        const diff = daysUntil(doc.expires_on);
        if (diff !== null && diff <= 60) {
          upcomingReminders.push({
            id: doc.id,
            module: 'documents',
            kind: 'document_expiry',
            title: doc.title,
            due_date: doc.expires_on,
            days_remaining: diff,
          });
        }
      }
    }
    upcomingReminders.sort((a, b) => a.due_date.localeCompare(b.due_date));

    const expiringDocs = this.cache.documents.filter((doc) => {
      const diff = daysUntil(doc.expires_on);
      return diff !== null && diff <= 30;
    }).length;

    return {
      open_tasks_count: openTasks,
      completed_tasks_today: completedToday,
      active_habits_count: this.cache.habits.filter((h) => h.active).length,
      habit_logs_this_week: habitLogsThisWeek,
      pinned_notes_count: this.cache.notes.filter((n) => n.pinned).length,
      total_notes_count: this.cache.notes.length,
      monthly_finance: Array.from(totalsMap.values()),
      active_subscriptions_count: this.cache.subscriptions.filter((s) => s.active).length,
      total_documents_count: this.cache.documents.length,
      expiring_documents_count: expiringDocs,
      upcoming_reminders: upcomingReminders,
      generated_at: new Date().toISOString(),
    };
  }

  async universalSearch(query: string, limit = 20): Promise<SearchHit[]> {
    const term = query.trim().toLocaleLowerCase('tr-TR');
    if (!term) {
      return [];
    }
    const hits: SearchHit[] = [];

    for (const task of this.cache.tasks) {
      const hay = `${task.title} ${task.description ?? ''}`.toLocaleLowerCase('tr-TR');
      if (hay.includes(term)) {
        hits.push({
          id: task.id,
          module: 'tasks',
          title: task.title,
          snippet: task.description ?? `Öncelik: ${task.priority}`,
          updated_at: task.updated_at,
        });
      }
    }

    for (const note of this.cache.notes) {
      const hay = `${note.title} ${note.content_markdown} ${note.tags.join(' ')}`.toLocaleLowerCase(
        'tr-TR'
      );
      if (hay.includes(term)) {
        hits.push({
          id: note.id,
          module: 'notes',
          title: note.title,
          snippet: note.content_markdown.replace(/\s+/g, ' ').slice(0, 96),
          updated_at: note.updated_at,
        });
      }
    }

    for (const tx of this.cache.transactions) {
      const hay = `${tx.category} ${tx.description} ${tx.amount.currency}`.toLocaleLowerCase(
        'tr-TR'
      );
      if (hay.includes(term)) {
        hits.push({
          id: tx.id,
          module: 'finance',
          title: `${tx.category} — ${tx.description}`,
          snippet: `${tx.occurred_on} · ${tx.amount.currency}`,
          updated_at: tx.updated_at,
        });
      }
    }

    for (const sub of this.cache.subscriptions) {
      const hay = `${sub.name} ${sub.notes ?? ''}`.toLocaleLowerCase('tr-TR');
      if (hay.includes(term)) {
        hits.push({
          id: sub.id,
          module: 'finance',
          title: sub.name,
          snippet: sub.notes ?? `Yenileme: ${sub.next_renewal_date}`,
          updated_at: sub.updated_at,
        });
      }
    }

    for (const doc of this.cache.documents) {
      const hay = `${doc.title} ${doc.category} ${doc.file_name} ${doc.notes ?? ''}`.toLocaleLowerCase(
        'tr-TR'
      );
      if (hay.includes(term)) {
        hits.push({
          id: doc.id,
          module: 'documents',
          title: doc.title,
          snippet: `${doc.category} · ${doc.file_name}`,
          updated_at: doc.updated_at,
        });
      }
    }

    return hits.slice(0, limit);
  }

  async listTasks(): Promise<Task[]> {
    return [...this.cache.tasks];
  }

  async createTask(req: CreateTaskRequest): Promise<Task> {
    this.ensureOnline();
    if (!req.title.trim()) {
      throw new ClientApiError('validation_error', 'Görev başlığı boş olamaz.', 400);
    }
    const now = new Date().toISOString();
    const task: Task = {
      id: nextId('task'),
      title: req.title.trim(),
      description: req.description?.trim() ? req.description.trim() : null,
      status: req.status ?? 'todo',
      priority: req.priority ?? 'medium',
      due_date: req.due_date ?? null,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.tasks = [task, ...this.cache.tasks];
    return task;
  }

  async updateTask(id: string, req: UpdateTaskRequest): Promise<Task> {
    this.ensureOnline();
    const existing = this.cache.tasks.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'Görev bulunamadı.', 404);
    }
    const updated: Task = {
      ...existing,
      title: req.title !== undefined ? req.title.trim() : existing.title,
      description: req.clear_description
        ? null
        : req.description !== undefined
          ? req.description
          : existing.description,
      status: req.status ?? existing.status,
      priority: req.priority ?? existing.priority,
      due_date: req.clear_due_date
        ? null
        : req.due_date !== undefined
          ? req.due_date
          : existing.due_date,
      updated_at: new Date().toISOString(),
    };
    this.cache.tasks = this.cache.tasks.map((item) => (item.id === id ? updated : item));
    return updated;
  }

  async deleteTask(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.tasks = this.cache.tasks.filter((item) => item.id !== id);
  }

  async listHabits(): Promise<Habit[]> {
    return [...this.cache.habits];
  }

  async listHabitLogs(habitId?: string): Promise<HabitLog[]> {
    if (!habitId) {
      return [...this.cache.habitLogs];
    }
    return this.cache.habitLogs.filter((log) => log.habit_id === habitId);
  }

  async createHabit(req: CreateHabitRequest): Promise<Habit> {
    this.ensureOnline();
    if (!req.name.trim() || req.target_per_week < 1 || req.target_per_week > 7) {
      throw new ClientApiError('validation_error', 'Alışkanlık adı ve 1-7 arası hedef girin.', 400);
    }
    const now = new Date().toISOString();
    const habit: Habit = {
      id: nextId('habit'),
      name: req.name.trim(),
      target_per_week: req.target_per_week,
      active: req.active ?? true,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.habits = [...this.cache.habits, habit];
    return habit;
  }

  async updateHabit(id: string, req: UpdateHabitRequest): Promise<Habit> {
    this.ensureOnline();
    const existing = this.cache.habits.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'Alışkanlık bulunamadı.', 404);
    }
    const updated: Habit = {
      ...existing,
      name: req.name !== undefined ? req.name.trim() : existing.name,
      target_per_week: req.target_per_week ?? existing.target_per_week,
      active: req.active ?? existing.active,
      updated_at: new Date().toISOString(),
    };
    this.cache.habits = this.cache.habits.map((item) => (item.id === id ? updated : item));
    return updated;
  }

  async deleteHabit(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.habits = this.cache.habits.filter((item) => item.id !== id);
    this.cache.habitLogs = this.cache.habitLogs.filter((log) => log.habit_id !== id);
  }

  async logHabit(habitId: string, req: CreateHabitLogRequest): Promise<HabitLog> {
    this.ensureOnline();
    const existing = this.cache.habitLogs.find(
      (log) => log.habit_id === habitId && log.logged_date === req.logged_date
    );
    if (existing) {
      return existing;
    }
    const now = new Date().toISOString();
    const log: HabitLog = {
      id: nextId('hlog'),
      habit_id: habitId,
      logged_date: req.logged_date,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.habitLogs = [log, ...this.cache.habitLogs];
    return log;
  }

  async listNotes(): Promise<Note[]> {
    return [...this.cache.notes].sort((a, b) => {
      if (a.pinned !== b.pinned) return a.pinned ? -1 : 1;
      return b.updated_at.localeCompare(a.updated_at);
    });
  }

  async createNote(req: CreateNoteRequest): Promise<Note> {
    this.ensureOnline();
    if (!req.title.trim()) {
      throw new ClientApiError('validation_error', 'Not başlığı boş olamaz.', 400);
    }
    const now = new Date().toISOString();
    const note: Note = {
      id: nextId('note'),
      title: req.title.trim(),
      content_markdown: req.content_markdown,
      tags: req.tags.map((t) => t.trim()).filter(Boolean),
      pinned: req.pinned ?? false,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.notes = [note, ...this.cache.notes];
    return note;
  }

  async updateNote(id: string, req: UpdateNoteRequest): Promise<Note> {
    this.ensureOnline();
    const existing = this.cache.notes.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'Not bulunamadı.', 404);
    }
    const updated: Note = {
      ...existing,
      title: req.title !== undefined ? req.title.trim() : existing.title,
      content_markdown: req.content_markdown ?? existing.content_markdown,
      tags: req.tags !== undefined ? req.tags.map((t) => t.trim()).filter(Boolean) : existing.tags,
      pinned: req.pinned ?? existing.pinned,
      updated_at: new Date().toISOString(),
    };
    this.cache.notes = this.cache.notes.map((item) => (item.id === id ? updated : item));
    return updated;
  }

  async deleteNote(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.notes = this.cache.notes.filter((item) => item.id !== id);
  }

  async listTransactions(): Promise<Transaction[]> {
    return [...this.cache.transactions].sort((a, b) => b.occurred_on.localeCompare(a.occurred_on));
  }

  async createTransaction(req: CreateTransactionRequest): Promise<Transaction> {
    this.ensureOnline();
    if (req.amount.minor_units <= 0) {
      throw new ClientApiError('validation_error', 'Tutar sıfırdan büyük olmalıdır.', 400);
    }
    if (!req.category.trim()) {
      throw new ClientApiError('validation_error', 'Kategori boş olamaz.', 400);
    }
    const now = new Date().toISOString();
    const tx: Transaction = {
      id: nextId('tx'),
      kind: req.kind,
      amount: req.amount,
      category: req.category.trim(),
      description: req.description.trim(),
      occurred_on: req.occurred_on,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.transactions = [tx, ...this.cache.transactions];
    return tx;
  }

  async updateTransaction(id: string, req: UpdateTransactionRequest): Promise<Transaction> {
    this.ensureOnline();
    const existing = this.cache.transactions.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'İşlem bulunamadı.', 404);
    }
    const updated: Transaction = {
      ...existing,
      kind: req.kind ?? existing.kind,
      amount: req.amount ?? existing.amount,
      category: req.category !== undefined ? req.category.trim() : existing.category,
      description: req.description !== undefined ? req.description.trim() : existing.description,
      occurred_on: req.occurred_on ?? existing.occurred_on,
      updated_at: new Date().toISOString(),
    };
    this.cache.transactions = this.cache.transactions.map((item) => (item.id === id ? updated : item));
    return updated;
  }

  async deleteTransaction(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.transactions = this.cache.transactions.filter((item) => item.id !== id);
  }

  async listSubscriptions(): Promise<Subscription[]> {
    return [...this.cache.subscriptions].sort((a, b) =>
      a.next_renewal_date.localeCompare(b.next_renewal_date)
    );
  }

  async createSubscription(req: CreateSubscriptionRequest): Promise<Subscription> {
    this.ensureOnline();
    if (!req.name.trim() || req.amount.minor_units <= 0) {
      throw new ClientApiError('validation_error', 'Abonelik adı ve geçerli tutar girin.', 400);
    }
    const now = new Date().toISOString();
    const sub: Subscription = {
      id: nextId('sub'),
      name: req.name.trim(),
      amount: req.amount,
      billing_cycle: req.billing_cycle,
      next_renewal_date: req.next_renewal_date,
      active: req.active ?? true,
      notes: req.notes?.trim() ? req.notes.trim() : null,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.subscriptions = [sub, ...this.cache.subscriptions];
    return sub;
  }

  async updateSubscription(id: string, req: UpdateSubscriptionRequest): Promise<Subscription> {
    this.ensureOnline();
    const existing = this.cache.subscriptions.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'Abonelik bulunamadı.', 404);
    }
    const updated: Subscription = {
      ...existing,
      name: req.name !== undefined ? req.name.trim() : existing.name,
      amount: req.amount ?? existing.amount,
      billing_cycle: req.billing_cycle ?? existing.billing_cycle,
      next_renewal_date: req.next_renewal_date ?? existing.next_renewal_date,
      active: req.active ?? existing.active,
      notes: req.clear_notes ? null : req.notes !== undefined ? req.notes : existing.notes,
      updated_at: new Date().toISOString(),
    };
    this.cache.subscriptions = this.cache.subscriptions.map((item) =>
      item.id === id ? updated : item
    );
    return updated;
  }

  async deleteSubscription(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.subscriptions = this.cache.subscriptions.filter((item) => item.id !== id);
  }

  async listDocuments(): Promise<DocumentRecord[]> {
    return [...this.cache.documents];
  }

  async createDocument(req: CreateDocumentRequest): Promise<DocumentRecord> {
    this.ensureOnline();
    if (!req.title.trim() || !req.category.trim()) {
      throw new ClientApiError('validation_error', 'Belge başlığı ve kategori zorunludur.', 400);
    }
    const now = new Date().toISOString();
    const doc: DocumentRecord = {
      id: nextId('doc'),
      title: req.title.trim(),
      category: req.category.trim(),
      file_name: req.file_name?.trim() || 'kayit.pdf',
      mime_type: req.mime_type?.trim() || 'application/pdf',
      size_bytes: 0,
      sha256: 'yerel-metadata-kaydi',
      expires_on: req.expires_on ?? null,
      notes: req.notes?.trim() ? req.notes.trim() : null,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.documents = [doc, ...this.cache.documents];
    return doc;
  }

  async updateDocument(id: string, req: UpdateDocumentRequest): Promise<DocumentRecord> {
    this.ensureOnline();
    const existing = this.cache.documents.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'Belge bulunamadı.', 404);
    }
    const updated: DocumentRecord = {
      ...existing,
      title: req.title !== undefined ? req.title.trim() : existing.title,
      category: req.category !== undefined ? req.category.trim() : existing.category,
      expires_on: req.clear_expires_on
        ? null
        : req.expires_on !== undefined
          ? req.expires_on
          : existing.expires_on,
      notes: req.clear_notes ? null : req.notes !== undefined ? req.notes : existing.notes,
      updated_at: new Date().toISOString(),
    };
    this.cache.documents = this.cache.documents.map((item) => (item.id === id ? updated : item));
    return updated;
  }

  async deleteDocument(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.documents = this.cache.documents.filter((item) => item.id !== id);
  }
}
