import type { SearchHit } from "../lib/api";
import { synthLabel } from "../lib/api";

function Bar({ label, value, invert = false }: { label: string; value: number; invert?: boolean }) {
  const pct = Math.round(value * 100);
  const color = invert
    ? value > 0.6 ? "bg-danger" : value > 0.35 ? "bg-amber" : "bg-signal"
    : value > 0.7 ? "bg-signal" : value > 0.4 ? "bg-amber" : "bg-white/30";
  return (
    <div className="flex items-center gap-2 text-xs">
      <span className="w-24 shrink-0 font-mono text-white/60">{label}</span>
      <div className="h-1.5 flex-1 rounded bg-white/10" role="progressbar" aria-valuenow={pct} aria-label={label}>
        <div className={`score-bar h-1.5 rounded ${color}`} style={{ width: `${pct}%` }} />
      </div>
      <span className="w-8 text-right font-mono">{pct}</span>
    </div>
  );
}

export default function ResultCard({ hit }: { hit: SearchHit }) {
  const score = Math.round(hit.scores.final_score * 100);
  return (
    <article className="rounded-xl border border-white/10 bg-white/[0.02] p-5 transition hover:border-signal/40">
      <div className="flex items-start justify-between gap-4">
        <div>
          <a href={hit.url} className="text-lg font-semibold hover:underline" target="_blank" rel="noreferrer">
            {hit.title}
          </a>
          <p className="mt-1 font-mono text-xs text-white/50">
            {hit.domain} · {hit.source_type}
          </p>
        </div>
        <div className="shrink-0 rounded-lg border border-signal/30 px-3 py-1 text-center" title="Anti-Slop score">
          <div className="font-mono text-xl text-signal">{score}</div>
          <div className="font-mono text-[10px] text-white/50">SIGNAL</div>
        </div>
      </div>
      <p className="mt-3 text-sm text-white/75">{hit.snippet}</p>
      <div className="mt-3 flex flex-wrap gap-1.5">
        {hit.labels.map((l: string) => (
          <span key={l} className="rounded-full border border-white/10 px-2 py-0.5 font-mono text-[11px] text-white/70">{l}</span>
        ))}
      </div>
      <details className="mt-3">
        <summary className="cursor-pointer font-mono text-xs text-signal">Why this ranked</summary>
        <div className="mt-2 space-y-1.5">
          <Bar label="Relevance" value={hit.scores.relevance} />
          <Bar label="Provenance" value={hit.scores.provenance} />
          <Bar label="Density" value={hit.scores.density} />
          <Bar label="Evidence" value={hit.scores.evidence} />
          <Bar label="Originality" value={hit.scores.originality} />
          <Bar label="Synthetic" value={hit.scores.synthetic_likelihood} invert />
          <Bar label="SEO noise" value={hit.scores.seo_noise} invert />
        </div>
        <ul className="mt-2 list-disc pl-5 text-xs text-white/70">
          {hit.explanation.map((e: string) => (
            <li key={e}>{e}</li>
          ))}
        </ul>
        <p className="mt-1 font-mono text-[11px] text-white/40">
          Synthetic-content likelihood: {synthLabel(hit.scores.synthetic_likelihood)} — model estimate, not proof of authorship.
        </p>
      </details>
    </article>
  );
}
