import React, { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { ArrowLeft, Key, Trash2 } from 'lucide-react';
import { apiFetch } from '../api';
import { ApiKeyItem } from '../types';

export const SettingsPage: React.FC = () => {
  const [apiKeys, setApiKeys] = useState<ApiKeyItem[]>([]);
  const [name, setName] = useState('');
  const [createdKey, setCreatedKey] = useState('');

  const load = async () => {
    const res = await apiFetch<{ apiKeys: ApiKeyItem[] }>('/api/api-keys');
    setApiKeys(res.apiKeys);
  };

  useEffect(() => {
    load();
  }, []);

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 p-6">
      <div className="max-w-2xl mx-auto space-y-6">
        <div className="flex items-center justify-between">
          <Link to="/" className="flex items-center gap-1.5 text-sm text-slate-400 hover:text-white">
            <ArrowLeft className="h-4 w-4" /> Back
          </Link>
          <h1 className="text-xl font-bold text-white">Settings</h1>
        </div>

        <section className="rounded-2xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
          <div className="flex items-center gap-2 text-base font-semibold text-white">
            <Key className="h-5 w-5 text-sky-400" /> API Keys
          </div>
          {createdKey && (
            <div className="rounded-lg border border-sky-500/40 bg-sky-500/10 p-3 text-xs text-sky-300">
              <div className="font-semibold mb-1">Copy your API key (shown once):</div>
              <code className="break-all">{createdKey}</code>
            </div>
          )}
          <form
            onSubmit={async (e) => {
              e.preventDefault();
              const res = await apiFetch<{ key: string }>('/api/api-keys', {
                method: 'POST',
                body: JSON.stringify({ name }),
              });
              setCreatedKey(res.key);
              setName('');
              load();
            }}
            className="flex gap-2"
          >
            <input
              type="text"
              required
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="API key name..."
              className="flex-1 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
            />
            <button
              type="submit"
              className="rounded-lg bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950"
            >
              Generate
            </button>
          </form>
          <div className="divide-y divide-slate-800">
            {apiKeys.map((k) => (
              <div key={k.api_key_id} className="py-2.5 flex items-center justify-between text-xs">
                <div>
                  <span className="font-medium text-white">{k.name}</span>
                  <span className="ml-2 text-slate-400">{k.key_prefix}•••</span>
                </div>
                <button
                  onClick={async () => {
                    await apiFetch(`/api/api-keys/${k.api_key_id}`, { method: 'DELETE' });
                    load();
                  }}
                  className="text-rose-400 p-1"
                >
                  <Trash2 className="h-4 w-4" />
                </button>
              </div>
            ))}
          </div>
        </section>
      </div>
    </div>
  );
};
