param([switch]$PreCommit)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $contract = Get-Content -Raw -LiteralPath 'spec/governance/validation.json' | ConvertFrom-Json
    foreach ($check in $contract.commands) {
        if ($PreCommit -and $check.name -notin 'format', 'models') { continue }
        $program = (Get-Command $check.executable -CommandType Application | Select-Object -First 1).Source
        $arguments = $check.args
        Write-Output "[$($check.name)] $($check.executable) $($arguments -join ' ')"
        & $program @arguments
        if ($LASTEXITCODE -ne 0) { throw "$($check.name) failed with exit code $LASTEXITCODE" }
    }
} finally {
    Pop-Location
}
