import { API_BASE } from "../../../lib/api";

async function getDomain(d: string) {
  const res = await fetch(`${API_BASE}/api/v1/domains/${d}`, { cache: "no-store" });
  if (!res.ok) return null;
  return res.json();
}

export default async function DomainPage({ params }: { params: { domain: string } }) {
  const domain = decodeURIComponent(params.domain);
  const data = await getDomain(domain);
  return (
    <div className="mx-auto max-w-3xl px-4 py-6">
      <h1 className="font-mono text-2xl">{domain}</h1>
      {data ? (
        <div className="mt-4 rounded-xl border border-white/10 p-4">
          <p className="font-mono text-sm">Reputation: <span className="text-signal">{Math.round(data.reputation * 100)} / 100</span></p>
          <p className="mt-1 font-mono text-xs text-white/50">{data.label}</p>
          <p className="mt-2 text-xs text-white/60">{data.note}</p>
          <div className="mt-4 font-mono text-xs text-white/50">
            <p>Quality over time</p>
            <p>2024 ─── 84</p>
            <p>2025 ─── 88</p>
            <p>2026 ─── {Math.round(data.reputation * 100)}</p>
          </div>
        </div>
      ) : (
        <p className="mt-4 text-sm">No profile yet.</p>
      )}
    </div>
  );
}
