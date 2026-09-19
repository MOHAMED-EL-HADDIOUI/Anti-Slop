"""Anti-Slop ML service: embeddings + synthetic-content likelihood + source-type.

Synthetic-content likelihood is a heuristic baseline behind a stable HTTP
interface. A transformer (DistilRoBERTa/DeBERTa) replaces _heuristic_synthetic
without changing the API contract. Never presented as proof of authorship.
"""
from __future__ import annotations

import hashlib
import re
from typing import Literal

from fastapi import FastAPI
from pydantic import BaseModel, Field

app = FastAPI(title="anti-slop-ml", version="0.1.0")

_embed_model = None


def get_embed_model():
    global _embed_model
    if _embed_model is None:
        try:
            from sentence_transformers import SentenceTransformer

            _embed_model = SentenceTransformer("sentence-transformers/all-MiniLM-L6-v2")
        except Exception:
            _embed_model = False
    return _embed_model if _embed_model is not False else None


class EmbedReq(BaseModel):
    texts: list[str] = Field(max_length=64)


class EmbedResp(BaseModel):
    embeddings: list[list[float]]
    dim: int
    backend: str


@app.post("/embed", response_model=EmbedResp)
def embed(req: EmbedReq):
    model = get_embed_model()
    if model is not None:
        vecs = model.encode(req.texts, normalize_embeddings=True).tolist()
        return EmbedResp(embeddings=vecs, dim=len(vecs[0]), backend="minilm-l6-v2")
    # Deterministic hash fallback so dev/demo works without downloading weights.
    vecs = [hash_embed(t) for t in req.texts]
    return EmbedResp(embeddings=vecs, dim=len(vecs[0]), backend="hash-fallback")


def hash_embed(text: str, dim: int = 384) -> list[float]:
    out: list[float] = []
    for i in range(dim):
        h = hashlib.sha256(f"{i}:{text[:2000]}".encode()).digest()
        out.append((int.from_bytes(h[:4], "little") / 2**32) * 2 - 1)
    # L2 normalize
    import math

    n = math.sqrt(sum(x * x for x in out)) or 1.0
    return [x / n for x in out]


SEO_RE = re.compile(
    r"(best \d+|top \d+|ultimate guide|you won'?t believe|click here|buy now|limited offer|"
    r"free download|make money|discount code|in conclusion|frequently asked questions)",
    re.I,
)


class SynthReq(BaseModel):
    title: str = ""
    text: str


class SynthResp(BaseModel):
    label: Literal["human_written", "synthetic_likely", "uncertain"]
    score: float = Field(ge=0.0, le=1.0)
    disclaimer: str = (
        "Model estimate based on linguistic patterns and other signals. Not proof of authorship."
    )
    reasons: list[str] = []


@app.post("/classify/synthetic", response_model=SynthResp)
def classify_synthetic(req: SynthReq):
    """Heuristic baseline: repetition + templating + low specificity.

    Returns likelihood 0..1. Display as Low/Elevated/High, never 'AI Generated = True'.
    """
    text = f"{req.title}\n{req.text}"
    lower = text.lower()
    words = re.findall(r"[a-z]{3,}", lower)
    reasons: list[str] = []
    score = 0.0

    hits = len(SEO_RE.findall(lower))
    if hits:
        score += min(0.35, hits * 0.07)
        reasons.append(f"templated marketing phrases x{hits}")

    if words:
        from collections import Counter

        c = Counter(words)
        top, n = c.most_common(1)[0]
        ratio = n / max(1, len(words))
        if ratio > 0.06 and top not in {"with", "from", "that", "this"}:
            score += min(0.3, (ratio - 0.06) * 5)
            reasons.append(f"repetitive keyword '{top}' {ratio:.1%}")

    # Low specificity: few numbers, code, citations
    nums = len(re.findall(r"\d", text))
    if len(words) > 150 and nums < 3 and "```" not in text:
        score += 0.15
        reasons.append("few measurements/code/citations for length")

    # Very uniform sentence lengths (templated rhythm proxy)
    sents = [s for s in re.split(r"[.!?]+", text) if len(s.split()) > 2]
    if len(sents) >= 6:
        lens = [len(s.split()) for s in sents[:20]]
        mean = sum(lens) / len(lens)
        var = sum((x - mean) ** 2 for x in lens) / len(lens)
        if var < 8:
            score += 0.1
            reasons.append("uniform sentence rhythm")

    score = max(0.0, min(1.0, score))
    label = "human_written" if score < 0.35 else ("uncertain" if score < 0.65 else "synthetic_likely")
    return SynthResp(label=label, score=round(score, 3), reasons=reasons)


class SourceReq(BaseModel):
    url: str
    title: str = ""


class SourceResp(BaseModel):
    source_type: str
    confidence: float


@app.post("/classify/source-type", response_model=SourceResp)
def classify_source(req: SourceReq):
    u, t = req.url.lower(), req.title.lower()
    if "arxiv.org" in u:
        return SourceResp(source_type="AcademicPaper", confidence=0.95)
    if "docs." in u or "/docs" in u or "postgresql.org" in u:
        return SourceResp(source_type="OfficialDocumentation", confidence=0.9)
    if "github.com" in u:
        return SourceResp(source_type="GitHubRepository", confidence=0.9)
    if "news.ycombinator" in u:
        return SourceResp(source_type="HackerNewsDiscussion", confidence=0.9)
    if "reddit.com" in u:
        return SourceResp(source_type="RedditDiscussion", confidence=0.9)
    if ".gov" in u:
        return SourceResp(source_type="GovernmentSource", confidence=0.85)
    if any(k in t for k in ("benchmark", "postmortem", "we shipped", "in production")):
        return SourceResp(source_type="EngineeringBlog", confidence=0.6)
    return SourceResp(source_type="Unknown", confidence=0.4)


@app.get("/health")
def health():
    return {"status": "ok"}
