import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const __dirname = dirname(fileURLToPath(import.meta.url));
const srcDir = resolve(__dirname, '..');
const stylesDir = join(srcDir, 'styles');
const componentsDir = join(srcDir, 'components');

function readText(filePath: string): string {
  return readFileSync(filePath, 'utf8');
}

function collectFiles(dir: string, exts: string[]): string[] {
  const results: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const fullPath = join(dir, entry.name);
    if (entry.isDirectory()) {
      results.push(...collectFiles(fullPath, exts));
    } else if (exts.some((ext) => entry.name.endsWith(ext))) {
      results.push(fullPath);
    }
  }
  return results;
}

function hexToRgb(hex: string): [number, number, number] {
  const raw = hex.replace('#', '');
  if (raw.length === 3 || raw.length === 4) {
    const r = parseInt(raw[0]! + raw[0]!, 16);
    const g = parseInt(raw[1]! + raw[1]!, 16);
    const b = parseInt(raw[2]! + raw[2]!, 16);
    return [r, g, b];
  }
  const r = parseInt(raw.slice(0, 2), 16);
  const g = parseInt(raw.slice(2, 4), 16);
  const b = parseInt(raw.slice(4, 6), 16);
  return [r, g, b];
}

function srgbChannelToLinear(channel255: number): number {
  const c = channel255 / 255;
  return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
}

function relativeLuminance(hex: string): number {
  const [r, g, b] = hexToRgb(hex);
  const rl = srgbChannelToLinear(r);
  const gl = srgbChannelToLinear(g);
  const bl = srgbChannelToLinear(b);
  return 0.2126 * rl + 0.7152 * gl + 0.0722 * bl;
}

function contrastRatio(hexA: string, hexB: string): number {
  const la = relativeLuminance(hexA);
  const lb = relativeLuminance(hexB);
  const lighter = Math.max(la, lb);
  const darker = Math.min(la, lb);
  return (lighter + 0.05) / (darker + 0.05);
}

function rgbToOklch(r255: number, g255: number, b255: number): { l: number; c: number; h: number } {
  const r = srgbChannelToLinear(r255);
  const g = srgbChannelToLinear(g255);
  const b = srgbChannelToLinear(b255);

  const l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
  const m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
  const s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;

  const l_ = Math.cbrt(l);
  const m_ = Math.cbrt(m);
  const s_ = Math.cbrt(s);

  const L = 0.2104542553 * l_ + 0.793617785 * m_ - 0.0040720468 * s_;
  const A = 1.9779984951 * l_ - 2.428592205 * m_ + 0.4505937099 * s_;
  const B = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.808675766 * s_;

  const C = Math.hypot(A, B);
  let H = (Math.atan2(B, A) * 180) / Math.PI;
  if (H < 0) H += 360;
  return { l: L, c: C, h: H };
}

function extractCssVar(cssBlock: string, varName: string): string {
  const escaped = varName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const match = cssBlock.match(new RegExp(`${escaped}\\s*:\\s*([^;]+);`));
  expect(match, `Expected CSS variable ${varName} to be defined`).not.toBeNull();
  return match![1]!.trim();
}

