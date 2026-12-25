import { useCallback, useEffect, useState } from 'react';
import { motion } from 'motion/react';
import {
  Activity,
  Cpu,
  FolderKanban,
  HardDrive,
  History,
  Layers,
  Plus,
  RefreshCw,
  Trash2,
  X,
} from 'lucide-react';
import {
  api,
  connectMetricsSocket,
  type HealthResponse,
  type LiveMetricsSnapshot,
  type Project,
  type ProjectHistoryEntry,
  type Workspace,
} from './lib/api';

type Section = 'overview' | 'workspaces' | 'projects' | 'monitoring';

export default function App() {
  const [section, setSection] = useState<Section>('overview');
  const [health, setHealth] = useState<HealthResponse | null>(null);
  const [metrics, setMetrics] = useState<LiveMetricsSnapshot | null>(null);
  const [wsConnected, setWsConnected] = useState(false);

  const [workspaces, setWorkspaces] = useState<Workspace[]>([]);
  const [selectedWsId, setSelectedWsId] = useState<string>('');
  const [projects, setProjects] = useState<Project[]>([]);
  const [selectedProject, setSelectedProject] = useState<Project | null>(null);
  const [history, setHistory] = useState<ProjectHistoryEntry[]>([]);

  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const [wsModalOpen, setWsModalOpen] = useState(false);
  const [wsName, setWsName] = useState('');
  const [wsRoot, setWsRoot] = useState('');

  const [projModalOpen, setProjModalOpen] = useState(false);
  const [projName, setProjName] = useState('');
  const [projDesc, setProjDesc] = useState('');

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
      setError(err instanceof Error ? err.message : 'Erreur de connexion au runtime Rust');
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
        setError(err instanceof Error ? err.message : 'Erreur de connexion au runtime Rust');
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
      .catch((err) => setError(err instanceof Error ? err.message : 'Erreur chargement projets'));
  }, [selectedWsId]);

  const handleSelectProject = async (proj: Project) => {
    setSelectedProject(proj);
    try {
      const entries = await api.projectHistory(proj.id);
      setHistory(entries);
    } catch {
      setHistory([]);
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
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erreur création workspace');
    }
  };

  const handleDeleteWorkspace = async (id: string) => {
    try {
      await api.deleteWorkspace(id);
      setWorkspaces((prev) => prev.filter((w) => w.id !== id));
      if (selectedWsId === id) {
        setSelectedWsId('');
        setProjects([]);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erreur suppression workspace');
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
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erreur création projet');
    }
  };

  const handleDeleteProject = async (id: string) => {
    try {
      await api.deleteProject(id);
      setProjects((prev) => prev.filter((p) => p.id !== id));
      if (selectedProject?.id === id) {
        setSelectedProject(null);
        setHistory([]);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erreur suppression projet');
    }
  };

  const navItems: { id: Section; label: string; icon: React.ReactNode }[] = [
    { id: 'overview', label: 'Vue globale', icon: <Layers className="h-4 w-4" aria-hidden="true" /> },
    { id: 'workspaces', label: 'Workspaces', icon: <FolderKanban className="h-4 w-4" aria-hidden="true" /> },
    { id: 'projects', label: 'Projets', icon: <HardDrive className="h-4 w-4" aria-hidden="true" /> },
    { id: 'monitoring', label: 'Monitoring', icon: <Activity className="h-4 w-4" aria-hidden="true" /> },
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
          <span className="ml-auto rounded-full border border-white/10 px-2 py-0.5 text-[10px] text-[#9CA3AF]">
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
              {wsConnected ? 'Live' : 'Hors ligne'}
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
          <h1 className="text-sm font-medium text-[#F3F4F6]">
            {navItems.find((n) => n.id === section)?.label}
          </h1>
          <div className="flex items-center gap-3">
            {metrics && (
              <div className="hidden items-center gap-4 rounded-full border border-white/10 bg-[#111318] px-3 py-1 font-mono text-xs text-[#9CA3AF] sm:flex">
                <span>CPU {metrics.cpu_global_pct.toFixed(1)}%</span>
                <span>RAM {metrics.ram_used_mb}/{metrics.ram_total_mb} Mo</span>
                <span className="text-[#10B981]">Studio {metrics.process_ram_mb} Mo</span>
              </div>
            )}
            <button
              type="button"
              onClick={() => void loadAll()}
              className="flex h-9 items-center gap-1.5 rounded-[6px] border border-white/16 bg-[#111318] px-3 text-xs text-[#F3F4F6] hover:bg-[#181B22]"
            >
              <RefreshCw className="h-3.5 w-3.5" aria-hidden="true" />
              Actualiser
            </button>
          </div>
        </header>

        <main className="flex-1 p-6">
          {error && (
            <div
              role="alert"
              className="mb-4 flex items-center justify-between rounded-[12px] border border-red-500/30 bg-red-500/10 px-4 py-3 text-sm text-red-200"
            >
              <span>{error}</span>
              <button type="button" onClick={() => setError(null)} aria-label="Fermer l'alerte">
                <X className="h-4 w-4" />
              </button>
            </div>
          )}

          {/* Metrics Strip */}
          <section className="mb-6 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
            {loading && !metrics ? (
              Array.from({ length: 4 }).map((_, i) => (
                <div
                  key={i}
                  role="status"
                  className="h-24 rounded-[12px] border border-white/8 bg-[#111318] p-4"
                >
                  <div className="h-3 w-24 rounded bg-[#262A34]" />
                  <div className="mt-4 h-6 w-16 rounded bg-[#262A34]" />
                </div>
              ))
            ) : (
              <>
                <MetricCard
                  label="CPU Système"
                  value={`${(metrics?.cpu_global_pct ?? 0).toFixed(1)} %`}
                  sub={`${metrics?.active_processes ?? 0} processus actifs`}
                  icon={<Cpu className="h-4 w-4" aria-hidden="true" />}
                />
                <MetricCard
                  label="RAM Système"
                  value={`${metrics?.ram_used_mb ?? 0} Mo`}
                  sub={`sur ${metrics?.ram_total_mb ?? 0} Mo (${metrics?.ram_available_mb ?? 0} Mo libres)`}
                  icon={<HardDrive className="h-4 w-4" aria-hidden="true" />}
                />
                <MetricCard
                  label="MotionStudio.exe"
                  value={`${metrics?.process_ram_mb ?? 0} Mo`}
                  sub={`Uptime ${metrics?.uptime_secs ?? 0}s`}
                  accent="green"
                  icon={<Activity className="h-4 w-4" aria-hidden="true" />}
                />
                <MetricCard
                  label="API Locale"
                  value={`${metrics?.api_requests ?? 0} req`}
                  sub={`Latence moy. ${(metrics?.avg_api_latency_ms ?? 0).toFixed(2)} ms`}
                  icon={<Layers className="h-4 w-4" aria-hidden="true" />}
                />
              </>
            )}
          </section>

          {/* Workspaces & Projects Grid */}
          <div className="grid grid-cols-1 gap-6 lg:grid-cols-3">
            {/* Workspaces Column */}
            <motion.section
              initial={{ opacity: 0, y: 6 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.18 }}
              className="rounded-[12px] border border-white/8 bg-[#111318] p-4"
            >
              <div className="mb-3 flex items-center justify-between">
                <h2 className="text-sm font-semibold">Workspaces ({workspaces.length})</h2>
                <button
                  type="button"
                  onClick={() => setWsModalOpen(true)}
                  className="flex h-8 items-center gap-1 rounded-[6px] bg-[#3B82F6] px-2.5 text-xs font-medium text-white hover:bg-[#2563EB]"
                >
                  <Plus className="h-3.5 w-3.5" aria-hidden="true" />
                  Nouveau
                </button>
              </div>
              {workspaces.length === 0 ? (
                <p className="py-8 text-center text-xs text-[#9CA3AF]">
                  Aucun workspace. Créez-en un pour démarrer.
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
                          onClick={() => void handleDeleteWorkspace(ws.id)}
                          aria-label={`Supprimer ${ws.name}`}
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

            {/* Projects Column */}
            <motion.section
              initial={{ opacity: 0, y: 6 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.18, delay: 0.04 }}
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
                  Nouveau
                </button>
              </div>
              {projects.length === 0 ? (
                <p className="py-8 text-center text-xs text-[#9CA3AF]">
                  {selectedWsId
                    ? 'Aucun projet dans ce workspace.'
                    : 'Sélectionnez ou créez un workspace.'}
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
                            {proj.description || 'Sans description'}
                          </div>
                        </button>
                        <button
                          type="button"
                          onClick={() => void handleDeleteProject(proj.id)}
                          aria-label={`Supprimer ${proj.name}`}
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

            {/* History / Inspector Column */}
            <motion.section
              initial={{ opacity: 0, y: 6 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.18, delay: 0.08 }}
              className="rounded-[12px] border border-white/8 bg-[#111318] p-4"
            >
              <div className="mb-3 flex items-center gap-2">
                <History className="h-4 w-4" aria-hidden="true" />
                <h2 className="text-sm font-semibold">
                  Historique {selectedProject ? `— ${selectedProject.name}` : ''}
                </h2>
              </div>
              {!selectedProject ? (
                <p className="py-8 text-center text-xs text-[#9CA3AF]">
                  Sélectionnez un projet pour inspecter son historique SQLite.
                </p>
              ) : history.length === 0 ? (
                <p className="py-8 text-center text-xs text-[#9CA3AF]">Aucun événement enregistré.</p>
              ) : (
                <ul className="space-y-2">
                  {history.map((h) => (
                    <li
                      key={h.id}
                      className="rounded-[6px] border border-white/8 bg-[#181B22] p-2.5 text-xs"
                    >
                      <div className="flex items-center justify-between">
                        <span className="font-medium text-[#10B981]">{h.action}</span>
                        <span className="font-mono text-[10px] text-[#9CA3AF]">
                          {new Date(h.created_at).toLocaleTimeString()}
                        </span>
                      </div>
                      <div className="mt-1 font-mono text-[11px] text-[#9CA3AF]">{h.diff_json}</div>
                    </li>
                  ))}
                </ul>
              )}
            </motion.section>
          </div>
        </main>
      </div>

      {/* Modal Create Workspace */}
      {wsModalOpen && (
        <Modal title="Nouveau Workspace" onClose={() => setWsModalOpen(false)}>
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
                  Dossier racine (optionnel)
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
                Créer
              </button>
            </div>
          </form>
        </Modal>
      )}

      {/* Modal Create Project */}
      {projModalOpen && (
        <Modal title="Nouveau Projet" onClose={() => setProjModalOpen(false)}>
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
                  Description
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
                Créer
              </button>
            </div>
          </form>
        </Modal>
      )}
    </div>
  );
}

function MetricCard({
  label,
  value,
  sub,
  icon,
  accent,
}: {
  label: string;
  value: string;
  sub: string;
  icon: React.ReactNode;
  accent?: 'green';
}) {
  return (
    <div className="rounded-[12px] border border-white/8 bg-[#111318] p-4">
      <div className="flex items-center justify-between text-xs text-[#9CA3AF]">
        <span>{label}</span>
        {icon}
      </div>
      <div
        className={`mt-2 font-mono text-2xl font-semibold ${
          accent === 'green' ? 'text-[#10B981]' : 'text-[#F3F4F6]'
        }`}
      >
        {value}
      </div>
      <div className="mt-1 text-xs text-[#9CA3AF]">{sub}</div>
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
            aria-label="Fermer"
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
