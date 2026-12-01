import type { ThemeMode } from '@myland/ui';
import {
  createMyLandClient,
  OfflineReadOnlyError,
  type CreateDocumentRequest,
  type CreateHabitLogRequest,
  type CreateHabitRequest,
  type CreateNoteRequest,
  type CreateSubscriptionRequest,
  type CreateTaskRequest,
  type CreateTransactionRequest,
  type DashboardSummary,
  type DocumentRecord,
  type Habit,
  type HabitLog,
  type LoginRequest,
  type MyLandClient,
  type Note,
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
} from '../api/index.js';
import {
  defaultModuleRegistry,
  type PersonalServiceId,
  type ShellRoute,
} from '../modules/registry.js';

const THEME_STORAGE_KEY = 'myland.theme';
const FAVORITES_STORAGE_KEY = 'myland.favorites';
const SIDEBAR_STORAGE_KEY = 'myland.sidebarCollapsed';

function readStoredSidebarCollapsed(): boolean {
  if (typeof window === 'undefined') return false;
  return window.localStorage.getItem(SIDEBAR_STORAGE_KEY) === 'true';
}

function readStoredTheme(): ThemeMode {
  if (typeof window === 'undefined') return 'dark';
  const stored = window.localStorage.getItem(THEME_STORAGE_KEY);
  return stored === 'light' ? 'light' : 'dark';
}

function readStoredFavorites(): PersonalServiceId[] {
  if (typeof window === 'undefined') {
    return defaultModuleRegistry.defaultFavorites();
  }
  try {
    const raw = window.localStorage.getItem(FAVORITES_STORAGE_KEY);
    if (!raw) return defaultModuleRegistry.defaultFavorites();
    const parsed = JSON.parse(raw) as unknown;
    if (Array.isArray(parsed)) {
      const valid = parsed.filter(
        (id): id is PersonalServiceId =>
          typeof id === 'string' && defaultModuleRegistry.getById(id as PersonalServiceId) !== undefined
      );
      return valid;
    }
  } catch {
    // Fallback to defaults when localStorage cannot be parsed
  }
  return defaultModuleRegistry.defaultFavorites();
}

export class MyLandAppStore {
  readonly client: MyLandClient;

  route = $state<ShellRoute>('dashboard');
  theme = $state<ThemeMode>(readStoredTheme());
  favorites = $state<PersonalServiceId[]>(readStoredFavorites());
  sidebarCollapsed = $state<boolean>(readStoredSidebarCollapsed());
  showShortcutHints = $state<boolean>(false);
  quickCaptureFocusTick = $state<number>(0);

  syncStatus = $state<SyncStatus>({
    connectivity: 'online',
    last_cursor: null,
    last_synced_at: null,
    server_url: 'http://127.0.0.1:8080',
    authenticated: false,
  });

  loading = $state(true);
  syncing = $state(false);
  errorMessage = $state<string | null>(null);
  noticeMessage = $state<string | null>(null);

  dashboard = $state<DashboardSummary | null>(null);
  tasks = $state<Task[]>([]);
  habits = $state<Habit[]>([]);
  habitLogs = $state<HabitLog[]>([]);
  notes = $state<Note[]>([]);
  transactions = $state<Transaction[]>([]);
  subscriptions = $state<Subscription[]>([]);
  documents = $state<DocumentRecord[]>([]);

  selectedNoteId = $state<string | null>(null);
  openNoteIds = $state<string[]>([]);
  commandPaletteOpen = $state(false);
  commandQuery = $state('');
  searchHits = $state<SearchHit[]>([]);

  readonly isOnline = $derived(this.syncStatus.connectivity === 'online');
  readonly isOfflineReadOnly = $derived(this.syncStatus.connectivity === 'offline_read_only');

  constructor(client: MyLandClient = createMyLandClient()) {
    this.client = client;
    this.applyThemeToDocument(this.theme);
  }

