export type Currency = 'TRY' | 'USD' | 'EUR';

export interface Money {
  minor_units: number;
  currency: Currency;
}

const CURRENCY_SYMBOLS: Record<Currency, string> = {
  TRY: '₺',
  USD: '$',
  EUR: '€',
};

/**
 * Formats integer minor units (kuruş / cents) without floating-point precision loss.
 * Example: { minor_units: 125050, currency: 'TRY' } -> "1.250,50 ₺"
 */
export function formatMoney(money: Money): string {
  const negative = money.minor_units < 0;
  const absUnits = Math.abs(Math.trunc(money.minor_units));
  const major = Math.floor(absUnits / 100);
  const minor = absUnits % 100;

  const majorFormatted = major.toString().replace(/\B(?=(\d{3})+(?!\d))/g, '.');
  const minorFormatted = minor.toString().padStart(2, '0');
  const sign = negative ? '-' : '';
  const symbol = CURRENCY_SYMBOLS[money.currency];

  if (money.currency === 'TRY') {
    return `${sign}${majorFormatted},${minorFormatted} ${symbol}`;
  }
  return `${sign}${symbol}${majorFormatted},${minorFormatted}`;
}

/**
 * Parses a decimal text input like "1250,50" or "1250.50" into exact integer minor units.
 * Returns null if the input is invalid or non-numeric.
 */
export function parseMinorUnits(raw: string): number | null {
  const cleaned = raw.trim().replace(/\s+/g, '');
  if (cleaned.length === 0) {
    return null;
  }

  let normalized = cleaned;
  const hasComma = normalized.includes(',');
  const hasDot = normalized.includes('.');
  if (hasComma && hasDot) {
    // Assume Turkish format "1.250,50" when comma is last separator
    if (normalized.lastIndexOf(',') > normalized.lastIndexOf('.')) {
      normalized = normalized.replace(/\./g, '').replace(',', '.');
    } else {
      normalized = normalized.replace(/,/g, '');
    }
  } else if (hasComma) {
    normalized = normalized.replace(',', '.');
  }

  if (!/^-?\d+(?:\.\d{1,2})?$/.test(normalized)) {
    return null;
  }

  const negative = normalized.startsWith('-');
  const unsigned = negative ? normalized.slice(1) : normalized;
  const [majorPart, minorPart = ''] = unsigned.split('.');
  const major = Number.parseInt(majorPart, 10);
  const minor = Number.parseInt(minorPart.padEnd(2, '0'), 10);

  if (!Number.isSafeInteger(major) || !Number.isSafeInteger(minor)) {
    return null;
  }

  const total = major * 100 + minor;
  if (!Number.isSafeInteger(total)) {
    return null;
  }
  return negative ? -total : total;
}

/**
 * Adds two Money values of the same currency safely using integer arithmetic.
 */
export function addMoney(a: Money, b: Money): Money {
  if (a.currency !== b.currency) {
    throw new Error(`Para birimi uyuşmazlığı: ${a.currency} ve ${b.currency}`);
  }
  const sum = a.minor_units + b.minor_units;
  if (!Number.isSafeInteger(sum)) {
    throw new Error('Para tutarı güvenli tam sayı sınırını aştı.');
  }
  return { minor_units: sum, currency: a.currency };
}
