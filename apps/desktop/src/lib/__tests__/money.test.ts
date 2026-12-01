import { describe, expect, it } from 'vitest';
import { addMoney, formatMoney, parseMinorUnits } from '../utils/money.js';

describe('Kuruş-accurate money utilities', () => {
  it('formats TRY, USD, and EUR minor units cleanly without floats', () => {
    expect(formatMoney({ minor_units: 125_050, currency: 'TRY' })).toBe('1.250,50 ₺');
    expect(formatMoney({ minor_units: -45_005, currency: 'TRY' })).toBe('-450,05 ₺');
    expect(formatMoney({ minor_units: 1_999, currency: 'USD' })).toBe('$19,99');
    expect(formatMoney({ minor_units: 899, currency: 'EUR' })).toBe('€8,99');
    expect(formatMoney({ minor_units: 0, currency: 'TRY' })).toBe('0,00 ₺');
  });

  it('parses Turkish and dot decimal text inputs into exact integer minor units', () => {
    expect(parseMinorUnits('1250,50')).toBe(125_050);
    expect(parseMinorUnits('1.250,50')).toBe(125_050);
    expect(parseMinorUnits('19.99')).toBe(1_999);
    expect(parseMinorUnits('42')).toBe(4_200);
    expect(parseMinorUnits('0,1')).toBe(10);
    expect(parseMinorUnits('abc')).toBeNull();
    expect(parseMinorUnits('12,345')).toBeNull();
  });

  it('adds matching currencies and rejects mismatched currencies', () => {
    const sum = addMoney(
      { minor_units: 10_025, currency: 'TRY' },
      { minor_units: 4_975, currency: 'TRY' }
    );
    expect(sum).toEqual({ minor_units: 15_000, currency: 'TRY' });

    expect(() =>
      addMoney(
        { minor_units: 1_000, currency: 'TRY' },
        { minor_units: 1_000, currency: 'EUR' }
      )
    ).toThrow(/Para birimi uyuşmazlığı/);
  });
});
