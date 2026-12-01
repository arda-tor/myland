import type { Currency, Money } from '../utils/money.js';

export type ModuleId = 'tasks' | 'notes' | 'finance' | 'documents';
export type ConnectivityState = 'online' | 'offline_read_only';
export type TaskStatus = 'todo' | 'in_progress' | 'done';
export type TaskPriority = 'low' | 'medium' | 'high';
export type TransactionKind = 'income' | 'expense';
export type BillingCycle = 'monthly' | 'yearly';
export type ReminderKind = 'task_due' | 'subscription_renewal' | 'document_expiry';

export interface SyncStatus {
  connectivity: ConnectivityState;
  last_cursor: string | null;
  last_synced_at: string | null;
  server_url: string;
  authenticated: boolean;
}

export interface UserProfile {
  id: string;
  email: string;
  display_name: string;
  created_at: string;
}

export interface AuthTokens {
  access_token: string;
  refresh_token: string;
  token_type: string;
  expires_in_seconds: number;
}

export interface AuthResponse {
  tokens: AuthTokens;
  user: UserProfile;
}

export interface SetupRequest {
  email: string;
  display_name: string;
  password: string;
}

export interface LoginRequest {
  email: string;
  password: string;
}

export interface Task {
  id: string;
  title: string;
  description: string | null;
  status: TaskStatus;
  priority: TaskPriority;
  due_date: string | null;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface CreateTaskRequest {
  title: string;
  description?: string | null;
  status?: TaskStatus;
  priority?: TaskPriority;
  due_date?: string | null;
}

export interface UpdateTaskRequest {
  title?: string;
  description?: string | null;
  clear_description?: boolean;
  status?: TaskStatus;
  priority?: TaskPriority;
  due_date?: string | null;
  clear_due_date?: boolean;
}

export interface Habit {
  id: string;
  name: string;
  target_per_week: number;
  active: boolean;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface CreateHabitRequest {
  name: string;
  target_per_week: number;
  active?: boolean;
}

export interface UpdateHabitRequest {
  name?: string;
  target_per_week?: number;
  active?: boolean;
}

export interface HabitLog {
  id: string;
  habit_id: string;
  logged_date: string;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface CreateHabitLogRequest {
  logged_date: string;
}

export interface Note {
  id: string;
  title: string;
  content_markdown: string;
  tags: string[];
  folder: string | null;
  pinned: boolean;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface CreateNoteRequest {
  title: string;
  content_markdown: string;
  tags: string[];
  folder?: string | null;
  pinned?: boolean;
}

export interface UpdateNoteRequest {
  title?: string;
  content_markdown?: string;
  tags?: string[];
  folder?: string | null;
  clear_folder?: boolean;
  pinned?: boolean;
}

export interface Transaction {
  id: string;
  kind: TransactionKind;
  amount: Money;
  category: string;
  description: string;
  occurred_on: string;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface CreateTransactionRequest {
  kind: TransactionKind;
  amount: Money;
  category: string;
  description: string;
  occurred_on: string;
}

export interface UpdateTransactionRequest {
  kind?: TransactionKind;
  amount?: Money;
  category?: string;
  description?: string;
  occurred_on?: string;
}

export interface Subscription {
  id: string;
  name: string;
  amount: Money;
  billing_cycle: BillingCycle;
  next_renewal_date: string;
  active: boolean;
  notes: string | null;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface CreateSubscriptionRequest {
  name: string;
  amount: Money;
  billing_cycle: BillingCycle;
  next_renewal_date: string;
  active?: boolean;
  notes?: string | null;
}

export interface UpdateSubscriptionRequest {
  name?: string;
  amount?: Money;
  billing_cycle?: BillingCycle;
  next_renewal_date?: string;
  active?: boolean;
  notes?: string | null;
  clear_notes?: boolean;
}

export interface DocumentRecord {
  id: string;
  title: string;
  category: string;
  file_name: string;
  mime_type: string;
  size_bytes: number;
  sha256: string;
  expires_on: string | null;
  notes: string | null;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

export interface CreateDocumentRequest {
  title: string;
  category: string;
  file_name?: string | null;
  mime_type?: string | null;
  expires_on?: string | null;
  notes?: string | null;
}

export interface UpdateDocumentRequest {
  title?: string;
  category?: string;
  expires_on?: string | null;
  clear_expires_on?: boolean;
  notes?: string | null;
  clear_notes?: boolean;
}

export interface CurrencyTotals {
  currency: Currency;
  income_minor_units: number;
  expense_minor_units: number;
  net_minor_units: number;
}

export interface ReminderItem {
  id: string;
  module: ModuleId;
  kind: ReminderKind;
  title: string;
  due_date: string;
  days_remaining: number;
}

export interface DashboardSummary {
  open_tasks_count: number;
  completed_tasks_today: number;
  active_habits_count: number;
  habit_logs_this_week: number;
  pinned_notes_count: number;
  total_notes_count: number;
  monthly_finance: CurrencyTotals[];
  active_subscriptions_count: number;
  total_documents_count: number;
  expiring_documents_count: number;
  upcoming_reminders: ReminderItem[];
  generated_at: string;
}

export interface SearchHit {
  id: string;
  module: ModuleId;
  title: string;
  snippet: string;
  updated_at: string;
}

export class OfflineReadOnlyError extends Error {
  readonly code = 'offline_read_only';
  readonly offlineReadOnly = true;

