#!/usr/bin/env pwsh
# Seed demo: validate fixtures parse as JSON
Get-ChildItem "$PSScriptRoot/../datasets/fixtures/*.json" | ForEach-Object {
  $n = (Get-Content $_.FullName -Raw | ConvertFrom-Json).Count
  Write-Output "$($_.Name): $n docs"
}
