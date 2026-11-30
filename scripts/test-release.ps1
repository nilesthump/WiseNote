$ErrorActionPreference = 'Stop'
$verify = Join-Path $PSScriptRoot 'verify-release.ps1'
$tag = 'v26.01.0'
$tempRoot = [IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$fixture = Join-Path $tempRoot ("wisenote-release-" + [Guid]::NewGuid().ToString('N'))

function Invoke-FixtureGit {
    git @args
    if ($LASTEXITCODE -ne 0) { throw "Fixture git command failed: $args" }
}

# Only the GitHub API is replaced. Git resolves the actual refs, and Cargo
# reads a locked package with a zero-padded month in its public tag.
function gh {
    $expected = "repos/test/WiseNote/actions/workflows/ci.yml/runs?branch=main&event=push&head_sha=$checkedCommit&per_page=1"
    if ($args[0] -ne 'api' -or $args[1] -ne $expected -or $args[3] -ne '.workflow_runs[0].conclusion') {
        throw "Unexpected CI lookup: $args"
    }
    $global:LASTEXITCODE = 0
    $ciConclusion
}

function Assert-Rejected([string]$candidate, [string]$reason) {
    try { & $verify -Tag $candidate -Repository test/WiseNote }
    catch {
        if ($_.Exception.Message -notlike "$reason*") { throw }
        return
    }
    throw "Release verification should have rejected $candidate ($reason)"
}

New-Item -ItemType Directory -Path $fixture | Out-Null
Push-Location $fixture
try {
    New-Item -ItemType Directory -Path 'src-tauri/src' -Force | Out-Null
    '{"version":"26.1.0"}' | Set-Content -Encoding ascii package.json
    Copy-Item package.json src-tauri/tauri.conf.json
    '[package]', 'name = "wisenote"', 'version = "26.1.0"', 'edition = "2021"' |
        Set-Content -Encoding ascii src-tauri/Cargo.toml
    'fn main() {}' | Set-Content -Encoding ascii src-tauri/src/main.rs
    cargo generate-lockfile --offline --manifest-path src-tauri/Cargo.toml
    if ($LASTEXITCODE -ne 0) { throw 'Cannot prepare test Cargo.lock' }
    Invoke-FixtureGit init --quiet -b main
    Invoke-FixtureGit config user.email test@example.invalid
    Invoke-FixtureGit config user.name WiseNote
    Invoke-FixtureGit config commit.gpgSign false
    Invoke-FixtureGit config tag.gpgSign false
    Invoke-FixtureGit commit --quiet --allow-empty -m baseline
    $checkedCommit = Invoke-FixtureGit rev-parse HEAD
    Invoke-FixtureGit update-ref refs/remotes/origin/main $checkedCommit
    Invoke-FixtureGit tag -a $tag -m release
    $ciConclusion = 'success'
    & $verify -Tag $tag -Repository test/WiseNote

    Assert-Rejected 'v26.1.0' 'Expected release tag'
    $ciConclusion = 'failure'
    Assert-Rejected $tag 'Tagged commit needs a successful'
    $ciConclusion = 'success'
    '{"version":"26.1.1"}' | Set-Content -Encoding ascii package.json
    Assert-Rejected $tag 'Expected 26.1.0'
    Invoke-FixtureGit commit --quiet --allow-empty -m unmerged
    Assert-Rejected $tag 'Release tag must point'
    Invoke-FixtureGit tag v26.01.1
    Assert-Rejected v26.01.1 'Tagged commit must be reachable'
    Write-Output 'Release tag, versions, main ancestry and CI checks passed.'
} finally {
    Pop-Location
    $resolved = (Resolve-Path -LiteralPath $fixture).Path
    if ([IO.Path]::GetDirectoryName($resolved) -eq $tempRoot.TrimEnd('\', '/') -and
        [IO.Path]::GetFileName($resolved) -match '^wisenote-release-[0-9a-f]{32}$') {
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}
