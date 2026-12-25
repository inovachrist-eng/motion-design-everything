import { useEffect, useState } from 'react';
import { Cloud, Cpu, Download, Mic, Sparkles, Volume2 } from 'lucide-react';
import { api, type SynthesizeTtsOutput, type TtsVoice } from '../lib/api';

const LANG_FILTERS = [
  { code: '', label: 'Toutes' },
  { code: 'fr', label: 'FR' },
  { code: 'en', label: 'EN' },
  { code: 'es', label: 'ES' },
  { code: 'de', label: 'DE' },
  { code: 'ar', label: 'AR' },
  { code: 'ja', label: 'JA' },
  { code: 'zh', label: 'ZH' },
];

const RATES = [
  { value: '-10%', label: '0.9x (Posé)' },
  { value: '+0%', label: '1.0x (Naturel)' },
  { value: '+6%', label: '1.06x (Dynamique)' },
  { value: '+14%', label: '1.14x (TikTok)' },
];

export function VoicePage() {
  const [tier, setTier] = useState<'edge-neural' | 'local-offline' | 'external'>('edge-neural');
  const [langFilter, setLangFilter] = useState('fr');
  const [voices, setVoices] = useState<TtsVoice[]>([]);
  const [selectedVoice, setSelectedVoice] = useState('');
  const [rate, setRate] = useState('+6%');
  const [text, setText] = useState(
    'Construire un backend moderne ne devrait pas prendre trois semaines. Avec Mapper et son Schema Engine v3, vos APIs publiques et vos dix-huit outils MCP sont prêts en quelques secondes.',
  );
  const [apiKey, setApiKey] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [history, setHistory] = useState<SynthesizeTtsOutput[]>([]);

  useEffect(() => {
    let active = true;
    const mode = tier === 'external' ? 'external' : 'local';
    api
      .listVoices(mode, langFilter || undefined)
      .then((list) => {
        if (!active) return;
        const filtered =
          tier === 'local-offline'
            ? list.filter((v) => v.provider === 'local-offline')
            : tier === 'edge-neural'
              ? list.filter((v) => v.provider === 'edge-neural')
              : list;
        setVoices(filtered);
        if (filtered[0]) setSelectedVoice(filtered[0].id);
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, [tier, langFilter]);

  const handleSynthesize = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!text.trim()) return;
    setLoading(true);
    setError(null);
    const chosen = voices.find((v) => v.id === selectedVoice);
    const mode = tier === 'external' ? 'external' : 'local';
    try {
      const res = await api.synthesizeTts({
        text: text.trim(),
        lang: chosen?.lang === 'multi' ? 'fr-FR' : (chosen?.lang ?? 'fr-FR'),
        voice: selectedVoice || 'fr-FR-HenriNeural',
        rate,
        mode,
        provider: chosen?.provider ?? tier,
        api_key: mode === 'external' && apiKey.trim() ? apiKey.trim() : undefined,
      });
      setHistory((prev) => [res, ...prev]);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Échec de la synthèse vocale.');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="mx-auto max-w-4xl space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-white">Studio Voix IA Multilingue</h1>
        <p className="mt-1 text-xs text-[#9CA3AF]">
          Voix neurales humaines gratuites (Edge Neural, 40+ langues), mode 100 % hors-ligne ou API externe (OpenAI / ElevenLabs).
        </p>
      </div>

      {/* 3-Tier Engine Selector */}
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
        <button
          type="button"
          onClick={() => setTier('edge-neural')}
          className={`flex items-start gap-3 rounded-[12px] border p-4 text-left transition-colors ${
            tier === 'edge-neural'
              ? 'border-[#10B981]/60 bg-[#10B981]/10 text-white'
              : 'border-white/8 bg-[#0E1016] text-[#9CA3AF]'
          }`}
        >
          <Sparkles className="mt-0.5 h-5 w-5 shrink-0 text-[#10B981]" />
          <div>
            <div className="text-sm font-semibold">Edge Neural (Gratuit)</div>
            <div className="mt-0.5 text-xs text-[#9CA3AF]">Voix humaine studio · 40+ langues · 0 clé</div>
          </div>
        </button>

        <button
          type="button"
          onClick={() => setTier('local-offline')}
          className={`flex items-start gap-3 rounded-[12px] border p-4 text-left transition-colors ${
            tier === 'local-offline'
              ? 'border-[#3B82F6]/60 bg-[#3B82F6]/10 text-white'
              : 'border-white/8 bg-[#0E1016] text-[#9CA3AF]'
          }`}
        >
          <Cpu className="mt-0.5 h-5 w-5 shrink-0 text-[#3B82F6]" />
          <div>
            <div className="text-sm font-semibold">Offline Local</div>
            <div className="mt-0.5 text-xs text-[#9CA3AF]">100 % hors-ligne · Privé · Sans réseau</div>
          </div>
        </button>

        <button
          type="button"
          onClick={() => setTier('external')}
          className={`flex items-start gap-3 rounded-[12px] border p-4 text-left transition-colors ${
            tier === 'external'
              ? 'border-[#3B82F6]/60 bg-[#3B82F6]/10 text-white'
              : 'border-white/8 bg-[#0E1016] text-[#9CA3AF]'
          }`}
        >
          <Cloud className="mt-0.5 h-5 w-5 shrink-0 text-[#3B82F6]" />
          <div>
            <div className="text-sm font-semibold">API Externe Pro</div>
            <div className="mt-0.5 text-xs text-[#9CA3AF]">OpenAI TTS · ElevenLabs Multilingue v2</div>
          </div>
        </button>
      </div>

      {/* Language Filter Pills */}
      {tier === 'edge-neural' && (
        <div className="flex flex-wrap items-center gap-1.5">
          {LANG_FILTERS.map((lf) => (
            <button
              key={lf.code || 'all'}
              type="button"
              onClick={() => setLangFilter(lf.code)}
              className={`rounded-full border px-3 py-1 text-xs font-medium transition-colors ${
                langFilter === lf.code
                  ? 'border-[#3B82F6] bg-[#3B82F6]/15 text-white'
                  : 'border-white/10 bg-[#0E1016] text-[#9CA3AF] hover:text-white'
              }`}
            >
              {lf.label}
            </button>
          ))}
        </div>
      )}

      <form
        onSubmit={handleSynthesize}
        className="space-y-4 rounded-[12px] border border-white/8 bg-[#0E1016] p-5"
      >
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
          <div className="sm:col-span-2">
            <label htmlFor="tts-voice" className="mb-1.5 block text-xs text-[#9CA3AF]">
              Voix ({voices.length} disponibles)
            </label>
            <select
              id="tts-voice"
              value={selectedVoice}
              onChange={(e) => setSelectedVoice(e.target.value)}
              className="h-10 w-full rounded-[6px] border border-white/16 bg-[#06070A] px-3 text-sm text-white"
            >
              {voices.map((v) => (
                <option key={v.id} value={v.id}>
                  {v.name} — {v.lang}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label htmlFor="tts-rate" className="mb-1.5 block text-xs text-[#9CA3AF]">
              Rythme vocal
            </label>
            <select
              id="tts-rate"
              value={rate}
              onChange={(e) => setRate(e.target.value)}
              className="h-10 w-full rounded-[6px] border border-white/16 bg-[#06070A] px-3 text-sm text-white"
            >
              {RATES.map((r) => (
                <option key={r.value} value={r.value}>
                  {r.label}
                </option>
              ))}
            </select>
          </div>
        </div>

        {tier === 'external' && (
          <div>
            <label htmlFor="tts-key" className="mb-1.5 block text-xs text-[#9CA3AF]">
              Clé API (optionnelle si déjà définie dans OPENAI_API_KEY / ELEVENLABS_API_KEY)
            </label>
            <input
              id="tts-key"
              type="password"
              value={apiKey}
              onChange={(e) => setApiKey(e.target.value)}
              placeholder="sk-... ou clé ElevenLabs"
              className="h-10 w-full rounded-[6px] border border-white/16 bg-[#06070A] px-3 font-mono text-xs text-white"
            />
          </div>
        )}

        <div>
          <label htmlFor="tts-text" className="mb-1.5 block text-xs text-[#9CA3AF]">
            Script voix-off
          </label>
          <textarea
            id="tts-text"
            rows={4}
            required
            value={text}
            onChange={(e) => setText(e.target.value)}
            className="w-full rounded-[6px] border border-white/16 bg-[#06070A] p-3 text-sm leading-relaxed text-white"
          />
        </div>

        {error && (
          <div role="alert" className="rounded-[6px] border border-red-500/30 bg-red-500/10 px-3 py-2 text-xs text-red-200">
            {error}
          </div>
        )}

        <button
          type="submit"
          disabled={loading}
          className="flex h-10 w-full items-center justify-center gap-2 rounded-[6px] bg-[#3B82F6] text-sm font-medium text-white hover:bg-[#2563EB] disabled:opacity-50"
        >
          <Mic className="h-4 w-4" />
          {loading ? 'Synthèse neurale en cours…' : 'Générer la voix-off MP3'}
        </button>
      </form>

      {history.length > 0 && (
        <section className="space-y-3">
          <h2 className="text-sm font-semibold text-white">Prises générées ({history.length})</h2>
          {history.map((item) => (
            <div
              key={item.id}
              className="space-y-3 rounded-[12px] border border-[#10B981]/30 bg-[#0E1016] p-4"
            >
              <div className="flex items-center justify-between text-xs">
                <span className="flex items-center gap-2 font-medium text-[#10B981]">
                  <Volume2 className="h-4 w-4" />
                  {item.voice} ({item.provider})
                </span>
                <div className="flex items-center gap-3">
                  <span className="font-mono text-[#9CA3AF]">
                    {(item.size_bytes / 1024).toFixed(1)} Ko
                  </span>
                  <a
                    href={item.url}
                    download={item.filename}
                    className="inline-flex items-center gap-1 rounded-[6px] border border-white/16 px-2.5 py-1 text-xs text-white hover:bg-white/10"
                  >
                    <Download className="h-3.5 w-3.5" />
                    MP3
                  </a>
                </div>
              </div>
              <audio controls src={item.url} className="w-full" />
            </div>
          ))}
        </section>
      )}
    </div>
  );
}
