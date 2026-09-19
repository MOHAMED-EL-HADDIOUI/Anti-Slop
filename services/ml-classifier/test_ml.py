from fastapi.testclient import TestClient

from app.main import app

client = TestClient(app)


def test_health():
    assert client.get("/health").json()["status"] == "ok"


def test_embed_fallback_dim():
    r = client.post("/embed", json={"texts": ["hello world"]})
    assert r.status_code == 200
    body = r.json()
    assert body["dim"] == 384
    assert len(body["embeddings"][0]) == 384


def test_synthetic_farm_scores_high():
    r = client.post(
        "/classify/synthetic",
        json={"title": "Best 10 tools", "text": "Best best best top 10 ultimate guide buy now " * 20},
    )
    assert r.json()["score"] > 0.4


def test_technical_scores_low():
    r = client.post(
        "/classify/synthetic",
        json={
            "title": "Tokio scheduler",
            "text": "Work-stealing scheduler. We measured p99 latency 12.4ms at 40k req/s with flamegraphs. See code blocks and benchmarks.",
        },
    )
    body = r.json()
    assert body["score"] < 0.5
    assert "proof" in body["disclaimer"].lower() or "authorship" in body["disclaimer"].lower()
