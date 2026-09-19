export const API_BASE =
  process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:3001";

export interface ScoreView {
  final_score: number;
  relevance: number;
  provenance: number;
  density: number;
  evidence: number;
  originality: number;
  synthetic_likelihood: number;
  seo_noise: number;
}

export interface SearchHit {
  id: string;
  title: string;
  url: string;
  domain: string;
  snippet: string;
  scores: ScoreView;
  explanation: string[];
  labels: string[];
  source_type: string;
}

export interface SearchResponse {
  query: string;
  took_ms: number;
  total: number;
  results: SearchHit[];
}

export async function search(
  q: string,
  opts: Record<string, string | number> = {},
): Promise<SearchResponse> {
  const params = new URLSearchParams({ q, ...Object.fromEntries(Object.entries(opts).map(([k, v]) => [k, String(v)])) });
  const res = await fetch(`${API_BASE}/api/v1/search?${params}`, { cache: "no-store" });
  if (!res.ok) throw new Error(`search failed: ${res.status}`);
  return res.json();
}

export function synthLabel(v: number): string {
  if (v > 0.65) return "Elevated";
  if (v > 0.35) return "Uncertain";
  return "Low";
}
