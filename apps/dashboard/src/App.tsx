import { useCallback, useEffect, useState } from 'react';
import { motion } from 'motion/react';
import {
  Activity,
  Blocks,
  Bot,
  Check,
  Copy,
  Film,
  FolderKanban,
  History,
  Layers,
  Play,
  Plus,
  RefreshCw,
  Search,
  Trash2,
  X,
} from 'lucide-react';
import {
  api,
  connectMetricsSocket,
  type ComponentSimilarityReport,
  type HealthResponse,
  type LiveMetricsSnapshot,
  type MetricHistoryPoint,
  type OptimizationRecommendation,
  type Project,
  type ProjectHistoryEntry,
  type RenderArtifact,
  type RenderJob,
  type RenderProfile,
  type Scene,
  type SharedComponentRecord,
  type Video,
  type Workspace,
} from './lib/api';

type Section = 'studio' | 'components' | 'monitoring' | 'agents';

const SCENE_TEMPLATES = [
  { id: 'hero-title', label: 'Hero Title (GSAP)' },
  { id: 'feature-showcase', label: 'Feature Showcase (Motion)' },
  { id: 'metrics-pulse', label: 'Metrics Pulse (Lottie)' },
  { id: 'outro-cta', label: 'Outro CTA 3D (Three.js)' },
] as const;

