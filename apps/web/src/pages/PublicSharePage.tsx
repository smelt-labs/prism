import React, { useEffect, useState } from 'react';
import { useParams } from 'react-router-dom';
import { BarChart2 } from 'lucide-react';
import { apiFetch } from '../api';
import { MetricPoint, StatsSummary } from '../types';

export const PublicSharePage: React.FC = () => {
  const { slug } = useParams<{ slug: string }>();
  const [data, setData] = useState<{
    website: { name: string; domain: string };
    stats: StatsSummary;
    paths: MetricPoint[];
    referrers: MetricPoint[];
    countries: MetricPoint[];
  } | null>(null);
  const [error, setError] = useState('');

  useEffect(() => {
    if (!slug) return;
    apiFetch(`/api/share/${slug}`)
      .then(setData)
      .catch((e) => setError(e.message));
  }, [slug]);

  if (error) {
    return (
      <div className="min-h-screen bg-slate-950 flex items-center justify-center text-rose-400">
        {error}
      </div>
    );
  }
  if (!data) {
    return (
      <div className="min-h-screen bg-slate-950 flex items-center justify-center text-slate-400">
        Loading shared analytics...
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 p-6">
      <div className="max-w-4xl mx-auto space-y-6">
        <div className="flex items-center gap-3">
          <div className="h-10 w-10 rounded-xl bg-sky-500/15 text-sky-400 flex items-center justify-center">
            <BarChart2 className="h-6 w-6" />
          </div>
          <div>
            <h1 className="text-xl font-bold text-white">{data.website.name}</h1>
            <p className="text-xs text-slate-400">{data.website.domain} · Public Analytics</p>
          </div>
        </div>

        <div className="grid grid-cols-3 gap-4">
          <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
            <div className="text-xs text-slate-400">Views</div>
            <div className="mt-1 text-2xl font-bold text-white">{data.stats.pageviews}</div>
          </div>
          <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
            <div className="text-xs text-slate-400">Visits</div>
            <div className="mt-1 text-2xl font-bold text-white">{data.stats.visits}</div>
          </div>
          <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
            <div className="text-xs text-slate-400">Visitors</div>
            <div className="mt-1 text-2xl font-bold text-sky-400">{data.stats.visitors}</div>
          </div>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          {[
            ['Top Pages', data.paths],
            ['Referrers', data.referrers],
            ['Countries', data.countries],
          ].map(([title, list]: any) => (
            <div key={title} className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5 space-y-2">
              <h2 className="text-xs font-semibold uppercase text-slate-400">{title}</h2>
              {list.map((m: MetricPoint) => (
                <div key={m.x} className="flex justify-between text-xs py-1">
                  <span className="text-slate-200 truncate">{m.x}</span>
                  <span className="font-semibold text-white">{m.y}</span>
                </div>
              ))}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};
