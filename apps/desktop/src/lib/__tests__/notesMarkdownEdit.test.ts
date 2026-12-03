import { describe, expect, it } from 'vitest';
import { applyFormat } from '../notes/markdownEdit.js';

describe('Notes formatting', () => {
  it('wraps a selection and preserves it', () => {
    expect(applyFormat('bir not', 4, 7, 'bold')).toEqual({ value: 'bir **not**', selStart: 6, selEnd: 9 });
    expect(applyFormat('not', 3, 3, 'italic')).toEqual({ value: 'not**', selStart: 4, selEnd: 4 });
  });

  it('applies list markers at the start of every selected line', () => {
    expect(applyFormat('bir\niki', 1, 7, 'task')).toEqual({ value: '- [ ] bir\n- [ ] iki', selStart: 7, selEnd: 19 });
    expect(applyFormat('başlık', 2, 2, 'heading').value).toBe('## başlık');
    expect(applyFormat('öğe', 0, 0, 'bullet').value).toBe('- öğe');
  });

  it('uses inline or fenced code depending on the selection', () => {
    expect(applyFormat('foo', 0, 3, 'code').value).toBe('`foo`');
    expect(applyFormat('foo\nbar', 0, 7, 'code').value).toBe('```\nfoo\nbar\n```');
  });
});
