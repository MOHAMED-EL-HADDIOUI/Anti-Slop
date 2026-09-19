import ProvenanceGraph from "../../../components/ProvenanceGraph";
import { API_BASE } from "../../../lib/api";

async function getAnalysis(id: string) {
  const res = await fetch(`${API_BASE}/api/v1/documents/${id}/analysis`, { cache: "no-store" });
  if (!res.ok) return null;
  return res.json();
}

export default async function DocPage({ params }: { params: { id: string } }) {
  const data = await getAnalysis(decodeURIComponent(params.id));
  if (!data) return <p className="mx-auto max-w-3xl p-6">Document not found. Run the API and search first.</p>;
  const s = data.signals;
  const rows: [string, number][] = [
    ["Relevance", 0.9],
    ["Information density", s.information_density],
    ["Originality", s.originality],
    ["Evidence", s.evidence],
    ["Provenance", s.provenance],
    ["Synthetic likelihood", s.synthetic_likelihood],
    ["SEO noise", s.seo_manipulation],
  ];
  return (
    <div className="mx-auto max-w-3xl space-y-6 px-4 py-6">
      <div>
        <h1 className="text-2xl font-bold">{data.title}</h1>
        <p className="font-mono text-xs text-white/50">{data.domain} · {data.source_type} · score {Math.round(data.final_score * 100)}</p>
      </div>
      <section className="rounded-xl border border-white/10 p-4">
        <h2 className="font-mono text-sm text-signal">Quality breakdown</h2>
        <div className="mt-2 space-y-1.5">
          {rows.map(([k, v]) => (
            <div key={k} className="flex items-center gap-2 text-xs">
              <span className="w-40 font-mono text-white/60">{k}</span>
              <div className="h-1.5 flex-1 rounded bg-white/10">
                <div className="h-1.5 rounded bg-signal" style={{ width: `${Math.round(v * 100)}%` }} />
              </div>
              <span className="w-8 text-right font-mono">{Math.round(v * 100)}</span>
            </div>
          ))}
        </div>
      </section>
      <section>
        <h2 className="font-mono text-sm text-signal">Provenance</h2>
        <div className="mt-2">
          <ProvenanceGraph
            nodes={[{ id: "doc", label: String(data.title).slice(0, 24) }, { id: "dom", label: data.domain }]}
            edges={[{ from: "doc", to: "dom", label: "HOSTED_BY" }]}
          />
        </div>
      </section>
    </div>
  );
}
