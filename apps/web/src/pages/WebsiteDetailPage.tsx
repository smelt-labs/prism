import React, { useEffect, useState } from 'react';
import { Link, useParams } from 'react-router-dom';
import { ArrowLeft, Share2 } from 'lucide-react';
import { apiFetch, connectWs } from '../api';
import { MetricPoint, ShareItem, StatsSummary, Website } from '../types';

export const WebsiteDetailPage: React.FC = () => {
  const { id } = useParams<{ id: string }>();
  const [website, setWebsite] = useState<Website | null>(null);
  const [range, setRange] = useState<'24h' | '7d' | '30d'>('7d');
  const [tab, setTab] = useState<'overview' | 'realtime' | 'funnels' | 'retention'>('overview');
  const [active, setActive] = useState(0);
  const [stats, setStats] = useState<StatsSummary | null>(null);
  const [pageviews, setPageviews] = useState<MetricPoint[]>([]);
  const [paths, setPaths] = useState<MetricPoint[]>([]);
  const [referrers, setReferrers] = useState<MetricPoint[]>([]);
  const [browsers, setBrowsers] = useState<MetricPoint[]>([]);
  const [osList, setOsList] = useState<MetricPoint[]>([]);
  const [devices, setDevices] = useState<MetricPoint[]>([]);
  const [countries, setCountries] = useState<MetricPoint[]>([]);
  const [events, setEvents] = useState<MetricPoint[]>([]);
  const [realtimeEvents, setRealtimeEvents] = useState<any[]>([]);
  const [funnels, setFunnels] = useState<any[]>([]);
  const [funnelName, setFunnelName] = useState('');
  const [funnelPaths, setFunnelPaths] = useState('/, /pricing');
  const [selectedFunnelStats, setSelectedFunnelStats] = useState<any[]>([]);
  const [retention, setRetention] = useState<any[]>([]);
  const [shareSlug, setShareSlug] = useState<string | null>(null);

  const load = async () => {
    if (!id) return;
    const now = Date.now();
    const ms =
      range === '24h' ? 86400_000 : range === '7d' ? 7 * 86400_000 : 30 * 86400_000;
    const startAt = now - ms;
    const unit = range === '24h' ? 'hour' : 'day';
    const qs = `startAt=${startAt}&endAt=${now}&unit=${unit}`;

    const [
      wRes,
      aRes,
      sRes,
      pvRes,
      pRes,
      rRes,
      bRes,
      oRes,
      dRes,
      cRes,
      eRes,
      rtRes,
      shRes,
      fRes,
      retRes,
    ] = await Promise.all([
      apiFetch<{ website: Website }>(`/api/websites/${id}`),
      apiFetch<{ visitors: number }>(`/api/websites/${id}/active`),
      apiFetch<{ stats: StatsSummary }>(`/api/websites/${id}/stats?${qs}`),
      apiFetch<{ pageviews: MetricPoint[] }>(`/api/websites/${id}/pageviews?${qs}`),
      apiFetch<{ metrics: MetricPoint[] }>(`/api/websites/${id}/metrics?${qs}&type=path`),
      apiFetch<{ metrics: MetricPoint[] }>(`/api/websites/${id}/metrics?${qs}&type=referrer`),
      apiFetch<{ metrics: MetricPoint[] }>(`/api/websites/${id}/metrics?${qs}&type=browser`),
      apiFetch<{ metrics: MetricPoint[] }>(`/api/websites/${id}/metrics?${qs}&type=os`),
      apiFetch<{ metrics: MetricPoint[] }>(`/api/websites/${id}/metrics?${qs}&type=device`),
      apiFetch<{ metrics: MetricPoint[] }>(`/api/websites/${id}/metrics?${qs}&type=country`),
      apiFetch<{ metrics: MetricPoint[] }>(`/api/websites/${id}/metrics?${qs}&type=event`),
      apiFetch<{ events: any[] }>(`/api/websites/${id}/realtime`),
      apiFetch<{ shares: ShareItem[] }>(`/api/websites/${id}/shares`),
      apiFetch<{ funnels: any[] }>(`/api/websites/${id}/funnels`),
      apiFetch<{ retention: any[] }>(`/api/websites/${id}/retention?${qs}`),
    ]);

    setWebsite(wRes.website);
    setActive(aRes.visitors);
    setStats(sRes.stats);
    setPageviews(pvRes.pageviews);
    setPaths(pRes.metrics);
    setReferrers(rRes.metrics);
    setBrowsers(bRes.metrics);
    setOsList(oRes.metrics);
    setDevices(dRes.metrics);
    setCountries(cRes.metrics);
    setEvents(eRes.metrics);
    setRealtimeEvents(rtRes.events);
    setShareSlug(shRes.shares[0]?.slug ?? null);
    setFunnels(fRes.funnels);
    setRetention(retRes.retention);
  };

  useEffect(() => {
    load();
    const ws = connectWs((msg) => {
      if (msg.data?.website_id === id) {
        load();
      }
    });
    return () => ws.close();
  }, [id, range]);

  const handleCreateShare = async () => {
    if (!id) return;
    const res = await apiFetch<{ share: ShareItem }>(`/api/websites/${id}/shares`, {
      method: 'POST',
      body: JSON.stringify({ name: website?.name || 'Share' }),
    });
    setShareSlug(res.share.slug);
  };

  if (!website || !stats) {
    return <div className="min-h-screen bg-slate-950 p-8 text-slate-400">Loading analytics...</div>;
  }

  const bounceRate =
    stats.visits > 0 ? ((stats.bounces / stats.visits) * 100).toFixed(1) : '0.0';
  const avgVisit =
    stats.visits > 0 ? Math.round(stats.totaltime / stats.visits) : 0;
  const maxPv = Math.max(1, ...pageviews.map((p) => p.y));

  const renderMetricCard = (title: string, items: MetricPoint[]) => {
    const top = Math.max(1, ...items.map((i) => i.y));
    return (
      <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5 space-y-3">
        <h3 className="text-xs font-semibold uppercase tracking-wider text-slate-400">{title}</h3>
        {items.length === 0 ? (
          <p className="text-xs text-slate-500">No data yet</p>
        ) : (
          <div className="space-y-2">
            {items.slice(0, 8).map((item) => (
              <div key={item.x} className="relative flex items-center justify-between text-xs py-1 px-2 rounded overflow-hidden">
                <div
                  className="absolute inset-y-0 left-0 bg-sky-500/15"
                  style={{ width: `${(item.y / top) * 100}%` }}
                />
                <span className="relative truncate text-slate-200 max-w-[75%]">{item.x}</span>
                <span className="relative font-semibold text-white">{item.y}</span>
              </div>
            ))}
          </div>
        )}
      </div>
    );
  };

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 pb-16">
      <header className="h-14 border-b border-slate-800 bg-slate-900/80 px-5 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <Link to="/" className="text-slate-400 hover:text-white flex items-center gap-1 text-xs">
            <ArrowLeft className="h-4 w-4" /> Websites
          </Link>
          <span className="font-semibold text-white text-sm">{website.name}</span>
          <span className="flex items-center gap-1.5 rounded-full bg-emerald-500/15 px-2.5 py-0.5 text-xs font-medium text-emerald-400">
            <span className="h-2 w-2 rounded-full bg-emerald-400 animate-pulse" />
            {active} current visitors
          </span>
        </div>

        <div className="flex items-center gap-2">
          {shareSlug ? (
            <Link
              to={`/share/${shareSlug}`}
              target="_blank"
              className="flex items-center gap-1 rounded-lg border border-sky-500/40 bg-sky-500/10 px-3 py-1.5 text-xs text-sky-300"
            >
              <Share2 className="h-3.5 w-3.5" /> Public Link
            </Link>
          ) : (
            <button
              onClick={handleCreateShare}
              className="flex items-center gap-1 rounded-lg border border-slate-700 px-3 py-1.5 text-xs text-slate-200 hover:bg-slate-800"
            >
              <Share2 className="h-3.5 w-3.5" /> Share
            </button>
          )}
          <div className="flex rounded-lg border border-slate-800 bg-slate-950 p-0.5 text-xs">
            {(['24h', '7d', '30d'] as const).map((r) => (
              <button
                key={r}
                onClick={() => setRange(r)}
                className={`px-2.5 py-1 rounded-md ${
                  range === r ? 'bg-sky-500 text-slate-950 font-semibold' : 'text-slate-400'
                }`}
              >
                {r}
              </button>
            ))}
          </div>
        </div>
      </header>

      <main className="max-w-5xl mx-auto p-6 space-y-6">
        <div className="flex gap-2 border-b border-slate-800 pb-2 text-xs font-medium">
          <button
            onClick={() => setTab('overview')}
            className={`px-3 py-1.5 rounded-lg ${
              tab === 'overview' ? 'bg-slate-800 text-white' : 'text-slate-400'
            }`}
          >
            Overview
          </button>
          <button
            onClick={() => setTab('realtime')}
            className={`px-3 py-1.5 rounded-lg ${
              tab === 'realtime' ? 'bg-slate-800 text-white' : 'text-slate-400'
            }`}
          >
            Realtime Feed ({realtimeEvents.length})
          </button>
          <button
            onClick={() => setTab('funnels')}
            className={`px-3 py-1.5 rounded-lg ${
              tab === 'funnels' ? 'bg-slate-800 text-white' : 'text-slate-400'
            }`}
          >
            Funnels ({funnels.length})
          </button>
          <button
            onClick={() => setTab('retention')}
            className={`px-3 py-1.5 rounded-lg ${
              tab === 'retention' ? 'bg-slate-800 text-white' : 'text-slate-400'
            }`}
          >
            Retention
          </button>
        </div>

        {tab === 'overview' && (
          <>
            {/* KPIs */}
            <div className="grid grid-cols-2 sm:grid-cols-5 gap-4">
              <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
                <div className="text-xs text-slate-400">Views</div>
                <div className="mt-1 text-2xl font-bold text-white">{stats.pageviews}</div>
              </div>
              <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
                <div className="text-xs text-slate-400">Visits</div>
                <div className="mt-1 text-2xl font-bold text-white">{stats.visits}</div>
              </div>
              <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
                <div className="text-xs text-slate-400">Visitors</div>
                <div className="mt-1 text-2xl font-bold text-sky-400">{stats.visitors}</div>
              </div>
              <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
                <div className="text-xs text-slate-400">Bounce Rate</div>
                <div className="mt-1 text-2xl font-bold text-white">{bounceRate}%</div>
              </div>
              <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
                <div className="text-xs text-slate-400">Visit Duration</div>
                <div className="mt-1 text-2xl font-bold text-white">{avgVisit}s</div>
              </div>
            </div>

            {/* Bar Chart */}
            <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5 space-y-3">
              <div className="text-xs font-semibold text-slate-400 uppercase">Pageviews</div>
              {pageviews.length === 0 ? (
                <div className="h-32 flex items-center justify-center text-xs text-slate-500">
                  No pageview data for this range
                </div>
              ) : (
                <div className="h-36 flex items-end gap-1.5 pt-4">
                  {pageviews.map((pt) => (
                    <div
                      key={pt.x}
                      className="flex-1 bg-sky-500/80 hover:bg-sky-400 rounded-t transition-all"
                      style={{ height: `${Math.max(4, (pt.y / maxPv) * 100)}%` }}
                      title={`${pt.x}: ${pt.y} views`}
                    />
                  ))}
                </div>
              )}
            </div>

            {/* Breakdowns */}
            <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
              {renderMetricCard('Pages', paths)}
              {renderMetricCard('Referrers', referrers)}
              {renderMetricCard('Browsers', browsers)}
              {renderMetricCard('Operating Systems', osList)}
              {renderMetricCard('Devices', devices)}
              {renderMetricCard('Countries', countries)}
              {renderMetricCard('Custom Events', events)}
            </div>
          </>
        )}

        {tab === 'realtime' && (
          <div className="rounded-2xl border border-slate-800 bg-slate-900/60 divide-y divide-slate-800">
            {realtimeEvents.length === 0 ? (
              <div className="p-8 text-center text-xs text-slate-500">
                No events in the last 30 minutes.
              </div>
            ) : (
              realtimeEvents.map((ev) => (
                <div key={ev.event_id} className="px-5 py-3 flex items-center justify-between text-xs">
                  <div className="flex items-center gap-3">
                    <span
                      className={`rounded-full px-2 py-0.5 text-[10px] font-bold ${
                        ev.event_type === 2
                          ? 'bg-amber-500/20 text-amber-300'
                          : 'bg-sky-500/20 text-sky-300'
                      }`}
                    >
                      {ev.event_type === 2 ? `EVENT: ${ev.event_name}` : 'PAGEVIEW'}
                    </span>
                    <span className="text-slate-200">{ev.url_path}</span>
                  </div>
                  <div className="text-slate-400">
                    {ev.country ? `${ev.country} · ` : ''}
                    {new Date(ev.created_at).toLocaleTimeString()}
                  </div>
                </div>
              ))
            )}
          </div>
        )}

        {tab === 'funnels' && (
          <div className="space-y-4">
            <form
              onSubmit={async (e) => {
                e.preventDefault();
                const steps = funnelPaths
                  .split(',')
                  .map((s) => s.trim())
                  .filter(Boolean)
                  .map((v) => ({ type: v.startsWith('/') ? 'path' : 'event', value: v }));
                await apiFetch(`/api/websites/${id}/funnels`, {
                  method: 'POST',
                  body: JSON.stringify({ name: funnelName, steps }),
                });
                setFunnelName('');
                load();
              }}
              className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5 flex flex-wrap gap-3"
            >
              <input
                type="text"
                required
                value={funnelName}
                onChange={(e) => setFunnelName(e.target.value)}
                placeholder="Funnel name (e.g. Signup)"
                className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
              />
              <input
                type="text"
                required
                value={funnelPaths}
                onChange={(e) => setFunnelPaths(e.target.value)}
                placeholder="Comma-separated paths/events: /, /pricing, signup"
                className="flex-1 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
              />
              <button
                type="submit"
                className="rounded-lg bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950"
              >
                Create Funnel
              </button>
            </form>

            <div className="flex flex-wrap gap-2">
              {funnels.map((f) => (
                <button
                  key={f.report_id}
                  onClick={async () => {
                    const res = await apiFetch<{ steps: any[] }>(
                      `/api/websites/${id}/funnels/${f.report_id}/stats`
                    );
                    setSelectedFunnelStats(res.steps);
                  }}
                  className="rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-xs text-slate-200 hover:border-sky-500"
                >
                  {f.name}
                </button>
              ))}
            </div>

            {selectedFunnelStats.length > 0 && (
              <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5 space-y-3">
                {selectedFunnelStats.map((s, idx) => (
                  <div key={idx} className="space-y-1 text-xs">
                    <div className="flex justify-between">
                      <span className="text-slate-200 font-medium">
                        Step {idx + 1}: {s.value} ({s.type})
                      </span>
                      <span className="text-sky-400 font-semibold">
                        {s.visitors} visitors ({s.conversionPercentage}%)
                      </span>
                    </div>
                    <div className="h-2.5 rounded-full bg-slate-800 overflow-hidden">
                      <div
                        className="h-full bg-sky-500"
                        style={{ width: `${s.conversionPercentage}%` }}
                      />
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}

        {tab === 'retention' && (
          <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5 overflow-x-auto">
            {retention.length === 0 ? (
              <p className="text-xs text-slate-500">No retention cohort data yet.</p>
            ) : (
              <table className="w-full text-xs text-left">
                <thead>
                  <tr className="text-slate-400 border-b border-slate-800">
                    <th className="py-2 pr-4">Cohort Date</th>
                    <th className="py-2 px-3">Day</th>
                    <th className="py-2 px-3">Visitors</th>
                    <th className="py-2 px-3">Returned</th>
                    <th className="py-2 px-3">Retention %</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-800/70">
                  {retention.map((r, idx) => (
                    <tr key={idx}>
                      <td className="py-2 pr-4 text-slate-200">{r.date}</td>
                      <td className="py-2 px-3 text-slate-300">Day {r.day}</td>
                      <td className="py-2 px-3 text-slate-300">{r.visitors}</td>
                      <td className="py-2 px-3 text-slate-300">{r.returnVisitors}</td>
                      <td className="py-2 px-3 text-sky-400 font-semibold">{r.percentage}%</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>
        )}
      </main>
    </div>
  );
};
