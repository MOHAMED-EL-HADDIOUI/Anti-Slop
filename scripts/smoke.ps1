#!/usr/bin/env pwsh
# Smoke: API health + search (requires `cargo run -p anti-slop-server`)
$h = Invoke-RestMethod http://localhost:3001/health
Write-Output "health: $($h.status)"
$s = Invoke-RestMethod "http://localhost:3001/api/v1/search?q=RAG%20evaluation&limit=3"
Write-Output "total: $($s.total) took: $($s.took_ms)ms"
$s.results | ForEach-Object { Write-Output ("{0:N1}  {1}" -f ($_.scores.final_score*100), $_.title) }