  private applyThemeToDocument(mode: ThemeMode): void {
    if (typeof document !== 'undefined') {
      document.documentElement.dataset.theme = mode;
      document.documentElement.dataset.radius = 'sharp';
    }
  }

  private formatError(err: unknown): string {
    if (err instanceof OfflineReadOnlyError) {
      return err.message;
    }
    if (err instanceof Error) {
      return err.message;
    }
    return 'İşlem sırasında beklenmeyen bir hata oluştu.';
  }

  clearBanners(): void {
    this.errorMessage = null;
    this.noticeMessage = null;
  }

  navigate(target: ShellRoute): void {
    this.route = target;
    this.errorMessage = null;
  }

  setTheme(mode: ThemeMode): void {
    this.theme = mode;
    this.applyThemeToDocument(mode);
    if (typeof window !== 'undefined') {
      window.localStorage.setItem(THEME_STORAGE_KEY, mode);
    }
  }

  toggleTheme(): void {
    this.setTheme(this.theme === 'dark' ? 'light' : 'dark');
  }

  toggleSidebar(): void {
    this.sidebarCollapsed = !this.sidebarCollapsed;
    if (typeof window !== 'undefined') {
      window.localStorage.setItem(SIDEBAR_STORAGE_KEY, String(this.sidebarCollapsed));
    }
  }

  toggleShortcutHints(): void {
    this.showShortcutHints = !this.showShortcutHints;
  }

  setShortcutHints(visible: boolean): void {
    this.showShortcutHints = visible;
  }

  focusQuickCapture(): void {
    if (this.route !== 'dashboard') {
      this.navigate('dashboard');
    }
    this.quickCaptureFocusTick += 1;
  }

  openNoteTab(noteId: string): void {
    this.selectedNoteId = noteId;
    if (!this.openNoteIds.includes(noteId)) {
      this.openNoteIds = [...this.openNoteIds, noteId];
    }
  }

  closeNoteTab(noteId: string): void {
    const remaining = this.openNoteIds.filter((id) => id !== noteId);
    this.openNoteIds = remaining;
    if (this.selectedNoteId === noteId) {
      this.selectedNoteId = remaining[remaining.length - 1] ?? null;
    }
  }

  isFavorite(serviceId: PersonalServiceId): boolean {
    return this.favorites.includes(serviceId);
  }

  toggleFavorite(serviceId: PersonalServiceId): void {
    if (this.favorites.includes(serviceId)) {
      this.favorites = this.favorites.filter((id) => id !== serviceId);
    } else {
      this.favorites = [...this.favorites, serviceId];
    }
    if (typeof window !== 'undefined') {
      window.localStorage.setItem(FAVORITES_STORAGE_KEY, JSON.stringify(this.favorites));
    }
  }

  async initialize(): Promise<void> {
    this.loading = true;
    this.errorMessage = null;
    try {
      this.syncStatus = await this.client.bootstrap();
      await this.refreshLocalViews();
    } catch (err) {
      this.errorMessage = this.formatError(err);
      await this.refreshLocalViews();
    } finally {
      this.loading = false;
    }
  }

  async refreshLocalViews(): Promise<void> {
    const [dashboard, tasks, habits, habitLogs, notes, transactions, subscriptions, documents] =
      await Promise.all([
        this.client.getDashboardSummary(),
        this.client.listTasks(),
        this.client.listHabits(),
        this.client.listHabitLogs(),
        this.client.listNotes(),
        this.client.listTransactions(),
        this.client.listSubscriptions(),
        this.client.listDocuments(),
      ]);

    this.dashboard = dashboard;
    this.tasks = tasks;
    this.habits = habits;
    this.habitLogs = habitLogs;
    this.notes = notes;
    this.transactions = transactions;
    this.subscriptions = subscriptions;
    this.documents = documents;

    const validNoteIds = new Set(notes.map((n) => n.id));
    this.openNoteIds = this.openNoteIds.filter((id) => validNoteIds.has(id));

    if (notes.length > 0 && (!this.selectedNoteId || !validNoteIds.has(this.selectedNoteId))) {
      this.selectedNoteId = notes[0].id;
    } else if (notes.length === 0) {
      this.selectedNoteId = null;
    }

    if (this.selectedNoteId && !this.openNoteIds.includes(this.selectedNoteId)) {
      this.openNoteIds = [...this.openNoteIds, this.selectedNoteId];
    }
  }

