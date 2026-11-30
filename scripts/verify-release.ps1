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
$tagCommit = git rev-parse --verify "refs/tags/${Tag}^{commit}"
if ($LASTEXITCODE -ne 0 -or $tagCommit -cne $head) { throw 'Release tag must point at the checked-out commit' }
git merge-base --is-ancestor $head origin/main
if ($LASTEXITCODE -ne 0) { throw 'Tagged commit must be reachable from main' }
$conclusion = gh api "repos/$Repository/actions/workflows/ci.yml/runs?branch=main&event=push&head_sha=$head&per_page=1" --jq '.workflow_runs[0].conclusion'
if ($LASTEXITCODE -ne 0 -or $conclusion -cne 'success') { throw 'Tagged commit needs a successful Windows CI push run on main' }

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
