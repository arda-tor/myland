export type FormatKind = 'heading' | 'bold' | 'italic' | 'bullet' | 'task' | 'code';

export function applyFormat(value: string, selStart: number, selEnd: number, kind: FormatKind, inline = false) {
  const selection = value.slice(selStart, selEnd);
  const marker = { heading: '## ', bullet: '- ', task: '- [ ] ' } as const;
  if (kind === 'heading' || kind === 'bullet' || kind === 'task') {
    const start = selStart === 0 ? 0 : value.lastIndexOf('\n', selStart - 1) + 1;
    const lines = value.slice(start, selEnd).split('\n');
    const prefix = marker[kind];
    const formatted = lines.map((line) => prefix + line).join('\n');
    return {
      value: value.slice(0, start) + formatted + value.slice(selEnd),
      selStart: selStart + prefix.length,
      selEnd: selEnd + prefix.length * lines.length,
    };
  }
  const fence = !inline && kind === 'code' && selection.includes('\n');
  const wrapper = kind === 'bold' ? '**' : kind === 'italic' ? '*' : '`';
  const before = fence ? '```\n' : wrapper;
  const after = fence ? '\n```' : wrapper;
  if (!fence && selStart >= wrapper.length &&
      value.slice(selStart - wrapper.length, selStart) === wrapper &&
      value.slice(selEnd, selEnd + wrapper.length) === wrapper) {
    return {
      value: value.slice(0, selStart - wrapper.length) + selection + value.slice(selEnd + wrapper.length),
      selStart: selStart - wrapper.length,
      selEnd: selEnd - wrapper.length,
    };
  }
  return {
    value: value.slice(0, selStart) + before + selection + after + value.slice(selEnd),
    selStart: selStart + before.length,
    selEnd: selEnd + before.length,
  };
}
