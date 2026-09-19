# ML — Synthetic Content Likelihood

Baseline: heuristic (repetition, templating, specificity) behind `POST /classify/synthetic`.
Target: DistilRoBERTa/DeBERTa encoder + classification head, classes
`human_written | synthetic_likely | uncertain`, trained on multi-model outputs
(GPT/Claude/open-source, rewritten, paraphrased, translated) — never one LLM only.

Monitor false-positive rate across non-native, concise, technical, academic writers.
Display "High synthetic-content likelihood" + disclaimer, never "95% AI generated".
See `services/ml-classifier/app/main.py`.
