# Anti-Slop Ranking: problem, signals, limits

## Problem
SEO-optimized, templated, and synthetic-adjacent content outranks primary sources.
We rank by relevance + provenance + evidence + originality + density instead.

## Signals
Relevance (hybrid dense+sparse+RRF), provenance (domain reputation + citations),
density (content/chrome + novelty), evidence (citations/code/tables/numbers),
originality (hash/SimHash/MinHash/overlap), expertise (measurements/failures),
synthetic likelihood (one penalty among many), SEO/ad noise, corroboration, freshness.

## Classifier limits
Likelihood, not proof. False positives harm non-native and concise writers most;
we monitor FPR by group, require multi-model training data, and never display
"AI Generated = True". A high-quality AI-assisted paper can rank #1.

## Evaluation
Human judgments 0–4 ×4 axes; NDCG@10/MRR/Recall/Precision vs BM25/dense/hybrid
baselines. Optimize long-term satisfaction + explicit feedback, never clicks alone.

## Future
Learned-to-rank (LambdaMART/LightGBM), claim extraction, contradiction detection.
