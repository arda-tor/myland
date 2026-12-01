import { invoke } from '@tauri-apps/api/core';
import {
  ClientApiError,
  OfflineReadOnlyError,
  type AuthResponse,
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
} from './client.js';

interface IpcErrorPayload {
  code?: string;
  message?: string;
  offline_read_only?: boolean;
  status?: number;
}

async function callCommand<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (rawError: unknown) {
    if (typeof rawError === 'object' && rawError !== null) {
      const payload = rawError as IpcErrorPayload;
      if (payload.offline_read_only || payload.code === 'offline_read_only') {
        throw new OfflineReadOnlyError();
      }
      throw new ClientApiError(
        payload.code ?? 'ipc_error',
        payload.message ?? 'İşlem sırasında beklenmeyen bir hata oluştu.',
        payload.status
      );
    }
    throw new ClientApiError('ipc_error', String(rawError));
  }
}

export class TauriMyLandClient implements MyLandClient {
  readonly runtimeMode = 'tauri' as const;
  readonly supportsOfflineSimulation = false;

  bootstrap(): Promise<SyncStatus> {
    return callCommand<SyncStatus>('bootstrap');
  }

  syncNow(): Promise<SyncStatus> {
    return callCommand<SyncStatus>('sync_now');
  }

  getSyncStatus(): Promise<SyncStatus> {
    return callCommand<SyncStatus>('get_sync_status');
  }

  setServerUrl(serverUrl: string): Promise<SyncStatus> {
    return callCommand<SyncStatus>('set_server_url', { serverUrl });
  }

  setup(req: SetupRequest): Promise<AuthResponse> {
    return callCommand<AuthResponse>('auth_setup', { req });
  }

  login(req: LoginRequest): Promise<AuthResponse> {
    return callCommand<AuthResponse>('auth_login', { req });
  }

  logout(clearLocalCache = false): Promise<void> {
    return callCommand<void>('auth_logout', { clearLocalCache });
  }

  getDashboardSummary(): Promise<DashboardSummary> {
    return callCommand<DashboardSummary>('get_dashboard_summary');
  }

  universalSearch(query: string, limit = 20): Promise<SearchHit[]> {
    return callCommand<SearchHit[]>('universal_search', { query, limit });
  }

  listTasks(): Promise<Task[]> {
    return callCommand<Task[]>('list_tasks');
  }

  createTask(req: CreateTaskRequest): Promise<Task> {
    return callCommand<Task>('create_task', { req });
  }

  updateTask(id: string, req: UpdateTaskRequest): Promise<Task> {
    return callCommand<Task>('update_task', { id, req });
  }

  deleteTask(id: string): Promise<void> {
    return callCommand<void>('delete_task', { id });
  }

  listHabits(): Promise<Habit[]> {
    return callCommand<Habit[]>('list_habits');
  }

  listHabitLogs(habitId?: string): Promise<HabitLog[]> {
    return callCommand<HabitLog[]>('list_habit_logs', { habitId: habitId ?? null });
  }

  createHabit(req: CreateHabitRequest): Promise<Habit> {
    return callCommand<Habit>('create_habit', { req });
  }

  updateHabit(id: string, req: UpdateHabitRequest): Promise<Habit> {
    return callCommand<Habit>('update_habit', { id, req });
  }

  deleteHabit(id: string): Promise<void> {
    return callCommand<void>('delete_habit', { id });
  }

  logHabit(habitId: string, req: CreateHabitLogRequest): Promise<HabitLog> {
    return callCommand<HabitLog>('log_habit', { habitId, req });
  }

  listNotes(): Promise<Note[]> {
    return callCommand<Note[]>('list_notes');
  }

  createNote(req: CreateNoteRequest): Promise<Note> {
    return callCommand<Note>('create_note', { req });
  }

  updateNote(id: string, req: UpdateNoteRequest): Promise<Note> {
    return callCommand<Note>('update_note', { id, req });
  }

  deleteNote(id: string): Promise<void> {
    return callCommand<void>('delete_note', { id });
  }

  listTransactions(): Promise<Transaction[]> {
    return callCommand<Transaction[]>('list_transactions');
  }

  createTransaction(req: CreateTransactionRequest): Promise<Transaction> {
    return callCommand<Transaction>('create_transaction', { req });
  }

  updateTransaction(id: string, req: UpdateTransactionRequest): Promise<Transaction> {
    return callCommand<Transaction>('update_transaction', { id, req });
  }

  deleteTransaction(id: string): Promise<void> {
    return callCommand<void>('delete_transaction', { id });
  }

  listSubscriptions(): Promise<Subscription[]> {
    return callCommand<Subscription[]>('list_subscriptions');
  }

  createSubscription(req: CreateSubscriptionRequest): Promise<Subscription> {
    return callCommand<Subscription>('create_subscription', { req });
  }

  updateSubscription(id: string, req: UpdateSubscriptionRequest): Promise<Subscription> {
    return callCommand<Subscription>('update_subscription', { id, req });
  }

  deleteSubscription(id: string): Promise<void> {
    return callCommand<void>('delete_subscription', { id });
  }

  listDocuments(): Promise<DocumentRecord[]> {
    return callCommand<DocumentRecord[]>('list_documents');
  }

  createDocument(req: CreateDocumentRequest): Promise<DocumentRecord> {
    return callCommand<DocumentRecord>('create_document', { req });
  }

  updateDocument(id: string, req: UpdateDocumentRequest): Promise<DocumentRecord> {
    return callCommand<DocumentRecord>('update_document', { id, req });
  }

  deleteDocument(id: string): Promise<void> {
    return callCommand<void>('delete_document', { id });
  }
}
