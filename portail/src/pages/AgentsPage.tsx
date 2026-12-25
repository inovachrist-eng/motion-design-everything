import { useState } from 'react';
import { Check, Copy } from 'lucide-react';

const MCP_SNIPPET = JSON.stringify(
  {
    mcpServers: {
      'motion-studio': {
        command: 'node',
        args: ['--experimental-strip-types', 'apps/mcp-server/src/index.ts'],
        env: { MOTION_STUDIO_API_URL: 'http://127.0.0.1:4789' },
      },
    },
  },
  null,
  2,
);

export function AgentsPage() {
  const [copied, setCopied] = useState(false);

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-white">Agents IA & Serveur MCP</h1>
        <p className="mt-1 text-xs text-[#9CA3AF]">
          19 outils MCP compacts (incluant list_voices & generate_voiceover) et 12 Skills progressifs.
        </p>
      </div>

      <section className="space-y-4 rounded-[12px] border border-white/8 bg-[#0E1016] p-5">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold">Configuration MCP stdio</h2>
          <button
            type="button"
            onClick={() => {
              void navigator.clipboard?.writeText(MCP_SNIPPET);
              setCopied(true);
              window.setTimeout(() => setCopied(false), 2000);
            }}
            className="flex h-8 items-center gap-1.5 rounded-[6px] border border-white/16 bg-[#151821] px-3 text-xs text-white hover:bg-white/10"
          >
            {copied ? <Check className="h-3.5 w-3.5 text-[#10B981]" /> : <Copy className="h-3.5 w-3.5" />}
            {copied ? 'Copié' : 'Copier JSON'}
          </button>
        </div>
        <pre className="overflow-x-auto rounded-[6px] border border-white/8 bg-[#1E1E1E] p-4 font-mono text-xs text-[#E5E7EB]">
          {MCP_SNIPPET}
        </pre>
      </section>
    </div>
  );
}