  constructor(
    message = 'Çevrimdışı salt okunur moddasınız. Değişiklik yapmak için sunucu bağlantısı gerekir.'
  ) {
    super(message);
    this.name = 'OfflineReadOnlyError';
  }
}

export class ClientApiError extends Error {
  readonly code: string;
  readonly status?: number;

  constructor(code: string, message: string, status?: number) {
    super(message);
    this.name = 'ClientApiError';
    this.code = code;
    this.status = status;
  }
}

export interface MyLandClient {
  readonly runtimeMode: 'tauri' | 'web';
  readonly supportsOfflineSimulation: boolean;

  bootstrap(): Promise<SyncStatus>;
  syncNow(): Promise<SyncStatus>;
  getSyncStatus(): Promise<SyncStatus>;
  setServerUrl(serverUrl: string): Promise<SyncStatus>;
  setSimulatedOffline?(offline: boolean): Promise<SyncStatus>;

  setup(req: SetupRequest): Promise<AuthResponse>;
  login(req: LoginRequest): Promise<AuthResponse>;
  logout(clearLocalCache?: boolean): Promise<void>;

  getDashboardSummary(): Promise<DashboardSummary>;
  universalSearch(query: string, limit?: number): Promise<SearchHit[]>;

  listTasks(): Promise<Task[]>;
  createTask(req: CreateTaskRequest): Promise<Task>;
  updateTask(id: string, req: UpdateTaskRequest): Promise<Task>;
  deleteTask(id: string): Promise<void>;

  listHabits(): Promise<Habit[]>;
  listHabitLogs(habitId?: string): Promise<HabitLog[]>;
  createHabit(req: CreateHabitRequest): Promise<Habit>;
  updateHabit(id: string, req: UpdateHabitRequest): Promise<Habit>;
  deleteHabit(id: string): Promise<void>;
  logHabit(habitId: string, req: CreateHabitLogRequest): Promise<HabitLog>;

  listNotes(): Promise<Note[]>;
  createNote(req: CreateNoteRequest): Promise<Note>;
  updateNote(id: string, req: UpdateNoteRequest): Promise<Note>;
  deleteNote(id: string): Promise<void>;

  listTransactions(): Promise<Transaction[]>;
  createTransaction(req: CreateTransactionRequest): Promise<Transaction>;
  updateTransaction(id: string, req: UpdateTransactionRequest): Promise<Transaction>;
  deleteTransaction(id: string): Promise<void>;

  listSubscriptions(): Promise<Subscription[]>;
  createSubscription(req: CreateSubscriptionRequest): Promise<Subscription>;
  updateSubscription(id: string, req: UpdateSubscriptionRequest): Promise<Subscription>;
  deleteSubscription(id: string): Promise<void>;

  listDocuments(): Promise<DocumentRecord[]>;
  createDocument(req: CreateDocumentRequest): Promise<DocumentRecord>;
  updateDocument(id: string, req: UpdateDocumentRequest): Promise<DocumentRecord>;
  deleteDocument(id: string): Promise<void>;
}
