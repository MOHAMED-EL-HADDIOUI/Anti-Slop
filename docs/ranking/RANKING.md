# Ranking

FinalScore = 0.30*relevance + 0.15*provenance + 0.12*density + 0.10*evidence
  + 0.08*originality + 0.07*expertise + 0.05*source_quality + 0.05*corroboration
  + 0.03*freshness − 0.10*synthetic − 0.08*seo − 0.05*ads

All weights live in `crates/config` and are overridable via `RANKING_*` env vars.
Mode presets: balanced, deep-research, human-experience, primary-sources, fresh, strict.

Philosophy: combinations of independent evidence. A high-quality AI-assisted paper
can outrank a human-written SEO page. No single signal is a veto.
Labels never claim definitive authorship ("AI GENERATED", "100% HUMAN" forbidden).