  async syncNow(): Promise<void> {
    this.syncing = true;
    this.clearBanners();
    try {
      this.syncStatus = await this.client.syncNow();
      await this.refreshLocalViews();
      if (this.syncStatus.connectivity === 'online') {
        this.noticeMessage = 'Yerel önbellek sunucuyla eşitlendi.';
      } else {
        this.noticeMessage = 'Sunucuya ulaşılamadı. Yerel önbellek salt okunur modda açık.';
      }
    } catch (err) {
      this.errorMessage = this.formatError(err);
    } finally {
      this.syncing = false;
    }
  }

  async setSimulatedOffline(offline: boolean): Promise<void> {
    if (!this.client.setSimulatedOffline) return;
    this.clearBanners();
    this.syncStatus = await this.client.setSimulatedOffline(offline);
    this.noticeMessage = offline
      ? 'Çevrimdışı salt okunur mod etkinleştirildi. Okuma ve arama açık, yazma kapalı.'
      : 'Çevrimiçi moda geçildi. Yazma işlemleri tekrar etkin.';
  }

  async runUniversalSearch(query: string): Promise<void> {
    this.commandQuery = query;
    if (!query.trim()) {
      this.searchHits = [];
      return;
    }
    try {
      this.searchHits = await this.client.universalSearch(query, 20);
    } catch (err) {
      this.errorMessage = this.formatError(err);
    }
  }

  private async runWrite<T>(action: () => Promise<T>, successMessage?: string): Promise<T | null> {
    this.clearBanners();
    if (this.isOfflineReadOnly) {
      this.errorMessage = new OfflineReadOnlyError().message;
      return null;
    }
    try {
      const result = await action();
      await this.refreshLocalViews();
      this.syncStatus = await this.client.getSyncStatus();
      if (successMessage) {
        this.noticeMessage = successMessage;
      }
      return result;
    } catch (err) {
      this.errorMessage = this.formatError(err);
      this.syncStatus = await this.client.getSyncStatus().catch(() => this.syncStatus);
      return null;
    }
  }

  // Auth & Connection
  async updateServerUrl(url: string): Promise<void> {
    this.clearBanners();
    try {
      this.syncStatus = await this.client.setServerUrl(url);
      this.noticeMessage = 'Sunucu adresi güncellendi.';
    } catch (err) {
      this.errorMessage = this.formatError(err);
    }
  }

  async login(req: LoginRequest): Promise<boolean> {
    this.clearBanners();
    try {
      await this.client.login(req);
      this.syncStatus = await this.client.getSyncStatus();
      await this.syncNow();
      this.noticeMessage = 'Oturum açıldı.';
      return true;
    } catch (err) {
      this.errorMessage = this.formatError(err);
      this.syncStatus = await this.client.getSyncStatus().catch(() => this.syncStatus);
      return false;
    }
  }

  async setup(req: SetupRequest): Promise<boolean> {
    this.clearBanners();
    try {
      await this.client.setup(req);
      this.syncStatus = await this.client.getSyncStatus();
      await this.syncNow();
      this.noticeMessage = 'İlk kullanıcı kurulumu tamamlandı.';
      return true;
    } catch (err) {
      this.errorMessage = this.formatError(err);
      this.syncStatus = await this.client.getSyncStatus().catch(() => this.syncStatus);
      return false;
    }
  }

