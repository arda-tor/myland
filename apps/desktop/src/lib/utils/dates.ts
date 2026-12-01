const TR_SHORT_MONTHS = [
  'Oca',
  'Şub',
  'Mar',
  'Nis',
  'May',
  'Haz',
  'Tem',
  'Ağu',
  'Eyl',
  'Eki',
  'Kas',
  'Ara',
];

const TR_SHORT_DAYS = ['Paz', 'Pzt', 'Sal', 'Çar', 'Per', 'Cum', 'Cmt'];

export function todayIsoDate(): string {
  const now = new Date();
  const year = now.getFullYear();
  const month = String(now.getMonth() + 1).padStart(2, '0');
  const day = String(now.getDate()).padStart(2, '0');
  return `${year}-${month}-${day}`;
}

export function formatIsoDate(isoDate: string | null | undefined): string {
  if (!isoDate) {
    return 'Tarih yok';
  }
  const parts = isoDate.slice(0, 10).split('-');
  if (parts.length !== 3) {
    return isoDate;
  }
  const year = Number.parseInt(parts[0], 10);
  const monthIdx = Number.parseInt(parts[1], 10) - 1;
  const day = Number.parseInt(parts[2], 10);
  const monthLabel = TR_SHORT_MONTHS[monthIdx];
  if (!monthLabel || Number.isNaN(year) || Number.isNaN(day)) {
    return isoDate;
  }
  return `${day} ${monthLabel} ${year}`;
}

export function formatDateTime(isoDateTime: string | null | undefined): string {
  if (!isoDateTime) {
    return 'Henüz eşitlenmedi';
  }
  const date = new Date(isoDateTime);
  if (Number.isNaN(date.getTime())) {
    return isoDateTime;
  }
  const day = date.getDate();
  const month = TR_SHORT_MONTHS[date.getMonth()] ?? '';
  const hours = String(date.getHours()).padStart(2, '0');
  const minutes = String(date.getMinutes()).padStart(2, '0');
  return `${day} ${month} ${hours}:${minutes}`;
}

export function daysUntil(isoDate: string | null | undefined): number | null {
  if (!isoDate) {
    return null;
  }
  const target = new Date(`${isoDate.slice(0, 10)}T00:00:00Z`);
  if (Number.isNaN(target.getTime())) {
    return null;
  }
  const today = new Date(`${todayIsoDate()}T00:00:00Z`);
  const diffMs = target.getTime() - today.getTime();
  return Math.round(diffMs / 86_400_000);
}

export function formatCountdown(isoDate: string | null | undefined): {
  label: string;
  tone: 'neutral' | 'success' | 'warning' | 'danger';
} {
  const days = daysUntil(isoDate);
  if (days === null) {
    return { label: 'Süresiz', tone: 'neutral' };
  }
  if (days < 0) {
    return { label: `${Math.abs(days)} gün geçti`, tone: 'danger' };
  }
  if (days === 0) {
    return { label: 'Bugün bitiyor', tone: 'danger' };
  }
  if (days <= 30) {
    return { label: `${days} gün kaldı`, tone: 'warning' };
  }
  return { label: `${days} gün kaldı`, tone: 'success' };
}

export interface WeekDaySlot {
  iso: string;
  shortLabel: string;
  dayNumber: number;
}

export function lastSevenDays(): WeekDaySlot[] {
  const slots: WeekDaySlot[] = [];
  const base = new Date();
  base.setHours(0, 0, 0, 0);

  for (let offset = 6; offset >= 0; offset -= 1) {
    const d = new Date(base);
    d.setDate(base.getDate() - offset);
    const year = d.getFullYear();
    const month = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    slots.push({
      iso: `${year}-${month}-${day}`,
      shortLabel: TR_SHORT_DAYS[d.getDay()] ?? '',
      dayNumber: d.getDate(),
    });
  }
  return slots;
}

export function formatFileSize(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} B`;
  }
  if (bytes < 1024 * 1024) {
    return `${(bytes / 1024).toFixed(1).replace('.', ',')} KB`;
  }
  return `${(bytes / (1024 * 1024)).toFixed(2).replace('.', ',')} MB`;
}
