export type ThemeMode = 'dark' | 'light';

export type ButtonVariant = 'primary' | 'secondary';

export type BadgeTone = 'neutral' | 'success' | 'warning' | 'danger' | 'accent';

export interface SelectOption {
  value: string;
  label: string;
  disabled?: boolean;
}

export interface CommandItem {
  id: string;
  label: string;
  category?: string;
  description?: string;
  shortcut?: string;
  badge?: string;
  keywords?: string[];
  disabled?: boolean;
}

let idCounter = 0;

export function createUid(prefix: string): string {
  idCounter += 1;
  return `${prefix}-${idCounter}`;
}
