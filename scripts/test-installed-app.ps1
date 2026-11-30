# Run after the Windows production build, in a fresh disposable Windows profile.
param([switch]$DisposableProfile)
$ErrorActionPreference = 'Stop'

if (-not $DisposableProfile -and $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    Write-Host 'Installed-app test skipped. Run with -DisposableProfile in a fresh Windows test account.'
    return
}

. "$PSScriptRoot/installer-wizard.ps1"
. "$PSScriptRoot/installed-journal.ps1"
$root = Split-Path $PSScriptRoot
$config = Get-Content -Raw -Encoding UTF8 "$root/src-tauri/tauri.conf.json" | ConvertFrom-Json
$product = $config.productName
$target = 'x86_64-pc-windows-msvc'
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$root/src-tauri/target" }
$releaseDir = Join-Path $targetDir "$target/release"
$installer = Join-Path $releaseDir "bundle/nsis/${product}_$($config.version)_x64-setup.exe"
$baselineVersion = '0.0.1'
$uninstallKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$product"
$locationKey = "HKCU:\Software\wisenote\$product"
$dataDir = Join-Path $env:LOCALAPPDATA $config.identifier
$settingsDir = Join-Path $env:APPDATA $config.identifier

function Assert-CleanProfile {
    $existing = @($dataDir, $settingsDir, $uninstallKey, $locationKey,
        (Join-Path $env:LOCALAPPDATA $product),
        (Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) "$product.lnk"),
        (Join-Path ([Environment]::GetFolderPath('Programs')) "$product.lnk"))
    foreach ($path in $existing) {
        if (Test-Path -LiteralPath $path) { throw "Installed-app test needs a fresh profile. Found $path" }
    }
    if (Get-Process -Name wisenote -ErrorAction SilentlyContinue) { throw 'WiseNote is already running' }
}

function New-BaselineInstaller($work) {
    # The first public release has no predecessor. Re-bundle the same executable
    # with an older installer version and the same installation identity.
    $testTarget = Join-Path $work 'target'
    $testRelease = Join-Path $testTarget "$target/release"
    $null = New-Item -ItemType Directory -Path $testRelease -Force
    Copy-Item -LiteralPath "$releaseDir/wisenote.exe" -Destination $testRelease
    $override = Join-Path $work 'baseline.json'
    [IO.File]::WriteAllText($override, (@{ version = $baselineVersion } | ConvertTo-Json))
    $originalTarget = $env:CARGO_TARGET_DIR
    Push-Location $root
    try {
        $env:CARGO_TARGET_DIR = $testTarget
        & pnpm tauri bundle --target $target --bundles nsis --config $override 2>&1 | Out-Host
        if ($LASTEXITCODE -ne 0) { throw 'Cannot bundle the upgrade test baseline' }
    } finally {
        $env:CARGO_TARGET_DIR = $originalTarget
        Pop-Location
    }
    (Get-Item -LiteralPath "$testRelease/bundle/nsis/${product}_${baselineVersion}_x64-setup.exe").FullName
}

function Assert-InstalledVersion($directory, $version) {
    $entry = Get-ItemProperty -LiteralPath $uninstallKey
    if ($entry.DisplayVersion -cne $version -or $entry.InstallLocation.Trim('"') -ne $directory) {
        throw "Expected $product $version in $directory, registered $($entry.DisplayVersion) at $($entry.InstallLocation)"
    }
    if (-not (Test-Path -LiteralPath "$directory/wisenote.exe" -PathType Leaf)) {
        throw "Missing installed application in $directory"
    }
}

function Invoke-SilentInstaller($file, [string]$arguments = '/S') {
    $process = Start-Process -FilePath $file -ArgumentList $arguments -WindowStyle Hidden -PassThru
    try {
        if (-not $process.WaitForExit(120000)) {
            $process.Kill()
            throw "Timed out running $file"
        }
        if ($process.ExitCode -ne 0) { throw "$file exited with code $($process.ExitCode)" }
    } finally { $process.Dispose() }
}

Assert-CleanProfile
$null = Get-Item -LiteralPath $installer
$tempRoot = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\')
$work = Join-Path $tempRoot ("wisenote-ship-" + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $work
$chosen = Join-Path $work '自选 安装目录'
$app = Join-Path $chosen 'wisenote.exe'
$day = [TimeZoneInfo]::ConvertTimeBySystemTimeZoneId([DateTime]::UtcNow, 'China Standard Time').ToString('yyyy-MM-dd')
$oldArguments = $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
try {
    $baseline = New-BaselineInstaller $work
    Invoke-InstallerWizard -InstallerPath $baseline -InstallDirectory $chosen
    Assert-InstalledVersion $chosen $baselineVersion
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--force-renderer-accessibility'
    Test-InstalledJournal $app $day -Create
    if (-not (Test-Path -LiteralPath "$dataDir/wisenote.sqlite3" -PathType Leaf)) {
        throw 'First launch did not create the database in local app data'
    }
    Test-InstalledJournal $app $day
    Invoke-SilentInstaller $installer
    Assert-InstalledVersion $chosen $config.version
    Test-InstalledJournal $app $day
    Write-Host "Installed into the selected directory, reopened the journal, and upgraded $baselineVersion to $($config.version) with the journal intact."
} finally {
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $oldArguments
    if (Test-Path -LiteralPath "$chosen/uninstall.exe") {
        # Run the NSIS uninstaller in place and wait for it before removing its directory.
        Invoke-SilentInstaller "$chosen/uninstall.exe" "/S _?=$chosen"
        if (Test-Path -LiteralPath $uninstallKey) { throw 'Uninstall left the application registered' }
    }
    # Only delete this invocation's GUID-named temporary build and installation.
    $resolved = (Resolve-Path -LiteralPath $work).Path
    if ((Split-Path $resolved) -ne $tempRoot -or (Split-Path $resolved -Leaf) -notmatch '^wisenote-ship-[a-f0-9]{32}$') {
        throw "Unexpected test workspace $resolved"
    }
    Remove-Item -LiteralPath $resolved -Recurse -Force
    # The disposable account retains its first-launch data, like an ordinary silent uninstall.
}
