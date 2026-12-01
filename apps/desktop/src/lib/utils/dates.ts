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

const TR_FULL_MONTHS = [
  'Ocak',
  'Şubat',
  'Mart',
  'Nisan',
  'Mayıs',
  'Haziran',
  'Temmuz',
  'Ağustos',
  'Eylül',
  'Ekim',
  'Kasım',
  'Aralık',
];

const TR_SHORT_DAYS = ['Paz', 'Pzt', 'Sal', 'Çar', 'Per', 'Cum', 'Cmt'];
const TR_FULL_DAYS = [
  'Pazar',
  'Pazartesi',
  'Salı',
  'Çarşamba',
  'Perşembe',
  'Cuma',
  'Cumartesi',
];

export function toIsoDate(date: Date): string {
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, '0');
  const day = String(date.getDate()).padStart(2, '0');
  return `${year}-${month}-${day}`;
}

export function todayIsoDate(): string {
  return toIsoDate(new Date());
}

export function formatFullTurkishDate(date: Date = new Date()): string {
  const dayName = TR_FULL_DAYS[date.getDay()] ?? '';
  const monthName = TR_FULL_MONTHS[date.getMonth()] ?? '';
  return `${dayName}, ${date.getDate()} ${monthName} ${date.getFullYear()}`;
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

export function formatShortDayMonth(isoDate: string): string {
  const parts = isoDate.slice(0, 10).split('-');
  if (parts.length !== 3) return isoDate;
  const monthIdx = Number.parseInt(parts[1], 10) - 1;
  const day = Number.parseInt(parts[2], 10);
  const monthLabel = TR_SHORT_MONTHS[monthIdx] ?? '';
  return `${day} ${monthLabel}`;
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

export function formatClockTime(isoDateTime: string | null | undefined): string {
  if (!isoDateTime) {
    return '--:--';
  }
  const date = new Date(isoDateTime);
  if (Number.isNaN(date.getTime())) {
    return '--:--';
  }
  const hours = String(date.getHours()).padStart(2, '0');
  const minutes = String(date.getMinutes()).padStart(2, '0');
  return `${hours}:${minutes}`;
}

export function formatRelativeTime(
  isoDateTime: string | null | undefined,
  now: Date = new Date()
): string {
  if (!isoDateTime) {
    return 'Henüz yok';
  }
  const date = new Date(isoDateTime);
  if (Number.isNaN(date.getTime())) {
    return isoDateTime;
  }
  const diffSec = Math.max(0, Math.floor((now.getTime() - date.getTime()) / 1000));
  if (diffSec < 60) return 'Az önce';
  const diffMin = Math.floor(diffSec / 60);
  if (diffMin < 60) return `${diffMin} dk`;
  const diffHour = Math.floor(diffMin / 60);
  if (diffHour < 24) return `${diffHour} sa`;
  const diffDay = Math.floor(diffHour / 24);
  if (diffDay < 30) return `${diffDay} gün`;
  return formatIsoDate(isoDateTime);
}

export function daysUntil(isoDate: string | null | undefined, referenceIso?: string): number | null {
  if (!isoDate) {
    return null;
  }
  const target = new Date(`${isoDate.slice(0, 10)}T00:00:00Z`);
  if (Number.isNaN(target.getTime())) {
    return null;
  }
  const today = new Date(`${(referenceIso ?? todayIsoDate()).slice(0, 10)}T00:00:00Z`);
  const diffMs = target.getTime() - today.getTime();
  return Math.round(diffMs / 86_400_000);
}

export function formatCountdown(
  isoDate: string | null | undefined,
  referenceIso?: string
): {
  label: string;
  tone: 'neutral' | 'success' | 'warning' | 'danger';
} {
  const days = daysUntil(isoDate, referenceIso);
  if (days === null) {
    return { label: 'Süresiz', tone: 'neutral' };
  }
  if (days < 0) {
    return { label: `${Math.abs(days)} gün geçti`, tone: 'danger' };
  }
  if (days === 0) {
    return { label: 'Bugün', tone: 'danger' };
  }
  if (days <= 7) {
    return { label: `${days} gün`, tone: 'danger' };
  }
  if (days <= 30) {
    return { label: `${days} gün`, tone: 'warning' };
  }
  return { label: `${days} gün`, tone: 'success' };
}

export interface WeekDaySlot {
  iso: string;
  shortLabel: string;
  dayNumber: number;
  fullLabel: string;
}

export function lastNDays(count: number, referenceDate: Date = new Date()): WeekDaySlot[] {
  const slots: WeekDaySlot[] = [];
  const base = new Date(referenceDate);
  base.setHours(0, 0, 0, 0);

  for (let offset = count - 1; offset >= 0; offset -= 1) {
    const d = new Date(base);
    d.setDate(base.getDate() - offset);
    const iso = toIsoDate(d);
    slots.push({
      iso,
      shortLabel: TR_SHORT_DAYS[d.getDay()] ?? '',
      dayNumber: d.getDate(),
      fullLabel: formatIsoDate(iso),
    });
  }
  return slots;
}

export function lastSevenDays(referenceDate: Date = new Date()): WeekDaySlot[] {
  return lastNDays(7, referenceDate);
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