describe('@myland/ui design system tokens and anti-slop discipline', () => {
  const tokensCss = readText(join(stylesDir, 'tokens.css'));
  const baseCss = readText(join(stylesDir, 'base.css'));
  const motionCss = readText(join(stylesDir, 'motion.css'));
  const indexCss = readText(join(stylesDir, 'index.css'));
  const allStyleAndComponentFiles = collectFiles(srcDir, ['.css', '.svelte']);

  it('contains zero violet or lavender colors anywhere in CSS or Svelte components', () => {
    const forbiddenNamedColors =
      /\b(purple|violet|lavender|indigo|magenta|fuchsia|plum|orchid|amethyst|rebeccapurple|blueviolet|mediumpurple|darkviolet|darkorchid|mediumorchid|thistle)\b/gi;

    for (const filePath of allStyleAndComponentFiles) {
      const content = readText(filePath);
      const strippedComments = content.replace(/\/\*[\s\S]*?\*\//g, '');

      // Named purple/violet colors in CSS values (strip comments first)
      const styleBlocks = filePath.endsWith('.css')
        ? [strippedComments]
        : Array.from(strippedComments.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g), (m) => m[1]!);

      for (const css of styleBlocks) {
        expect(css.match(forbiddenNamedColors), `Forbidden violet keyword in ${filePath}`).toBeNull();

        // Check all hex colors in OKLCH space: forbid hue 270..330 for chromatic colors
        for (const match of css.matchAll(/#([0-9a-fA-F]{3,8})\b/g)) {
          const hex = `#${match[1]!}`;
          if (match[1]!.length !== 3 && match[1]!.length !== 6 && match[1]!.length !== 8) continue;
          const [r, g, b] = hexToRgb(hex);
          const { c, h } = rgbToOklch(r, g, b);
          if (c > 0.025) {
            expect(
              h >= 270 && h <= 330,
              `Hex color ${hex} in ${filePath} has forbidden violet/lavender OKLCH hue ${h.toFixed(1)}deg`
            ).toBe(false);
          }
        }

        // Check explicit oklch(...) declarations
        for (const match of css.matchAll(/oklch\(\s*[\d.]+%?\s+([\d.]+)\s+([\d.]+)(?:deg)?/gi)) {
          const chroma = Number(match[1]);
          const hue = Number(match[2]);
          if (chroma > 0.025) {
            expect(
              hue >= 270 && hue <= 330,
              `OKLCH color ${match[0]} in ${filePath} falls in forbidden 270-330deg violet range`
            ).toBe(false);
          }
        }
      }
    }
  });

  it('contains zero pure black (#000 / #000000 / rgb(0, 0, 0)), zero glassmorphism, and zero tilt', () => {
    for (const filePath of allStyleAndComponentFiles) {
      const content = readText(filePath);
      const stripped = content.replace(/\/\*[\s\S]*?\*\//g, '');

      expect(stripped, `Pure #000000 forbidden in ${filePath}`).not.toMatch(/#000000\b/i);
      expect(stripped, `Pure #000 forbidden in ${filePath}`).not.toMatch(/#000\b(?![0-9a-fA-F])/i);
      expect(stripped, `Pure rgb(0,0,0) forbidden in ${filePath}`).not.toMatch(
        /rgba?\(\s*0[\s,]+0[\s,]+0\b/i
      );
      expect(stripped, `Glassmorphism backdrop-filter forbidden in ${filePath}`).not.toMatch(
        /backdrop-filter\s*:/i
      );
      expect(stripped, `Tilt/3D transform forbidden in ${filePath}`).not.toMatch(
        /rotate3d\(|skew[XY]?\(|perspective\(/i
      );
    }
  });

  it('defines all required dual-theme, spacing, radius, typography, and motion tokens', () => {
    const requiredTokens = [
      '--g-main',
      '--g-alt',
      '--bg',
      '--surface',
      '--card',
      '--ink',
      '--muted',
      '--action',
      '--action-ink',
      '--line',
      '--status-success',
      '--status-warning',
      '--status-danger',
      '--r-sm',
      '--r-md',
      '--r-lg',
      '--r-btn',
      '--s-1',
      '--s-2',
      '--s-3',
      '--s-4',
      '--s-5',
      '--s-6',
      '--s-7',
      '--s-8',
      '--m-in',
      '--m-out',
      '--m-press',
      '--ease',
      '--t-label',
      '--t-body',
      '--btn-h',
      '--rail-w',
      '--rail-collapsed-w',
      '--topbar-h',
      '--row-h',
      '--font-mono',
      '--chart-income',
      '--chart-expense',
      '--chart-bar-bg',
      '--heat-0',
      '--heat-1',
      '--heat-2',
      '--heat-3'
    ];

    for (const token of requiredTokens) {
      expect(tokensCss, `Missing token ${token} in tokens.css`).toContain(`${token}:`);
    }

    expect(tokensCss).toContain('[data-theme="dark"]');
    expect(tokensCss).toContain('[data-theme="light"]');
    expect(tokensCss).toContain('[data-radius="sharp"]');
    expect(extractCssVar(tokensCss, '--r-sm')).toBe('4px');
    expect(extractCssVar(tokensCss, '--r-md')).toBe('6px');
    expect(extractCssVar(tokensCss, '--r-lg')).toBe('8px');
    expect(extractCssVar(tokensCss, '--r-btn')).toBe('6px');
    expect(extractCssVar(tokensCss, '--rail-w')).toBe('248px');
    expect(extractCssVar(tokensCss, '--rail-collapsed-w')).toBe('68px');
    expect(extractCssVar(tokensCss, '--topbar-h')).toBe('52px');
    expect(extractCssVar(tokensCss, '--row-h')).toBe('44px');
    expect(extractCssVar(tokensCss, '--font-mono')).toContain('JetBrains Mono');
    expect(extractCssVar(tokensCss, '--m-in')).toBe('150ms');
    expect(extractCssVar(tokensCss, '--m-out')).toBe('120ms');
    expect(extractCssVar(tokensCss, '--m-press')).toBe('90ms');
    expect(extractCssVar(tokensCss, '--ease')).toBe('cubic-bezier(.2, .8, .2, 1)');
    expect(indexCss).toContain('./tokens.css');
    expect(indexCss).toContain('./base.css');
    expect(indexCss).toContain('./motion.css');
  });

  it('meets WCAG AA/AAA contrast requirements for both dark and light themes including charts and heatmap', () => {
    const darkBlock = tokensCss.split(':root[data-theme="light"]')[0]!;
    const lightBlock = tokensCss.split(':root[data-theme="light"]')[1]!;

    const checkTheme = (name: string, block: string) => {
      const main = extractCssVar(block, '--g-main');
      const card = extractCssVar(block, '--card');
      const ink = extractCssVar(block, '--ink');
      const muted = extractCssVar(block, '--muted');
      const action = extractCssVar(block, '--action');
      const actionInk = extractCssVar(block, '--action-ink');
      const chartIncome = extractCssVar(block, '--chart-income');
      const chartExpense = extractCssVar(block, '--chart-expense');
      const chartBarBg = extractCssVar(block, '--chart-bar-bg');
      const heat0 = extractCssVar(block, '--heat-0');
      const heat1 = extractCssVar(block, '--heat-1');
      const heat2 = extractCssVar(block, '--heat-2');
      const heat3 = extractCssVar(block, '--heat-3');

      expect(contrastRatio(ink, main), `${name}: ink on main >= 7:1`).toBeGreaterThanOrEqual(7);
      expect(contrastRatio(ink, card), `${name}: ink on card >= 7:1`).toBeGreaterThanOrEqual(7);
      expect(contrastRatio(muted, main), `${name}: muted on main >= 4.5:1`).toBeGreaterThanOrEqual(4.5);
      expect(contrastRatio(muted, card), `${name}: muted on card >= 4.5:1`).toBeGreaterThanOrEqual(4.5);
      expect(contrastRatio(actionInk, action), `${name}: button text on action >= 4.5:1`).toBeGreaterThanOrEqual(4.5);
      expect(contrastRatio(action, main), `${name}: action on main >= 3:1`).toBeGreaterThanOrEqual(3);
      expect(contrastRatio(action, card), `${name}: action on card >= 3:1`).toBeGreaterThanOrEqual(3);
      expect(contrastRatio(chartIncome, card), `${name}: chart-income on card >= 3:1`).toBeGreaterThanOrEqual(3);
      expect(contrastRatio(chartExpense, card), `${name}: chart-expense on card >= 3:1`).toBeGreaterThanOrEqual(3);
      expect(contrastRatio(heat3, card), `${name}: heat-3 peak on card >= 3:1`).toBeGreaterThanOrEqual(3);
      expect(chartBarBg).toMatch(/^#[0-9a-fA-F]{6}$/);
      expect(heat0).toMatch(/^#[0-9a-fA-F]{6}$/);
      expect(heat1).toMatch(/^#[0-9a-fA-F]{6}$/);
      expect(heat2).toMatch(/^#[0-9a-fA-F]{6}$/);
    };

    checkTheme('dark', darkBlock);
    checkTheme('light', lightBlock);
  });

  it('includes prefers-reduced-motion support, instant focus ring, and tabular-nums utility', () => {
    expect(motionCss).toContain('@media (prefers-reduced-motion: reduce)');
    expect(motionCss).toContain('.m-nolift');
    expect(motionCss).toContain('.ml-drawer-panel');
    expect(motionCss).toContain('translateY(-1px)');
    expect(motionCss).toContain('scale(0.985)');
    expect(baseCss).toContain(':focus-visible');
    expect(baseCss).toContain('2px solid var(--action)');
    expect(baseCss).toContain('font-variant-numeric: tabular-nums');
    expect(baseCss).toContain('.t-mono');
  });

  it('never declares a font-size smaller than 13px', () => {
    for (const filePath of allStyleAndComponentFiles) {
      const content = readText(filePath);
      for (const match of content.matchAll(/font-size\s*:\s*(\d+(?:\.\d+)?)px/gi)) {
        const size = Number(match[1]);
        expect(size, `font-size ${size}px below 13px floor in ${filePath}`).toBeGreaterThanOrEqual(13);
      }
    }
  });

  it('exports all 12 required components with core accessibility attributes', () => {
    const indexTs = readText(join(srcDir, 'index.ts'));
    const requiredComponents = [
      'Button',
      'Card',
      'Drawer',
      'Input',
      'Textarea',
      'Select',
      'Badge',
      'StatusBadge',
      'PageHeader',
      'EmptyState',
      'Modal',
      'CommandPalette'
    ];

    for (const comp of requiredComponents) {
      expect(indexTs).toContain(`as ${comp}`);
    }

    for (const fieldComp of ['Input.svelte', 'Textarea.svelte', 'Select.svelte']) {
      const src = readText(join(componentsDir, fieldComp));
      expect(src, `${fieldComp} must render visible <label for>`).toMatch(/<label[^>]*for=/);
      expect(src, `${fieldComp} must expose aria-invalid`).toContain('aria-invalid');
      expect(src, `${fieldComp} must expose aria-describedby`).toContain('aria-describedby');
    }

    for (const dialogComp of ['Modal.svelte', 'Drawer.svelte', 'CommandPalette.svelte']) {
      const src = readText(join(componentsDir, dialogComp));
      expect(src, `${dialogComp} must have role="dialog"`).toContain('role="dialog"');
      expect(src, `${dialogComp} must have aria-modal="true"`).toContain('aria-modal="true"');
    }

    const drawerSrc = readText(join(componentsDir, 'Drawer.svelte'));
    expect(drawerSrc).toContain('aria-labelledby');
    expect(drawerSrc).toContain("event.key === 'Escape'");
    expect(drawerSrc).toContain('Paneli kapat');
    expect(drawerSrc).toContain('width: var(--btn-h)');
    expect(drawerSrc).toContain('height: var(--btn-h)');
  });
});
