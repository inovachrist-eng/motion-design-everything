import { useMemo, useState } from 'react';
import { Check, Copy, Eye, Pause, Play, ShieldCheck } from 'lucide-react';
import catalog from '../../../packages/artistique/catalog.json';

interface LayoutEntry {
  id: string;
  family: string;
  intentTags: string[];
  description: string;
  requiredContentFields: string[];
  durationSec: { min: number; ideal: number; max: number };
  tokensUsed: string[];
  whenToUse: string;
  avoidWhen: string;
  sampleScene: Record<string, unknown>;
}

const PALETTES = {
  'tokyo-washi-econ': { label: 'Tokyo Washi', canvas: '#F4EFE6', surface: '#FBF8F2', ink: '#181A20', accent: '#C83E2B', secondary: '#2C4A6E' },
  'light-editorial': { label: 'Editorial Paper', canvas: '#FAF7F2', surface: '#FFFFFF', ink: '#141413', accent: '#E85D22', secondary: '#57534E' },
  'dark-studio': { label: 'Dark Studio', canvas: '#0B0D12', surface: '#151923', ink: '#F5F5F6', accent: '#3B82F6', secondary: '#94A3B8' },
  'mapper-editorial': { label: 'Mapper Crisp', canvas: '#F7F7F8', surface: '#FFFFFF', ink: '#111113', accent: '#2563EB', secondary: '#5C5C62' },
} as const;

type PaletteKey = keyof typeof PALETTES;

function luminance(hex: string): number {
  const n = parseInt(hex.replace('#', ''), 16);
  const ch = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * ch[0] + 0.7152 * ch[1] + 0.0722 * ch[2];
}

function wcagRatio(fg: string, bg: string): number {
  const l1 = luminance(fg);
  const l2 = luminance(bg);
  return Number(((Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05)).toFixed(2));
}

