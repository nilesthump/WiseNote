param(
    [Parameter(Mandatory)][string]$Tag,
    [Parameter(Mandatory)][string]$Repository
)
$ErrorActionPreference = 'Stop'
if ($Tag -cnotmatch '^v(?<year>\d{2})\.(?<month>0[1-9]|1[0-2])\.(?<patch>0|[1-9]\d*)$') {
    throw 'Expected release tag vyy.MM.x'
}
$packageVersion = '{0}.{1}.{2}' -f [int]$Matches.year, [int]$Matches.month, $Matches.patch
$head = git rev-parse HEAD
if ($LASTEXITCODE -ne 0) { throw 'Cannot resolve checked-out commit' }
git merge-base --is-ancestor $head origin/main
if ($LASTEXITCODE -ne 0) { throw 'Tagged commit must be reachable from main' }
$runs = gh api "repos/$Repository/actions/workflows/ci.yml/runs?branch=main&event=push&head_sha=$head&status=success&per_page=1" --jq '.total_count'
if ($LASTEXITCODE -ne 0 -or [int]$runs -lt 1) { throw 'Tagged commit needs a successful Windows CI push run on main' }

$cargo = cargo metadata --locked --no-deps --format-version 1 --manifest-path src-tauri/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw 'Cannot read Cargo package metadata' }
$manifest = (Resolve-Path src-tauri/Cargo.toml).Path
$package = ($cargo | ConvertFrom-Json).packages | Where-Object { $_.manifest_path -eq $manifest }
$versions = @(
    (Get-Content -Raw package.json | ConvertFrom-Json).version
    (Get-Content -Raw src-tauri/tauri.conf.json | ConvertFrom-Json).version
    $package.version
)
foreach ($version in $versions) {
    if ($version -cne $packageVersion) { throw "Expected $packageVersion for $Tag, found '$version'" }
}
