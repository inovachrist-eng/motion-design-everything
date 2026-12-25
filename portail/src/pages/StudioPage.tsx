import { useEffect, useState } from 'react';
import { Play, Plus } from 'lucide-react';
import { api, type Project, type RenderArtifact, type Video, type Workspace } from '../lib/api';

export function StudioPage() {
  const [workspaces, setWorkspaces] = useState<Workspace[]>([]);
  const [wsId, setWsId] = useState('');
  const [projects, setProjects] = useState<Project[]>([]);
  const [projId, setProjId] = useState('');
  const [videos, setVideos] = useState<Video[]>([]);
  const [videoId, setVideoId] = useState('');
  const [renders, setRenders] = useState<RenderArtifact[]>([]);
  const [newTitle, setNewTitle] = useState('');
  const [status, setStatus] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    api
      .listWorkspaces()
      .then((ws) => {
        if (!active) return;
        setWorkspaces(ws);
        if (ws[0]) setWsId(ws[0].id);
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    if (!wsId) return;
    api
      .listProjects(wsId)
      .then((p) => {
        setProjects(p);
        if (p[0]) setProjId(p[0].id);
      })
      .catch(() => {});
  }, [wsId]);

  useEffect(() => {
    if (!projId) return;
    api
      .listVideos(projId)
      .then((v) => {
        setVideos(v);
        if (v[0]) setVideoId(v[0].id);
      })
      .catch(() => {});
  }, [projId]);

  useEffect(() => {
    if (!videoId) return;
    api
      .listRenders(videoId)
      .then(setRenders)
      .catch(() => {});
  }, [videoId]);

  const handleCreateVideo = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!projId || !newTitle.trim()) return;
    const created = await api.createVideo(projId, newTitle.trim(), 1080, 1920);
    setVideos((prev) => [created, ...prev]);
    setVideoId(created.id);
    setNewTitle('');
    setStatus(`Vidéo 9:16 « ${created.title} » créée.`);
  };

  const handleRender = async () => {
    if (!videoId) return;
    const job = await api.startRender(videoId, 'production');
    setStatus(`Rendu lancé (job ${job.id.slice(0, 8)}…).`);
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold text-white">Atelier Vidéo</h1>
          <p className="mt-1 text-xs text-[#9CA3AF]">
            Sélectionnez un projet, créez une composition 9:16 ou 16:9 et lancez un rendu immuable.
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <select
            aria-label="Workspace"
            value={wsId}
            onChange={(e) => setWsId(e.target.value)}
            className="h-9 rounded-[6px] border border-white/16 bg-[#0E1016] px-3 text-xs text-white"
          >
            {workspaces.map((w) => (
              <option key={w.id} value={w.id}>{w.name}</option>
            ))}
          </select>
          <select
            aria-label="Projet"
            value={projId}
            onChange={(e) => setProjId(e.target.value)}
            className="h-9 rounded-[6px] border border-white/16 bg-[#0E1016] px-3 text-xs text-white"
          >
            {projects.map((p) => (
              <option key={p.id} value={p.id}>{p.name}</option>
            ))}
          </select>
        </div>
      </div>

      {status && (
        <div className="rounded-[12px] border border-[#10B981]/30 bg-[#10B981]/10 px-4 py-2.5 text-xs text-[#D1FAE5]">
          {status}
        </div>
      )}

      <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <section className="space-y-4 rounded-[12px] border border-white/8 bg-[#0E1016] p-5">
          <h2 className="text-sm font-semibold">Compositions ({videos.length})</h2>
          <form onSubmit={handleCreateVideo} className="flex gap-2">
            <input
              value={newTitle}
              onChange={(e) => setNewTitle(e.target.value)}
              placeholder="Nouvelle vidéo TikTok 9:16..."
              className="h-9 flex-1 rounded-[6px] border border-white/16 bg-[#06070A] px-3 text-xs text-white"
            />
            <button
              type="submit"
              disabled={!projId}
              className="flex h-9 items-center gap-1.5 rounded-[6px] bg-[#3B82F6] px-3 text-xs font-medium text-white hover:bg-[#2563EB] disabled:opacity-40"
            >
              <Plus className="h-3.5 w-3.5" />
              Créer
            </button>
          </form>
          <ul className="space-y-2">
            {videos.map((v) => (
              <li key={v.id}>
                <button
                  type="button"
                  onClick={() => setVideoId(v.id)}
                  className={`flex w-full items-center justify-between rounded-[6px] border px-3 py-2 text-left text-xs ${
                    videoId === v.id
                      ? 'border-[#3B82F6]/60 bg-[#3B82F6]/12 text-white'
                      : 'border-white/8 bg-[#151821] text-[#9CA3AF]'
                  }`}
                >
                  <span className="font-medium text-white">{v.title}</span>
                  <span className="font-mono">{v.width}×{v.height} · {v.fps} FPS</span>
                </button>
              </li>
            ))}
          </ul>
        </section>

        <section className="space-y-4 rounded-[12px] border border-white/8 bg-[#0E1016] p-5">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold">Rendus MP4 Immuables ({renders.length})</h2>
            <button
              type="button"
              disabled={!videoId}
              onClick={() => void handleRender()}
              className="flex h-8 items-center gap-1.5 rounded-[6px] bg-[#10B981] px-3 text-xs font-medium text-[#06070A] hover:bg-[#059669] disabled:opacity-40"
            >
              <Play className="h-3.5 w-3.5" />
              Rendre MP4
            </button>
          </div>
          {renders.length === 0 ? (
            <p className="py-6 text-center text-xs text-[#9CA3AF]">
              Aucun rendu encore généré pour cette vidéo.
            </p>
          ) : (
            <ul className="space-y-2">
              {renders.map((r) => (
                <li
                  key={r.id}
                  className="flex items-center justify-between rounded-[6px] border border-white/8 bg-[#151821] px-3 py-2 font-mono text-xs tabular-nums"
                >
                  <span className="text-[#10B981]">{r.profile}</span>
                  <span>{(r.size_bytes / 1024).toFixed(1)} Ko</span>
                  <span className="text-[#9CA3AF]">{r.duration_ms} ms</span>
                </li>
              ))}
            </ul>
          )}
        </section>
      </div>
    </div>
  );
}