export function MotionDocsPage() {
  const layouts = catalog.layouts as LayoutEntry[];
  const families = ['all', ...(catalog.families as string[])];

  const [family, setFamily] = useState('all');
  const [selectedId, setSelectedId] = useState<string>(layouts.find((l) => l.id === 'metaphor-diagram')?.id || layouts[0]?.id || '');
  const [paletteKey, setPaletteKey] = useState<PaletteKey>('tokyo-washi-econ');
  const [progress, setProgress] = useState(65);
  const [playing, setPlaying] = useState(false);
  const [showSafeZones, setShowSafeZones] = useState(true);
  const [copied, setCopied] = useState(false);

  const filtered = useMemo(
    () => (family === 'all' ? layouts : layouts.filter((l) => l.family === family)),
    [family, layouts],
  );
  const active = layouts.find((l) => l.id === selectedId) || filtered[0] || layouts[0];
  const palette = PALETTES[paletteKey];
  const ratio = wcagRatio(palette.ink, palette.canvas);

  const copySnippet = () => {
    navigator.clipboard?.writeText(JSON.stringify(active.sampleScene, null, 2));
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1600);
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="font-mono text-xs uppercase tracking-widest text-[#9CA3AF]">Living Motion Docs · Single Source of Truth</p>
          <h1 className="mt-1 text-3xl font-bold tracking-tight text-white">Catalogue MDE ({layouts.length} layouts)</h1>
        </div>
        <div className="flex items-center gap-2">
          {(Object.keys(PALETTES) as PaletteKey[]).map((k) => (
            <button
              key={k}
              onClick={() => setPaletteKey(k)}
              className={`rounded-md border px-3 py-1.5 text-xs font-medium transition ${
                paletteKey === k ? 'border-[#3B82F6] bg-[#3B82F6]/20 text-white' : 'border-white/10 bg-[#0E1016] text-[#9CA3AF] hover:text-white'
              }`}
            >
              {PALETTES[k].label}
            </button>
          ))}
        </div>
      </div>

      <div className="flex flex-wrap gap-2">
        {families.map((f) => (
          <button
            key={f}
            onClick={() => setFamily(f)}
            className={`rounded-full px-3.5 py-1 text-xs font-mono transition ${
              family === f ? 'bg-white text-[#06070A] font-semibold' : 'bg-[#0E1016] text-[#9CA3AF] border border-white/10 hover:text-white'
            }`}
          >
            {f}
          </button>
        ))}
      </div>

      <div className="grid grid-cols-1 gap-6 lg:grid-cols-12">
        <div className="lg:col-span-4 space-y-2 max-h-[620px] overflow-y-auto pr-1">
          {filtered.map((l) => (
            <button
              key={l.id}
              onClick={() => setSelectedId(l.id)}
              className={`w-full rounded-xl border p-3.5 text-left transition ${
                active.id === l.id
                  ? 'border-[#3B82F6]/60 bg-[#3B82F6]/12 text-white'
                  : 'border-white/8 bg-[#0E1016] text-[#D1D5DB] hover:border-white/20'
              }`}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="font-mono text-sm font-semibold">{l.id}</span>
                <span className="rounded bg-white/8 px-2 py-0.5 font-mono text-[10px] text-[#9CA3AF]">{l.family}</span>
              </div>
              <p className="mt-1 line-clamp-2 text-xs text-[#9CA3AF]">{l.description}</p>
            </button>
          ))}
        </div>

        <div className="lg:col-span-8 space-y-4">
          <div className="rounded-2xl border border-white/10 bg-[#0E1016] p-5 space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div>
                <h2 className="font-mono text-xl font-bold text-white">{active.id}</h2>
                <p className="text-xs text-[#9CA3AF]">{active.whenToUse}</p>
              </div>
              <div className="flex items-center gap-2">
                <span className={`inline-flex items-center gap-1 rounded-full px-2.5 py-1 font-mono text-[11px] font-semibold ${ratio >= 4.5 ? 'bg-[#10B981]/15 text-[#34D399]' : 'bg-[#EF4444]/15 text-[#F87171]'}`}>
                  <ShieldCheck className="h-3.5 w-3.5" /> WCAG {ratio}:1
                </span>
                <button
                  onClick={() => setShowSafeZones((v) => !v)}
                  className={`inline-flex items-center gap-1 rounded-md border px-2.5 py-1 text-xs ${showSafeZones ? 'border-[#3B82F6]/60 bg-[#3B82F6]/15 text-white' : 'border-white/10 text-[#9CA3AF]'}`}
                >
                  <Eye className="h-3.5 w-3.5" /> Safe Zones
                </button>
              </div>
            </div>

            <div
              className="relative aspect-video w-full overflow-hidden rounded-xl border border-black/10 p-8 flex flex-col justify-between transition-colors"
              style={{ backgroundColor: palette.canvas, color: palette.ink }}
            >
              {showSafeZones && (
                <div className="pointer-events-none absolute inset-6 rounded-lg border border-dashed border-current opacity-25" />
              )}
              <div className="relative z-10 flex items-center justify-between">
                <span className="rounded-full px-3 py-1 font-mono text-[11px] font-bold uppercase tracking-wider text-white" style={{ backgroundColor: palette.accent }}>
                  {active.family}
                </span>
                <span className="font-mono text-xs opacity-70">
                  {active.durationSec.min}s · ideal {active.durationSec.ideal}s · max {active.durationSec.max}s
                </span>
              </div>
              <div className="relative z-10 space-y-2 transition-transform duration-300" style={{ transform: `translateY(${Math.round((1 - progress / 100) * 14)}px)`, opacity: Math.max(0.25, Math.min(1, progress / 35)) }}>
                <div className="text-3xl font-black tracking-tight">{String((active.sampleScene as { title?: string }).title || active.id)}</div>
                <p className="max-w-xl text-sm opacity-75">{active.description}</p>
              </div>
              <div className="relative z-10 h-2 w-full overflow-hidden rounded-full" style={{ backgroundColor: `${palette.secondary}28` }}>
                <div className="h-full rounded-full transition-all" style={{ width: `${progress}%`, backgroundColor: palette.accent }} />
              </div>
            </div>

            <div className="flex items-center gap-3">
              <button
                onClick={() => setPlaying((p) => !p)}
                className="inline-flex h-8 w-8 items-center justify-center rounded-md border border-white/10 bg-white/5 text-white hover:bg-white/10"
                title={playing ? 'Pause' : 'Play'}
              >
                {playing ? <Pause className="h-4 w-4" /> : <Play className="h-4 w-4" />}
              </button>
              <input
                type="range"
                min={0}
                max={100}
                value={progress}
                onChange={(e) => setProgress(Number(e.target.value))}
                className="flex-1 accent-[#3B82F6]"
              />
              <span className="w-12 text-right font-mono text-xs text-[#9CA3AF]">{progress}%</span>
            </div>
          </div>

          <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
            <div className="rounded-xl border border-white/10 bg-[#0E1016] p-4 space-y-2">
              <div className="font-mono text-xs uppercase tracking-wider text-[#9CA3AF]">Règles d&apos;usage</div>
              <p className="text-xs text-[#D1D5DB]"><strong className="text-white">Quand :</strong> {active.whenToUse}</p>
              <p className="text-xs text-[#D1D5DB]"><strong className="text-white">Éviter :</strong> {active.avoidWhen}</p>
              <p className="text-xs text-[#9CA3AF]"><strong className="text-white">Requis :</strong> {active.requiredContentFields.join(', ')}</p>
            </div>
            <div className="rounded-xl border border-white/10 bg-[#0E1016] p-4 space-y-2">
              <div className="flex items-center justify-between">
                <span className="font-mono text-xs uppercase tracking-wider text-[#9CA3AF]">Snippet mde/v6</span>
                <button onClick={copySnippet} className="inline-flex items-center gap-1 text-xs text-[#60A5FA] hover:underline">
                  {copied ? <Check className="h-3.5 w-3.5" /> : <Copy className="h-3.5 w-3.5" />}
                  {copied ? 'Copié' : 'Copier'}
                </button>
              </div>
              <pre className="max-h-36 overflow-auto rounded-lg bg-[#06070A] p-3 font-mono text-[11px] text-[#E5E7EB]">
                {JSON.stringify(active.sampleScene, null, 2)}
              </pre>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