export default function App() {
  const [section, setSection] = useState<Section>('studio');
  const [health, setHealth] = useState<HealthResponse | null>(null);
  const [metrics, setMetrics] = useState<LiveMetricsSnapshot | null>(null);
  const [wsConnected, setWsConnected] = useState(false);

  const [workspaces, setWorkspaces] = useState<Workspace[]>([]);
  const [selectedWsId, setSelectedWsId] = useState<string>('');
  const [projects, setProjects] = useState<Project[]>([]);
  const [selectedProject, setSelectedProject] = useState<Project | null>(null);
  const [history, setHistory] = useState<ProjectHistoryEntry[]>([]);

  const [videos, setVideos] = useState<Video[]>([]);
  const [selectedVideo, setSelectedVideo] = useState<Video | null>(null);
  const [scenes, setScenes] = useState<Scene[]>([]);
  const [renders, setRenders] = useState<RenderArtifact[]>([]);
  const [activeJob, setActiveJob] = useState<RenderJob | null>(null);
  const [renderProfile, setRenderProfile] = useState<RenderProfile>('draft');

  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const [wsModalOpen, setWsModalOpen] = useState(false);
  const [wsName, setWsName] = useState('');
  const [wsRoot, setWsRoot] = useState('');

  const [projModalOpen, setProjModalOpen] = useState(false);
  const [projName, setProjName] = useState('');
  const [projDesc, setProjDesc] = useState('');

  const [videoModalOpen, setVideoModalOpen] = useState(false);
  const [videoTitle, setVideoTitle] = useState('');

  const [metricHistory, setMetricHistory] = useState<MetricHistoryPoint[]>([]);
  const [recommendations, setRecommendations] = useState<OptimizationRecommendation[]>([]);
  const [components, setComponents] = useState<SharedComponentRecord[]>([]);
  const [compQuery, setCompQuery] = useState('');
  const [compareA, setCompareA] = useState('');
  const [compareB, setCompareB] = useState('');
  const [compareResults, setCompareResults] = useState<ComponentSimilarityReport[]>([]);
  const [copiedMcp, setCopiedMcp] = useState(false);

  const loadAll = useCallback(async () => {
    try {
      const [h, m, ws] = await Promise.all([
        api.health(),
        api.metricsLive(),
        api.listWorkspaces(),
      ]);
      setHealth(h);
      setMetrics(m);
      setWorkspaces(ws);
      const activeWs = selectedWsId || ws[0]?.id || '';
      setSelectedWsId(activeWs);
      const projs = await api.listProjects(activeWs || undefined);
      setProjects(projs);
      setError(null);
    } catch (err) {
      setError(
        err instanceof Error
          ? `Connexion au runtime Rust impossible (${err.message}). Vérifiez que MotionStudio.exe tourne sur 127.0.0.1:4789.`
          : 'Connexion au runtime Rust impossible.',
      );
    } finally {
      setLoading(false);
    }
  }, [selectedWsId]);

  useEffect(() => {
    let active = true;
    Promise.all([api.health(), api.metricsLive(), api.listWorkspaces()])
      .then(async ([h, m, ws]) => {
        if (!active) return;
        setHealth(h);
        setMetrics(m);
        setWorkspaces(ws);
        const firstWs = ws[0]?.id || '';
        setSelectedWsId((prev) => prev || firstWs);
        const projs = await api.listProjects(firstWs || undefined);
        if (!active) return;
        setProjects(projs);
        setError(null);
      })
      .catch((err) => {
        if (!active) return;
        setError(
          err instanceof Error
            ? `Connexion au runtime Rust impossible (${err.message}). Lancez .\\start-dev.ps1 ou MotionStudio.exe.`
            : 'Connexion au runtime Rust impossible.',
        );
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    return connectMetricsSocket(setMetrics, setWsConnected);
  }, []);

  useEffect(() => {
    if (!selectedWsId) return;
    api
      .listProjects(selectedWsId)
      .then(setProjects)
      .catch((err) => setError(err instanceof Error ? err.message : 'Échec du chargement des projets.'));
  }, [selectedWsId]);

  const handleSelectProject = async (proj: Project) => {
    setSelectedProject(proj);
    setSelectedVideo(null);
    setScenes([]);
    setRenders([]);
    try {
      const [entries, vids] = await Promise.all([
        api.projectHistory(proj.id),
        api.listVideos(proj.id),
      ]);
      setHistory(entries);
      setVideos(vids);
      if (vids[0]) {
        await handleSelectVideo(vids[0]);
      }
    } catch {
      setHistory([]);
      setVideos([]);
    }
  };

  const handleSelectVideo = async (vid: Video) => {
    setSelectedVideo(vid);
    try {
      const [sc, rd] = await Promise.all([api.listScenes(vid.id), api.listRenders(vid.id)]);
      setScenes(sc);
      setRenders(rd);
    } catch {
      setScenes([]);
      setRenders([]);
    }
  };

  const handleCreateWorkspace = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!wsName.trim()) return;
    try {
      const created = await api.createWorkspace(wsName.trim(), wsRoot.trim() || undefined);
      setWorkspaces((prev) => [created, ...prev]);
      setSelectedWsId(created.id);
      setWsName('');
      setWsRoot('');
      setWsModalOpen(false);
      setNotice(`Workspace « ${created.name} » créé.`);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Impossible de créer le workspace.');
    }
  };

  const handleDeleteWorkspace = async (ws: Workspace) => {
    try {
      await api.deleteWorkspace(ws.id);
      setWorkspaces((prev) => prev.filter((w) => w.id !== ws.id));
      if (selectedWsId === ws.id) {
        setSelectedWsId('');
        setProjects([]);
        setSelectedProject(null);
      }
      setNotice(`Workspace « ${ws.name} » supprimé.`);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Impossible de supprimer le workspace.');
    }
  };

  const handleCreateProject = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!projName.trim() || !selectedWsId) return;
    try {
      const created = await api.createProject(selectedWsId, projName.trim(), projDesc.trim() || undefined);
      setProjects((prev) => [created, ...prev]);
      setProjName('');
      setProjDesc('');
      setProjModalOpen(false);
      setNotice(`Projet « ${created.name} » créé.`);
      await handleSelectProject(created);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Impossible de créer le projet.');
    }
  };

  const handleDeleteProject = async (proj: Project) => {
    try {
      await api.deleteProject(proj.id);
      setProjects((prev) => prev.filter((p) => p.id !== proj.id));
      if (selectedProject?.id === proj.id) {
        setSelectedProject(null);
        setHistory([]);
        setVideos([]);
      }
      setNotice(`Projet « ${proj.name} » supprimé.`);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Impossible de supprimer le projet.');
    }
  };

  const handleCreateVideo = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!selectedProject || !videoTitle.trim()) return;
    try {
      const created = await api.createVideo(selectedProject.id, videoTitle.trim());
      setVideos((prev) => [created, ...prev]);
      setVideoTitle('');
      setVideoModalOpen(false);
      await handleSelectVideo(created);
      setNotice(`Vidéo « ${created.title} » créée.`);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Impossible de créer la vidéo.');
    }
  };

  const handleAddScene = async (templateId: string, label: string) => {
    if (!selectedVideo) return;
    try {
      const created = await api.createScene(selectedVideo.id, label, templateId, 60);
      setScenes((prev) => [...prev, created]);
      setNotice(`Scène « ${label} » ajoutée (60 frames).`);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Impossible d’ajouter la scène.');
    }
  };

  const handleLaunchRender = async () => {
    if (!selectedVideo) return;
    try {
      const job = await api.startRender(selectedVideo.id, renderProfile);
      setActiveJob(job);
      setNotice(`Rendu ${renderProfile} lancé (version immuable en cours).`);
      const poll = window.setInterval(async () => {
        try {
          const updated = await api.getJob(job.id);
          setActiveJob(updated);
          if (updated.status === 'completed' || updated.status === 'failed' || updated.status === 'cancelled') {
            window.clearInterval(poll);
            if (updated.status === 'completed') {
              const updatedRenders = await api.listRenders(selectedVideo.id);
              setRenders(updatedRenders);
              setNotice('Rendu MP4 terminé et archivé.');
            }
          }
        } catch {
          window.clearInterval(poll);
        }
      }, 600);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Impossible de lancer le rendu.');
    }
  };

  const handleSearchComponents = async () => {
    try {
      const items = await api.searchComponents(compQuery.trim() || undefined);
      setComponents(items);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Impossible de charger le registre.');
    }
  };

  const handleCompareProjects = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!compareA.trim() || !compareB.trim()) return;
    try {
      const res = await api.compareExternalProjects(compareA.trim(), compareB.trim());
      setCompareResults(res);
      setNotice(`${res.length} paire(s) de composants analysée(s).`);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Échec de la comparaison de projets.');
    }
  };

  const handleLoadMonitoring = async () => {
    try {
      const [hist, recs] = await Promise.all([api.metricsHistory(25), api.listRecommendations()]);
      setMetricHistory(hist);
      setRecommendations(recs);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Impossible de charger les métriques.');
    }
  };

  const navItems: { id: Section; label: string; icon: React.ReactNode }[] = [
    { id: 'studio', label: 'Studio & Projets', icon: <Layers className="h-4 w-4" aria-hidden="true" /> },
    { id: 'components', label: 'Composants', icon: <Blocks className="h-4 w-4" aria-hidden="true" /> },
    { id: 'monitoring', label: 'Monitoring', icon: <Activity className="h-4 w-4" aria-hidden="true" /> },
    { id: 'agents', label: 'Agents IA & MCP', icon: <Bot className="h-4 w-4" aria-hidden="true" /> },
  ];

  return (
    <div className="flex min-h-screen bg-[#090A0D] text-[#F3F4F6]">
      {/* Sidebar */}
      <aside className="flex w-60 shrink-0 flex-col border-r border-white/8 bg-[#111318]">
        <div className="flex h-14 items-center gap-2.5 border-b border-white/8 px-4">
          <div className="flex h-6 w-6 items-center justify-center rounded-[6px] border border-[#3B82F6] bg-[#090A0D]">
            <span className="h-2 w-2 rounded-full bg-[#10B981]" />
          </div>
          <span className="text-sm font-semibold tracking-tight">Motion Studio</span>
          <span className="ml-auto rounded-full border border-white/10 px-2 py-0.5 font-mono text-[10px] text-[#9CA3AF]">
            v{health?.version ?? '0.1.0'}
          </span>
        </div>

        <nav className="flex flex-1 flex-col gap-1 p-3" aria-label="Navigation principale">
          {navItems.map((item) => {
            const active = section === item.id;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => setSection(item.id)}
                className={`flex min-h-10 items-center gap-2.5 rounded-[6px] px-3 text-left text-sm transition-colors ${
                  active
                    ? 'border border-[#3B82F6]/40 bg-[#3B82F6]/12 text-[#F3F4F6]'
                    : 'border border-transparent text-[#9CA3AF] hover:bg-white/5 hover:text-[#F3F4F6]'
                }`}
              >
                {item.icon}
                <span>{item.label}</span>
              </button>
            );
          })}
        </nav>

        <div className="border-t border-white/8 p-3 text-xs text-[#9CA3AF]">
          <div className="flex items-center justify-between">
            <span>Runtime Rust</span>
            <span className="flex items-center gap-1.5 text-[#F3F4F6]">
              <span
                className={`h-2 w-2 rounded-full ${wsConnected ? 'bg-[#10B981]' : 'bg-[#6B7280]'}`}
              />
              {wsConnected ? 'Connecté' : 'Hors ligne'}
            </span>
          </div>
          <div className="mt-1 font-mono text-[11px] text-[#6B7280]">
            {health?.bind_addr ?? '127.0.0.1:4789'}
          </div>
        </div>
      </aside>

      {/* Main Content */}
      <div className="flex flex-1 flex-col">
        <header className="sticky top-0 z-10 flex h-14 items-center justify-between border-b border-white/8 bg-[#090A0D]/90 px-6 backdrop-blur-md">
          <div className="flex items-center gap-4">
            <h1 className="text-sm font-semibold text-[#F3F4F6]">
              {navItems.find((n) => n.id === section)?.label}
            </h1>
            {metrics && (
              <div className="hidden items-center gap-3 rounded-full border border-white/10 bg-[#111318] px-3 py-1 font-mono text-[11px] text-[#9CA3AF] tabular-nums md:flex">
                <span>CPU {metrics.cpu_global_pct.toFixed(1)}%</span>
                <span className="text-white/20">|</span>
                <span>RAM {metrics.ram_used_mb}/{metrics.ram_total_mb} Mo</span>
                <span className="text-white/20">|</span>
                <span className="text-[#10B981]">Studio {metrics.process_ram_mb} Mo</span>
                <span className="text-white/20">|</span>
                <span>API {metrics.avg_api_latency_ms.toFixed(1)} ms</span>
              </div>
            )}
          </div>
          <button
            type="button"
            onClick={() => void loadAll()}
            className="flex h-9 items-center gap-1.5 rounded-[6px] border border-white/16 bg-[#111318] px-3 text-xs text-[#F3F4F6] hover:bg-[#181B22]"
          >
            <RefreshCw className="h-3.5 w-3.5" aria-hidden="true" />
            Actualiser
          </button>
        </header>

        <main className="flex-1 space-y-6 p-6">
          {error && (
            <div
              role="alert"
              className="flex items-center justify-between rounded-[12px] border border-red-500/30 bg-red-500/10 px-4 py-3 text-sm text-red-200"
            >
              <span>{error}</span>
              <button type="button" onClick={() => setError(null)} aria-label="Fermer l'alerte">
                <X className="h-4 w-4" />
              </button>
            </div>
          )}

          {notice && (
            <div
              role="status"
              className="flex items-center justify-between rounded-[12px] border border-[#10B981]/30 bg-[#10B981]/10 px-4 py-2.5 text-xs text-[#D1FAE5]"
            >
              <span>{notice}</span>
              <button type="button" onClick={() => setNotice(null)} aria-label="Fermer la notification">
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          )}

          {section === 'agents' ? (
            <section className="max-w-3xl space-y-4 rounded-[12px] border border-white/8 bg-[#111318] p-5">
              <div className="flex items-center justify-between">
                <h2 className="text-sm font-semibold">Connexion des Agents IA (MCP stdio)</h2>
                <button
                  type="button"
                  onClick={() => {
                    const snippet = JSON.stringify(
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
                    void navigator.clipboard?.writeText(snippet);
                    setCopiedMcp(true);
                    window.setTimeout(() => setCopiedMcp(false), 2000);
                  }}
                  className="flex h-8 items-center gap-1.5 rounded-[6px] border border-white/16 bg-[#181B22] px-2.5 text-xs text-[#F3F4F6] hover:bg-white/10"
                >
                  {copiedMcp ? <Check className="h-3.5 w-3.5 text-[#10B981]" /> : <Copy className="h-3.5 w-3.5" />}
                  {copiedMcp ? 'Copié' : 'Copier JSON'}
                </button>
              </div>
              <p className="text-xs leading-relaxed text-[#9CA3AF]">
                Motion Studio expose 17 outils MCP compacts, des Resources à la demande et 12 Skills
                progressifs afin de piloter la production vidéo avec un minimum de tokens.
              </p>
              <pre className="overflow-x-auto rounded-[6px] border border-white/8 bg-[#1E1E1E] p-3 font-mono text-xs text-[#E5E7EB]">
{`{
  "mcpServers": {
    "motion-studio": {
      "command": "node",
      "args": ["--experimental-strip-types", "apps/mcp-server/src/index.ts"],
      "env": { "MOTION_STUDIO_API_URL": "http://127.0.0.1:4789" }
    }
  }
}`}
              </pre>
            </section>
          ) : section === 'components' ? (
            <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
              <section className="space-y-4 rounded-[12px] border border-white/8 bg-[#111318] p-5">
                <h2 className="text-sm font-semibold">Registre de Composants Partagés</h2>
                <div className="flex gap-2">
                  <input
                    value={compQuery}
                    onChange={(e) => setCompQuery(e.target.value)}
                    placeholder="Rechercher un composant (ex. button, hero)..."
                    className="h-9 flex-1 rounded-[6px] border border-white/16 bg-[#090A0D] px-3 text-xs text-[#F3F4F6]"
                  />
                  <button
                    type="button"
                    onClick={() => void handleSearchComponents()}
                    className="flex h-9 items-center gap-1.5 rounded-[6px] bg-[#3B82F6] px-3 text-xs font-medium text-white hover:bg-[#2563EB]"
                  >
                    <Search className="h-3.5 w-3.5" />
                    Rechercher
                  </button>
                </div>
                {components.length === 0 ? (
                  <p className="py-6 text-center text-xs text-[#9CA3AF]">
                    Aucun composant chargé. Lancez une recherche pour consulter le registre SQLite.
                  </p>
                ) : (
                  <ul className="space-y-2">
                    {components.map((c) => (
                      <li key={c.id} className="flex items-center justify-between rounded-[6px] border border-white/8 bg-[#181B22] px-3 py-2 text-xs">
                        <div>
                          <div className="font-medium text-[#F3F4F6]">{c.name}</div>
                          <div className="font-mono text-[11px] text-[#9CA3AF]">{c.category} · v{c.version}</div>
                        </div>
                        <span className="rounded-full bg-[#10B981]/15 px-2 py-0.5 font-mono text-[11px] text-[#10B981]">
                          {c.confidence_score}%
                        </span>
                      </li>
                    ))}
                  </ul>
                )}
              </section>

              <section className="space-y-4 rounded-[12px] border border-white/8 bg-[#111318] p-5">
                <h2 className="text-sm font-semibold">Comparer deux projets externes</h2>
                <form onSubmit={handleCompareProjects} className="space-y-2.5">
                  <input
                    value={compareA}
                    onChange={(e) => setCompareA(e.target.value)}
                    placeholder="Chemin Projet A (ex. D:/CODAGE/projet-a)"
                    className="h-9 w-full rounded-[6px] border border-white/16 bg-[#090A0D] px-3 font-mono text-xs text-[#F3F4F6]"
                  />
                  <input
                    value={compareB}
                    onChange={(e) => setCompareB(e.target.value)}
                    placeholder="Chemin Projet B (ex. D:/CODAGE/projet-b)"
                    className="h-9 w-full rounded-[6px] border border-white/16 bg-[#090A0D] px-3 font-mono text-xs text-[#F3F4F6]"
                  />
                  <button
                    type="submit"
                    className="h-9 w-full rounded-[6px] bg-[#3B82F6] text-xs font-medium text-white hover:bg-[#2563EB]"
                  >
                    Analyser la convergence
                  </button>
                </form>
                {compareResults.length > 0 && (
                  <ul className="space-y-2 pt-2">
                    {compareResults.slice(0, 6).map((r, i) => (
                      <li key={i} className="flex items-center justify-between rounded-[6px] border border-white/8 bg-[#181B22] px-3 py-2 text-xs">
                        <span>{r.component_a} ↔ {r.component_b}</span>
                        <span className="font-mono text-[#10B981]">{r.score}% ({r.decision})</span>
                      </li>
                    ))}
                  </ul>
                )}
              </section>
            </div>
          ) : section === 'monitoring' ? (
            <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
              <section className="space-y-3 rounded-[12px] border border-white/8 bg-[#111318] p-5">
                <div className="flex items-center justify-between">
                  <h2 className="text-sm font-semibold">Historique Ring Buffer (Temps réel)</h2>
                  <button
                    type="button"
                    onClick={() => void handleLoadMonitoring()}
                    className="h-8 rounded-[6px] border border-white/16 bg-[#181B22] px-2.5 text-xs text-[#F3F4F6] hover:bg-white/10"
                  >
                    Charger l&apos;historique
                  </button>
                </div>
                {metricHistory.length === 0 ? (
                  <p className="py-6 text-center text-xs text-[#9CA3AF]">
                    Cliquez sur « Charger l&apos;historique » pour inspecter les points collectés par Rust.
                  </p>
                ) : (
                  <div className="overflow-x-auto">
                    <table className="w-full text-left font-mono text-xs tabular-nums">
                      <thead className="border-b border-white/10 text-[#9CA3AF]">
                        <tr>
                          <th className="py-1.5">Heure</th>
                          <th className="py-1.5">CPU</th>
                          <th className="py-1.5">RAM</th>
                          <th className="py-1.5">Studio</th>
                          <th className="py-1.5">API</th>
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-white/5">
                        {metricHistory.slice(-10).reverse().map((pt, idx) => (
                          <tr key={idx}>
                            <td className="py-1.5 text-[#9CA3AF]">{new Date(pt.ts).toLocaleTimeString()}</td>
                            <td className="py-1.5">{pt.cpu_pct.toFixed(1)}%</td>
                            <td className="py-1.5">{pt.ram_mb} Mo</td>
                            <td className="py-1.5 text-[#10B981]">{pt.process_ram_mb} Mo</td>
                            <td className="py-1.5">{pt.api_latency_ms.toFixed(2)} ms</td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                )}
              </section>

              <section className="space-y-3 rounded-[12px] border border-white/8 bg-[#111318] p-5">
                <h2 className="text-sm font-semibold">Recommandations d&apos;Optimisation ({recommendations.length})</h2>
                {recommendations.length === 0 ? (
                  <p className="py-6 text-center text-xs text-[#9CA3AF]">
                    Aucune régression détectée pour le moment.
                  </p>
                ) : (
                  <ul className="space-y-2.5">
                    {recommendations.map((rec) => (
                      <li key={rec.id} className="rounded-[6px] border border-white/10 bg-[#181B22] p-3 text-xs">
                        <div className="font-medium text-[#F3F4F6]">{rec.problem}</div>
                        <div className="mt-1 text-[#9CA3AF]">{rec.proposed_solution}</div>
                        <div className="mt-1 font-mono text-[11px] text-[#10B981]">Gain estimé : {rec.estimated_gain}</div>
                      </li>
                    ))}
                  </ul>
                )}
              </section>
            </div>
          ) : (
            <div className="grid grid-cols-1 gap-6 lg:grid-cols-3">
              {/* Workspaces */}
              <motion.section
                initial={{ opacity: 0, y: 6 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.16 }}
                className="rounded-[12px] border border-white/8 bg-[#111318] p-4"
              >
                <div className="mb-3 flex items-center justify-between">
                  <div className="flex items-center gap-2">
                    <FolderKanban className="h-4 w-4 text-[#9CA3AF]" aria-hidden="true" />
                    <h2 className="text-sm font-semibold">Workspaces ({workspaces.length})</h2>
                  </div>
                  <button
                    type="button"
                    onClick={() => setWsModalOpen(true)}
                    className="flex h-8 items-center gap-1 rounded-[6px] bg-[#3B82F6] px-2.5 text-xs font-medium text-white hover:bg-[#2563EB]"
                  >
                    <Plus className="h-3.5 w-3.5" aria-hidden="true" />
                    Créer
                  </button>
                </div>
                {loading && workspaces.length === 0 ? (
                  <div role="status" className="space-y-2">
                    <div className="h-12 rounded-[6px] bg-[#262A34]" />
                    <div className="h-12 rounded-[6px] bg-[#262A34]" />
                  </div>
                ) : workspaces.length === 0 ? (
                  <p className="py-8 text-center text-xs text-[#9CA3AF]">
                    Aucun workspace pour le moment. Cliquez sur « Créer » pour organiser vos projets.
                  </p>
                ) : (
                  <ul className="space-y-2">
                    {workspaces.map((ws) => {
                      const selected = ws.id === selectedWsId;
                      return (
                        <li
                          key={ws.id}
                          className={`flex items-center justify-between rounded-[6px] border px-3 py-2 text-sm ${
                            selected
                              ? 'border-[#3B82F6]/50 bg-[#3B82F6]/10'
                              : 'border-white/8 bg-[#181B22]'
                          }`}
                        >
                          <button
                            type="button"
                            onClick={() => setSelectedWsId(ws.id)}
                            className="flex-1 text-left"
                          >
                            <div className="font-medium">{ws.name}</div>
                            <div className="font-mono text-[11px] text-[#9CA3AF]">{ws.slug}</div>
                          </button>
                          <button
                            type="button"
                            onClick={() => void handleDeleteWorkspace(ws)}
                            aria-label={`Supprimer le workspace ${ws.name}`}
                            className="rounded-[6px] p-1.5 text-[#9CA3AF] hover:bg-white/10 hover:text-red-400"
                          >
                            <Trash2 className="h-3.5 w-3.5" />
                          </button>
                        </li>
                      );
                    })}
                  </ul>
                )}
              </motion.section>

              {/* Projects */}
              <motion.section
                initial={{ opacity: 0, y: 6 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.16, delay: 0.03 }}
                className="rounded-[12px] border border-white/8 bg-[#111318] p-4"
              >
                <div className="mb-3 flex items-center justify-between">
                  <h2 className="text-sm font-semibold">Projets ({projects.length})</h2>
                  <button
                    type="button"
                    disabled={!selectedWsId}
                    onClick={() => setProjModalOpen(true)}
                    className="flex h-8 items-center gap-1 rounded-[6px] bg-[#3B82F6] px-2.5 text-xs font-medium text-white hover:bg-[#2563EB] disabled:opacity-40"
                  >
                    <Plus className="h-3.5 w-3.5" aria-hidden="true" />
                    Créer
                  </button>
                </div>
                {projects.length === 0 ? (
                  <p className="py-8 text-center text-xs text-[#9CA3AF]">
                    {selectedWsId
                      ? 'Aucun projet dans ce workspace.'
                      : 'Sélectionnez un workspace à gauche pour afficher ses projets.'}
                  </p>
                ) : (
                  <ul className="space-y-2">
                    {projects.map((proj) => {
                      const active = selectedProject?.id === proj.id;
                      return (
                        <li
                          key={proj.id}
                          className={`flex items-center justify-between rounded-[6px] border px-3 py-2 text-sm ${
                            active
                              ? 'border-[#3B82F6]/50 bg-[#3B82F6]/10'
                              : 'border-white/8 bg-[#181B22]'
                          }`}
                        >
                          <button
                            type="button"
                            onClick={() => void handleSelectProject(proj)}
                            className="flex-1 text-left"
                          >
                            <div className="font-medium">{proj.name}</div>
                            <div className="text-xs text-[#9CA3AF]">
                              {proj.description || 'Aucune description'}
                            </div>
                          </button>
                          <button
                            type="button"
                            onClick={() => void handleDeleteProject(proj)}
                            aria-label={`Supprimer le projet ${proj.name}`}
                            className="rounded-[6px] p-1.5 text-[#9CA3AF] hover:bg-white/10 hover:text-red-400"
                          >
                            <Trash2 className="h-3.5 w-3.5" />
                          </button>
                        </li>
                      );
                    })}
                  </ul>
                )}
              </motion.section>

              {/* Videos, Scenes & Renders */}
              <motion.section
                initial={{ opacity: 0, y: 6 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.16, delay: 0.06 }}
                className="rounded-[12px] border border-white/8 bg-[#111318] p-4"
              >
                <div className="mb-3 flex items-center justify-between">
                  <div className="flex items-center gap-2">
                    <Film className="h-4 w-4 text-[#9CA3AF]" aria-hidden="true" />
                    <h2 className="text-sm font-semibold">
                      Vidéos {selectedProject ? `— ${selectedProject.name}` : ''}
                    </h2>
                  </div>
                  <button
                    type="button"
                    disabled={!selectedProject}
                    onClick={() => setVideoModalOpen(true)}
                    className="flex h-8 items-center gap-1 rounded-[6px] bg-[#3B82F6] px-2.5 text-xs font-medium text-white hover:bg-[#2563EB] disabled:opacity-40"
                  >
                    <Plus className="h-3.5 w-3.5" aria-hidden="true" />
                    Vidéo
                  </button>
                </div>

                {!selectedProject ? (
                  <p className="py-8 text-center text-xs text-[#9CA3AF]">
                    Sélectionnez un projet pour gérer ses vidéos, scènes et rendus MP4.
                  </p>
                ) : (
                  <div className="space-y-4">
                    {videos.length === 0 ? (
                      <p className="py-4 text-center text-xs text-[#9CA3AF]">
                        Aucune vidéo. Créez votre première composition.
                      </p>
                    ) : (
                      <div className="flex flex-wrap gap-1.5">
                        {videos.map((v) => (
                          <button
                            key={v.id}
                            type="button"
                            onClick={() => void handleSelectVideo(v)}
                            className={`rounded-[6px] border px-2.5 py-1 text-xs ${
                              selectedVideo?.id === v.id
                                ? 'border-[#3B82F6] bg-[#3B82F6]/15 text-white'
                                : 'border-white/10 bg-[#181B22] text-[#9CA3AF]'
                            }`}
                          >
                            {v.title}
                          </button>
                        ))}
                      </div>
                    )}

                    {selectedVideo && (
                      <div className="space-y-3 border-t border-white/8 pt-3">
                        <div className="flex items-center justify-between text-xs text-[#9CA3AF]">
                          <span>Scènes ({scenes.length})</span>
                          <span className="font-mono">
                            {selectedVideo.width}×{selectedVideo.height} · {selectedVideo.fps} FPS
                          </span>
                        </div>
                        <div className="flex flex-wrap gap-1.5">
                          {SCENE_TEMPLATES.map((tpl) => (
                            <button
                              key={tpl.id}
                              type="button"
                              onClick={() => void handleAddScene(tpl.id, tpl.label)}
                              className="rounded-[6px] border border-white/10 bg-[#181B22] px-2 py-1 text-[11px] text-[#E5E7EB] hover:border-[#3B82F6]/50"
                            >
                              + {tpl.label}
                            </button>
                          ))}
                        </div>

                        <div className="flex items-center gap-2 pt-1">
                          <select
                            aria-label="Profil de rendu"
                            value={renderProfile}
                            onChange={(e) => setRenderProfile(e.target.value as RenderProfile)}
                            className="h-9 rounded-[6px] border border-white/16 bg-[#090A0D] px-2 text-xs text-[#F3F4F6]"
                          >
                            <option value="draft">Brouillon (0.5x)</option>
                            <option value="preview">Aperçu (0.75x)</option>
                            <option value="production">Production (1x)</option>
                            <option value="high_quality">Haute qualité</option>
                          </select>
                          <button
                            type="button"
                            onClick={() => void handleLaunchRender()}
                            className="flex h-9 flex-1 items-center justify-center gap-1.5 rounded-[6px] bg-[#10B981] px-3 text-xs font-medium text-[#090A0D] hover:bg-[#059669]"
                          >
                            <Play className="h-3.5 w-3.5" aria-hidden="true" />
                            Lancer le rendu MP4
                          </button>
                        </div>

                        {activeJob && (
                          <div className="rounded-[6px] border border-white/10 bg-[#181B22] p-2.5 text-xs tabular-nums">
                            <div className="flex justify-between">
                              <span>Job {activeJob.status}</span>
                              <span className="font-mono text-[#10B981]">{activeJob.progress_pct}%</span>
                            </div>
                          </div>
                        )}

                        {renders.length > 0 && (
                          <div className="space-y-1.5 pt-1">
                            <div className="text-xs text-[#9CA3AF]">Rendus immuables ({renders.length})</div>
                            {renders.slice(0, 4).map((r) => (
                              <div
                                key={r.id}
                                className="flex items-center justify-between rounded-[6px] border border-white/8 bg-[#181B22] px-2.5 py-1.5 font-mono text-[11px] tabular-nums"
                              >
                                <span className="text-[#10B981]">{r.profile}</span>
                                <span>{(r.size_bytes / 1024).toFixed(1)} Ko</span>
                                <span className="text-[#9CA3AF]">{r.duration_ms} ms</span>
                              </div>
                            ))}
                          </div>
                        )}
                      </div>
                    )}

                    {history.length > 0 && (
                      <div className="border-t border-white/8 pt-3">
                        <div className="mb-1.5 flex items-center gap-1.5 text-xs text-[#9CA3AF]">
                          <History className="h-3.5 w-3.5" aria-hidden="true" />
                          <span>Dernières actions ({history.length})</span>
                        </div>
                        <ul className="space-y-1">
                          {history.slice(0, 3).map((h) => (
                            <li key={h.id} className="flex justify-between text-[11px] text-[#9CA3AF]">
                              <span className="text-[#F3F4F6]">{h.action}</span>
                              <span className="font-mono">
                                {new Date(h.created_at).toLocaleTimeString()}
                              </span>
                            </li>
                          ))}
                        </ul>
                      </div>
                    )}
                  </div>
                )}
              </motion.section>
            </div>
          )}
        </main>
      </div>

      {wsModalOpen && (
        <Modal title="Créer un workspace" onClose={() => setWsModalOpen(false)}>
          <form onSubmit={handleCreateWorkspace} className="flex flex-col">
            <div className="space-y-3 p-4">
              <div>
                <label className="mb-1 block text-xs text-[#9CA3AF]" htmlFor="ws-name">
                  Nom du workspace
                </label>
                <input
                  id="ws-name"
                  required
                  value={wsName}
                  onChange={(e) => setWsName(e.target.value)}
                  className="h-10 w-full rounded-[6px] border border-white/16 bg-[#090A0D] px-3 text-sm text-[#F3F4F6]"
                  placeholder="ex. Studio Principal"
                />
              </div>
              <div>
                <label className="mb-1 block text-xs text-[#9CA3AF]" htmlFor="ws-root">
                  Dossier racine autorisé (optionnel)
                </label>
                <input
                  id="ws-root"
                  value={wsRoot}
                  onChange={(e) => setWsRoot(e.target.value)}
                  className="h-10 w-full rounded-[6px] border border-white/16 bg-[#090A0D] px-3 font-mono text-xs text-[#F3F4F6]"
                  placeholder="D:/CODAGE/mes-projets"
                />
              </div>
            </div>
            <div className="flex justify-end gap-2 border-t border-white/8 px-4 py-3">
              <button
                type="button"
                onClick={() => setWsModalOpen(false)}
                className="h-9 rounded-[6px] border border-white/16 px-3 text-xs text-[#F3F4F6]"
              >
                Annuler
              </button>
              <button
                type="submit"
                className="h-9 rounded-[6px] bg-[#3B82F6] px-3 text-xs font-medium text-white hover:bg-[#2563EB]"
              >
                Créer le workspace
              </button>
            </div>
          </form>
        </Modal>
      )}

      {projModalOpen && (
        <Modal title="Créer un projet" onClose={() => setProjModalOpen(false)}>
          <form onSubmit={handleCreateProject} className="flex flex-col">
            <div className="space-y-3 p-4">
              <div>
                <label className="mb-1 block text-xs text-[#9CA3AF]" htmlFor="proj-name">
                  Nom du projet
                </label>
                <input
                  id="proj-name"
                  required
                  value={projName}
                  onChange={(e) => setProjName(e.target.value)}
                  className="h-10 w-full rounded-[6px] border border-white/16 bg-[#090A0D] px-3 text-sm text-[#F3F4F6]"
                  placeholder="ex. Launch Film SaaS"
                />
              </div>
              <div>
                <label className="mb-1 block text-xs text-[#9CA3AF]" htmlFor="proj-desc">
                  Description (optionnelle)
                </label>
                <input
                  id="proj-desc"
                  value={projDesc}
                  onChange={(e) => setProjDesc(e.target.value)}
                  className="h-10 w-full rounded-[6px] border border-white/16 bg-[#090A0D] px-3 text-sm text-[#F3F4F6]"
                  placeholder="Vidéo de lancement produit"
                />
              </div>
            </div>
            <div className="flex justify-end gap-2 border-t border-white/8 px-4 py-3">
              <button
                type="button"
                onClick={() => setProjModalOpen(false)}
                className="h-9 rounded-[6px] border border-white/16 px-3 text-xs text-[#F3F4F6]"
              >
                Annuler
              </button>
              <button
                type="submit"
                className="h-9 rounded-[6px] bg-[#3B82F6] px-3 text-xs font-medium text-white hover:bg-[#2563EB]"
              >
                Créer le projet
              </button>
            </div>
          </form>
        </Modal>
      )}

      {videoModalOpen && (
        <Modal title="Nouvelle vidéo" onClose={() => setVideoModalOpen(false)}>
          <form onSubmit={handleCreateVideo} className="flex flex-col">
            <div className="space-y-3 p-4">
              <div>
                <label className="mb-1 block text-xs text-[#9CA3AF]" htmlFor="video-title">
                  Titre de la vidéo
                </label>
                <input
                  id="video-title"
                  required
                  value={videoTitle}
                  onChange={(e) => setVideoTitle(e.target.value)}
                  className="h-10 w-full rounded-[6px] border border-white/16 bg-[#090A0D] px-3 text-sm text-[#F3F4F6]"
                  placeholder="ex. Teaser Produit 30s"
                />
              </div>
            </div>
            <div className="flex justify-end gap-2 border-t border-white/8 px-4 py-3">
              <button
                type="button"
                onClick={() => setVideoModalOpen(false)}
                className="h-9 rounded-[6px] border border-white/16 px-3 text-xs text-[#F3F4F6]"
              >
                Annuler
              </button>
              <button
                type="submit"
                className="h-9 rounded-[6px] bg-[#3B82F6] px-3 text-xs font-medium text-white hover:bg-[#2563EB]"
              >
                Créer la vidéo
              </button>
            </div>
          </form>
        </Modal>
      )}
    </div>
  );
}

function Modal({
  title,
  onClose,
  children,
}: {
  title: string;
  onClose: () => void;
  children: React.ReactNode;
}) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs"
      role="dialog"
      aria-modal="true"
    >
      <div className="w-full max-w-md rounded-[12px] border border-white/16 bg-[#111318] shadow-2xl">
        <div className="flex items-center justify-between border-b border-white/8 px-4 py-3">
          <h3 className="text-sm font-semibold">{title}</h3>
          <button
            type="button"
            onClick={onClose}
            aria-label="Fermer la fenêtre"
            className="rounded-[6px] p-1 text-[#9CA3AF] hover:bg-white/10"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
        {children}
      </div>
    </div>
  );
}
