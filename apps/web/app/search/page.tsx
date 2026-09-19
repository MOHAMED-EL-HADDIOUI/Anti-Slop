"use client";
import { useSearchParams } from "next/navigation";
import { Suspense, useEffect, useState } from "react";
import ResultCard from "../../components/ResultCard";
import { search, type SearchResponse } from "../../lib/api";

const MODES = ["balanced", "deep-research", "human-experience", "primary-sources", "fresh", "strict"];

function SearchInner() {
  const params = useSearchParams();
  const q = params.get("q") ?? "";
  const [mode, setMode] = useState("balanced");
  const [data, setData] = useState<SearchResponse | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!q) return;
    setLoading(true);
    setErr(null);
    search(q, { mode, limit: 10 })
      .then(setData)
      .catch((e) => setErr(String(e)))
      .finally(() => setLoading(false));
  }, [q, mode]);

  return (
    <div className="mx-auto max-w-3xl px-4 py-6">
      <form action="/search" className="flex gap-2">
        <label htmlFor="sq" className="sr-only">Search</label>
        <input id="sq" name="q" defaultValue={q} className="flex-1 rounded-lg border border-white/15 bg-white/5 px-4 py-2.5 outline-none focus:border-signal" placeholder="Search..." />
        <button className="rounded-lg bg-signal px-4 font-mono text-sm text-black" type="submit">Go</button>
      </form>
      <div className="mt-3 flex flex-wrap gap-1.5" role="group" aria-label="Search mode">
        {MODES.map((m) => (
          <button
            key={m}
            onClick={() => setMode(m)}
            aria-pressed={mode === m}
            className={`rounded-full border px-3 py-1 font-mono text-xs ${mode === m ? "border-signal text-signal" : "border-white/15 text-white/60"}`}
          >
            {m}
          </button>
        ))}
      </div>
      {loading && <p className="mt-6 font-mono text-sm text-signal" aria-live="polite">Scanning signal... checking provenance... measuring density...</p>}
      {err && <p className="mt-6 text-sm text-danger">Search failed: {err}. Is the API running on :3001?</p>}
      {data && (
        <>
          <p className="mt-4 font-mono text-xs text-white/50">{data.total} candidate sources · {data.took_ms}ms</p>
          <div className="mt-3 space-y-4">
            {data.results.map((h) => (
              <ResultCard key={h.id} hit={h} />
            ))}
          </div>
        </>
      )}
    </div>
  );
}

export default function SearchPage() {
  return (
    <Suspense fallback={<p className="p-6 font-mono text-sm">Loading…</p>}>
      <SearchInner />
    </Suspense>
  );
}
