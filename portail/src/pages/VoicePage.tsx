import { useEffect, useState } from 'react';
import { Cloud, Cpu, Mic, Volume2 } from 'lucide-react';
import { api, type SynthesizeTtsOutput, type TtsVoice } from '../lib/api';

export function VoicePage() {
  const [mode, setMode] = useState<'local' | 'external'>('local');
  const [voices, setVoices] = useState<TtsVoice[]>([]);
  const [selectedVoice, setSelectedVoice] = useState('');
  const [text, setText] = useState(
    'Arrêtez de recoder le même backend. Avec Mapper, vos collections, APIs publiques et outils MCP sont prêts en quelques secondes.',
  );
  const [apiKey, setApiKey] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [output, setOutput] = useState<SynthesizeTtsOutput | null>(null);

  useEffect(() => {
    let active = true;
    api
      .listVoices(mode)
      .then((list) => {
        if (!active) return;
        setVoices(list);
        if (list[0]) setSelectedVoice(list[0].id);
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, [mode]);

  const handleSynthesize = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!text.trim()) return;
    setLoading(true);
    setError(null);
    const chosen = voices.find((v) => v.id === selectedVoice);
    try {
      const res = await api.synthesizeTts({
        text: text.trim(),
        lang: chosen?.lang === 'multi' ? 'fr-FR' : (chosen?.lang ?? 'fr-FR'),
        voice: selectedVoice,
        mode,
        provider: chosen?.provider ?? (mode === 'local' ? 'local-neural' : 'openai'),
        api_key: mode === 'external' && apiKey.trim() ? apiKey.trim() : undefined,
      });
      setOutput(res);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Échec de la synthèse vocale.');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-white">Synthèse Vocale Multilingue</h1>
        <p className="mt-1 text-xs text-[#9CA3AF]">
          Choisissez entre le moteur local gratuit (sans clé API) ou une API externe haute définition (OpenAI / ElevenLabs).
        </p>
      </div>

      {/* Mode Switcher */}
      <div className="grid grid-cols-2 gap-3">
        <button
          type="button"
          onClick={() => setMode('local')}
          className={`flex items-center gap-3 rounded-[12px] border p-4 text-left transition-colors ${
            mode === 'local'
              ? 'border-[#10B981]/60 bg-[#10B981]/10 text-white'
              : 'border-white/8 bg-[#0E1016] text-[#9CA3AF]'
          }`}
        >
          <Cpu className="h-5 w-5 text-[#10B981]" />
          <div>
            <div className="text-sm font-semibold">Mode Local (Gratuit)</div>
            <div className="text-xs text-[#9CA3AF]">10+ langues · Zéro clé API · Privé</div>
          </div>
        </button>

        <button
          type="button"
          onClick={() => setMode('external')}
          className={`flex items-center gap-3 rounded-[12px] border p-4 text-left transition-colors ${
            mode === 'external'
              ? 'border-[#3B82F6]/60 bg-[#3B82F6]/10 text-white'
              : 'border-white/8 bg-[#0E1016] text-[#9CA3AF]'
          }`}
        >
          <Cloud className="h-5 w-5 text-[#3B82F6]" />
          <div>
            <div className="text-sm font-semibold">API Externe (Cloud)</div>
            <div className="text-xs text-[#9CA3AF]">OpenAI TTS · ElevenLabs Multilingue v2</div>
          </div>
        </button>
      </div>

      <form
        onSubmit={handleSynthesize}
        className="space-y-4 rounded-[12px] border border-white/8 bg-[#0E1016] p-5"
      >
        <div>
          <label htmlFor="tts-voice" className="mb-1.5 block text-xs text-[#9CA3AF]">
            Voix & Langue ({voices.length} disponibles)
          </label>
          <select
            id="tts-voice"
            value={selectedVoice}
            onChange={(e) => setSelectedVoice(e.target.value)}
            className="h-10 w-full rounded-[6px] border border-white/16 bg-[#06070A] px-3 text-sm text-white"
          >
            {voices.map((v) => (
              <option key={v.id} value={v.id}>
                {v.name} — {v.lang} ({v.provider})
              </option>
            ))}
          </select>
        </div>

        {mode === 'external' && (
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
            className="w-full rounded-[6px] border border-white/16 bg-[#06070A] p-3 text-sm text-white"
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
          {loading ? 'Synthèse en cours…' : 'Générer la voix-off MP3'}
        </button>
      </form>

      {output && (
        <div className="space-y-3 rounded-[12px] border border-[#10B981]/30 bg-[#0E1016] p-5">
          <div className="flex items-center justify-between text-xs">
            <span className="flex items-center gap-2 font-medium text-[#10B981]">
              <Volume2 className="h-4 w-4" />
              Voix-off prête ({output.voice})
            </span>
            <span className="font-mono text-[#9CA3AF]">
              {(output.size_bytes / 1024).toFixed(1)} Ko · {output.mode}
            </span>
          </div>
          <audio controls src={output.url} className="w-full" />
        </div>
      )}
    </div>
  );
}
