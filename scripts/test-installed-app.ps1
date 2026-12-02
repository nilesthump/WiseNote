# Run after the Windows production build, in a fresh disposable Windows profile.
param([switch]$DisposableProfile, [switch]$FreshInstall)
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
$baselineVersion = '26.12.0'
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

function Get-BaselineInstaller($work) {
    $name = "WiseNote-v$baselineVersion-windows-x64-setup.exe"
    $path = Join-Path $work $name
    Invoke-WebRequest "https://github.com/nilesthump/WiseNote/releases/download/v$baselineVersion/$name" -OutFile $path
    if ((Get-FileHash -LiteralPath $path).Hash -ne '8f201b585c46026d564586d7e709702c145002107eea696484c6b4e934fa6af4') {
        throw 'The downloaded 26.12.0 installer did not match its published digest'
    }
    $path
}

function Test-FixtureStore($operation, $directory) {
    & node "$PSScriptRoot/installed-storage.mjs" $operation "$directory/wisenote.sqlite3" $day $cipherHash
    if ($LASTEXITCODE -ne 0) { throw "SQLite fixture $operation failed in $directory" }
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
$installerVersion = (Get-Item -LiteralPath $installer).VersionInfo.FileVersionRaw
if ($installerVersion -ne [version]"$($config.version).0") { throw "Unexpected installer version $installerVersion" }
$tempRoot = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\')
$work = Join-Path $tempRoot ("wisenote-ship-" + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $work
$chosen = Join-Path $work '自选 安装目录'
$app = Join-Path $chosen 'wisenote.exe'
$settings = Join-Path $chosen 'settings.toml'
$legacy = Join-Path $settingsDir 'settings.toml'
$sourceVolume = [IO.Path]::GetPathRoot($dataDir)
# Hosted Windows runners have the repo on D: and the profile on C:.
$migrationRoot = if ([IO.Path]::GetPathRoot($root) -ne $sourceVolume) { $root } else { $work }
$dataFixture = Join-Path $migrationRoot ("wisenote-data-" + [Guid]::NewGuid().ToString('N'))
$destination = Join-Path $dataFixture '迁移 数据'
$zone = if ($FreshInstall) { 'China Standard Time' } else { 'Tokyo Standard Time' }
$day = [TimeZoneInfo]::ConvertTimeBySystemTimeZoneId([DateTime]::UtcNow, $zone).ToString('yyyy-MM-dd')
$oldArguments = $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
try {
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--force-renderer-accessibility'
    if ($FreshInstall) {
        Invoke-InstallerWizard -InstallerPath $installer -InstallDirectory $chosen
        Assert-InstalledVersion $chosen $config.version
        if ((Get-FileHash -LiteralPath $settings).Hash -ne
            (Get-FileHash -LiteralPath "$root/src-tauri/nsis/settings.toml").Hash) { throw 'New install lacks the default config' }
        Test-InstalledJournal $app $day -Create
        $activeHash = (Get-FileHash -LiteralPath $settings).Hash
        Move-Item -LiteralPath $settings -Destination "$work/settings.saved"
        Test-InstalledJournal $app $day
        if ((Get-FileHash -LiteralPath $settings).Hash -ne $activeHash) { throw 'Fresh install lost settings during repair' }
        Write-Host "Installed $installerVersion in $chosen, saved and reopened a journal after configuration repair."
        return
    }
    $baseline = Get-BaselineInstaller $work
    Invoke-InstallerWizard -InstallerPath $baseline -InstallDirectory $chosen
    Assert-InstalledVersion $chosen $baselineVersion
    # Seed a 26.12.0 TOML including a language pack and legacy model settings.
    $null = New-Item -ItemType Directory -Path $settingsDir -Force
    $cipher = [Security.Cryptography.ProtectedData]::Protect(
        [Text.Encoding]::UTF8.GetBytes('SHIP fixture'), $null, [Security.Cryptography.DataProtectionScope]::CurrentUser)
    $cipherHash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($cipher))
    [IO.File]::WriteAllText($legacy, @"
[general]
language = "fr"
zone = "Asia/Tokyo"
country = "JP"
[[general.packs]]
locale = "fr"
name = "Français"
[general.packs.messages]
"界面语言" = "Langue"
[llm]
base_url = "https://example.test/v1"
model = "ship-fixture"
api_key_dpapi = "$([Convert]::ToBase64String($cipher))"
"@)
    Test-InstalledJournal $app $day -Create
    if (-not (Test-Path -LiteralPath "$dataDir/wisenote.sqlite3" -PathType Leaf)) {
        throw 'First launch did not create the database in local app data'
    }
    Test-InstalledJournal $app $day
    Test-FixtureStore seed $dataDir
    $legacyHash = (Get-FileHash -LiteralPath $legacy).Hash
    Invoke-SilentInstaller $installer
    Assert-InstalledVersion $chosen $config.version
    if ((Get-FileHash -LiteralPath $settings).Hash -ne $legacyHash) { throw 'Upgrade lost legacy settings' }
    Test-InstalledJournal $app $day -CheckReport
    foreach ($path in @($settings, "$chosen/settings.recovery.toml")) {
        $cleaned = [IO.File]::ReadAllText($path)
        if ($cleaned.Contains('api_key_dpapi') -or $cleaned.Contains('base_url') -or
            $cleaned -notmatch '(?m)^country = "JP"' -or $cleaned -notmatch '(?m)^zone = "Asia/Tokyo"' -or
            $cleaned -notmatch '(?m)^language = "fr"' -or -not $cleaned.Contains('Langue')) {
            throw "First launch did not migrate the model and preserve the region and language pack in $path"
        }
    }
    Set-InstalledDataDirectory $app $destination
    Test-InstalledJournal $app $day -Create -Title 'Migrated journal' -CheckBubble
    Test-FixtureStore source $dataDir
    Test-FixtureStore target $destination
    $migratedHash = (Get-FileHash -LiteralPath $settings).Hash
    Invoke-SilentInstaller $installer
    if ((Get-FileHash -LiteralPath $settings).Hash -ne $migratedHash) { throw 'Overlay replaced active settings' }
    Test-InstalledJournal $app $day -Title 'Migrated journal' -CheckReport
    Move-Item -LiteralPath $settings -Destination "$work/settings.saved"
    Test-InstalledJournal $app $day -Title 'Migrated journal'
    if ((Get-FileHash -LiteralPath $settings).Hash -ne $migratedHash) { throw 'Repair did not restore active settings' }
    Test-FixtureStore source $dataDir
    Test-FixtureStore target $destination
    Write-Host "Upgraded $baselineVersion to $($config.version) in $chosen. Migrated to $destination and recovered $settings."
} finally {
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $oldArguments
    if (Test-Path -LiteralPath "$chosen/uninstall.exe") {
        # Run the NSIS uninstaller in place and wait for it before removing its directory.
        Invoke-SilentInstaller "$chosen/uninstall.exe" "/S _?=$chosen"
        if (Test-Path -LiteralPath $uninstallKey) { throw 'Uninstall left the application registered' }
    }
    if (Test-Path -LiteralPath $dataFixture) {
        $resolved = (Resolve-Path -LiteralPath $dataFixture).Path
        if ((Split-Path $resolved) -ne $migrationRoot -or (Split-Path $resolved -Leaf) -notmatch '^wisenote-data-[a-f0-9]{32}$') {
            throw "Unexpected test data directory $resolved"
        }
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
    # Only delete this invocation's GUID-named temporary build and installation.
    $resolved = (Resolve-Path -LiteralPath $work).Path
    if ((Split-Path $resolved) -ne $tempRoot -or (Split-Path $resolved -Leaf) -notmatch '^wisenote-ship-[a-f0-9]{32}$') {
        throw "Unexpected test workspace $resolved"
    }
    Remove-Item -LiteralPath $resolved -Recurse -Force
    # The disposable account retains its first-launch data, like an ordinary silent uninstall.
}