  async logout(clearCache = false): Promise<void> {
    this.clearBanners();
    try {
      await this.client.logout(clearCache);
      this.syncStatus = await this.client.getSyncStatus();
      await this.refreshLocalViews();
      this.noticeMessage = 'Oturum kapatıldı.';
    } catch (err) {
      this.errorMessage = this.formatError(err);
    }
  }

  // Tasks & Habits
  createTask(req: CreateTaskRequest): Promise<Task | null> {
    return this.runWrite(() => this.client.createTask(req), 'Görev eklendi.');
  }

  updateTask(id: string, req: UpdateTaskRequest): Promise<Task | null> {
    return this.runWrite(() => this.client.updateTask(id, req));
  }

  deleteTask(id: string): Promise<void | null> {
    return this.runWrite(() => this.client.deleteTask(id), 'Görev silindi.');
  }

  createHabit(req: CreateHabitRequest): Promise<Habit | null> {
    return this.runWrite(() => this.client.createHabit(req), 'Alışkanlık eklendi.');
  }

  updateHabit(id: string, req: UpdateHabitRequest): Promise<Habit | null> {
    return this.runWrite(() => this.client.updateHabit(id, req));
  }

  deleteHabit(id: string): Promise<void | null> {
    return this.runWrite(() => this.client.deleteHabit(id), 'Alışkanlık silindi.');
  }

  logHabit(habitId: string, req: CreateHabitLogRequest): Promise<HabitLog | null> {
    return this.runWrite(() => this.client.logHabit(habitId, req));
  }

  // Notes
  async createNote(req: CreateNoteRequest): Promise<Note | null> {
    const note = await this.runWrite(() => this.client.createNote(req), 'Not oluşturuldu.');
    if (note) {
      this.selectedNoteId = note.id;
    }
    return note;
  }

  updateNote(id: string, req: UpdateNoteRequest): Promise<Note | null> {
    return this.runWrite(() => this.client.updateNote(id, req), 'Not kaydedildi.');
  }

  deleteNote(id: string): Promise<void | null> {
    return this.runWrite(() => this.client.deleteNote(id), 'Not silindi.');
  }

  // Finance & Subscriptions
  createTransaction(req: CreateTransactionRequest): Promise<Transaction | null> {
    return this.runWrite(() => this.client.createTransaction(req), 'Finans hareketi eklendi.');
  }

  updateTransaction(id: string, req: UpdateTransactionRequest): Promise<Transaction | null> {
    return this.runWrite(() => this.client.updateTransaction(id, req), 'Finans hareketi güncellendi.');
  }

  deleteTransaction(id: string): Promise<void | null> {
    return this.runWrite(() => this.client.deleteTransaction(id), 'Finans hareketi silindi.');
  }

  createSubscription(req: CreateSubscriptionRequest): Promise<Subscription | null> {
    return this.runWrite(() => this.client.createSubscription(req), 'Abonelik eklendi.');
  }

  updateSubscription(id: string, req: UpdateSubscriptionRequest): Promise<Subscription | null> {
    return this.runWrite(() => this.client.updateSubscription(id, req), 'Abonelik güncellendi.');
  }

  deleteSubscription(id: string): Promise<void | null> {
    return this.runWrite(() => this.client.deleteSubscription(id), 'Abonelik silindi.');
  }

  // Documents
  createDocument(req: CreateDocumentRequest): Promise<DocumentRecord | null> {
    return this.runWrite(() => this.client.createDocument(req), 'Belge kaydı eklendi.');
  }

  updateDocument(id: string, req: UpdateDocumentRequest): Promise<DocumentRecord | null> {
    return this.runWrite(() => this.client.updateDocument(id, req), 'Belge kaydı güncellendi.');
  }

  deleteDocument(id: string): Promise<void | null> {
    return this.runWrite(() => this.client.deleteDocument(id), 'Belge kaydı silindi.');
  }
}
