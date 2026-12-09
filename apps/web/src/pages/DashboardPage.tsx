import React, { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { BarChart2, Code2, Globe, LogOut, Plus, Settings, Trash2 } from 'lucide-react';
import { apiFetch, clearToken } from '../api';
import { Website } from '../types';

interface Props {
  onLogout: () => void;
}

export const DashboardPage: React.FC<Props> = ({ onLogout }) => {
  const [websites, setWebsites] = useState<Website[]>([]);
  const [name, setName] = useState('');
  const [domain, setDomain] = useState('');
  const [snippetSite, setSnippetSite] = useState<Website | null>(null);

  const load = async () => {
    const res = await apiFetch<{ websites: Website[] }>('/api/websites');
    setWebsites(res.websites);
  };

  useEffect(() => {
    load();
  }, []);

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim() || !domain.trim()) return;
    await apiFetch('/api/websites', {
      method: 'POST',
      body: JSON.stringify({ name: name.trim(), domain: domain.trim() }),
    });
    setName('');
    setDomain('');
    load();
  };

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 flex flex-col">
      <header className="h-14 border-b border-slate-800 bg-slate-900/80 px-5 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-sky-500/15 text-sky-400">
            <BarChart2 className="h-5 w-5" />
          </div>
          <span className="font-bold text-lg text-white">Prism</span>
        </div>
        <div className="flex items-center gap-2">
          <Link
            to="/settings"
            className="flex items-center gap-1.5 rounded-lg border border-slate-800 bg-slate-950 px-3 py-1.5 text-xs font-medium text-slate-300 hover:text-white"
          >
            <Settings className="h-3.5 w-3.5" /> Settings
          </Link>
          <button
            onClick={() => {
              clearToken();
              onLogout();
            }}
            className="rounded-lg border border-slate-800 bg-slate-950 p-1.5 text-slate-400 hover:text-rose-400"
            title="Logout"
          >
            <LogOut className="h-4 w-4" />
          </button>
        </div>
      </header>

      <main className="max-w-5xl w-full mx-auto p-6 space-y-6">
        <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
          <div>
            <h1 className="text-2xl font-bold text-white">Websites</h1>
            <p className="text-sm text-slate-400">
              Privacy-first, cookie-free web analytics powered by Rust & PostgreSQL.
            </p>
          </div>
          <form onSubmit={handleAdd} className="flex flex-wrap gap-2">
            <input
              type="text"
              required
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Website name"
              className="rounded-xl border border-slate-700 bg-slate-900 px-3 py-2 text-sm text-white"
            />
            <input
              type="text"
              required
              value={domain}
              onChange={(e) => setDomain(e.target.value)}
              placeholder="example.com"
              className="rounded-xl border border-slate-700 bg-slate-900 px-3 py-2 text-sm text-white"
            />
            <button
              type="submit"
              className="flex items-center gap-1.5 rounded-xl bg-sky-500 px-4 py-2 text-sm font-semibold text-slate-950 hover:bg-sky-400"
            >
              <Plus className="h-4 w-4" /> Add Website
            </button>
          </form>
        </div>

        {snippetSite && (
          <div className="rounded-2xl border border-sky-500/40 bg-sky-500/10 p-5 space-y-2">
            <div className="flex items-center justify-between">
              <span className="text-sm font-semibold text-sky-300">
                Tracking Script for {snippetSite.name}
              </span>
              <button
                onClick={() => setSnippetSite(null)}
                className="text-xs text-slate-400 hover:text-white"
              >
                Close
              </button>
            </div>
            <pre className="rounded-xl bg-slate-950 border border-slate-800 p-3 text-xs text-sky-200 overflow-x-auto">
              {`<script defer src="${window.location.origin}/script.js" data-website-id="${snippetSite.website_id}"></script>`}
            </pre>
          </div>
        )}

        {websites.length === 0 ? (
          <div className="rounded-2xl border border-slate-800 bg-slate-900/50 p-12 text-center text-slate-400 text-sm">
            No websites yet. Add your first website above to start tracking!
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            {websites.map((w) => (
              <div
                key={w.website_id}
                className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5 flex flex-col justify-between gap-4 hover:border-slate-700"
              >
                <div className="flex items-center gap-3">
                  <div className="h-9 w-9 rounded-lg bg-slate-800 flex items-center justify-center text-sky-400">
                    <Globe className="h-5 w-5" />
                  </div>
                  <div>
                    <h2 className="font-semibold text-white text-base">{w.name}</h2>
                    <p className="text-xs text-slate-400">{w.domain}</p>
                  </div>
                </div>

                <div className="flex items-center gap-2 pt-3 border-t border-slate-800/80">
                  <Link
                    to={`/websites/${w.website_id}`}
                    className="rounded-lg bg-sky-500/15 border border-sky-500/30 px-3 py-1.5 text-xs font-semibold text-sky-300 hover:bg-sky-500/25"
                  >
                    View Analytics →
                  </Link>
                  <button
                    onClick={() => setSnippetSite(w)}
                    className="flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-slate-200 hover:bg-slate-800"
                  >
                    <Code2 className="h-3.5 w-3.5" /> Tracking Code
                  </button>
                  <button
                    onClick={async () => {
                      if (!confirm(`Delete website "${w.name}"?`)) return;
                      await apiFetch(`/api/websites/${w.website_id}`, { method: 'DELETE' });
                      load();
                    }}
                    className="ml-auto rounded-lg p-1.5 text-rose-400 hover:bg-rose-500/10"
                  >
                    <Trash2 className="h-4 w-4" />
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </main>
    </div>
  );
};
