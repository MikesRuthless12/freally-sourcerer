<#
  install-release.ps1 - install a Freally Sourcerer release on this Windows machine
  (THE PHASE CLOSEOUT step 6: "the release app installed where it is used").

    npm run app:install                                   the version in Cargo.toml
    powershell -File scripts/install-release.ps1 -Version 0.24.0
    powershell -File scripts/install-release.ps1 -WhatIf  say what it would do; change nothing

  Freally Takelight's install-release.ps1, for an app's installer:

  - It VERIFIES every file in target\release-app\<x.y.z>\ against SHA256SUMS.txt
    before anything else, and refuses a file the sums do not list.
  - It SELF-ELEVATES: run as an ordinary user, it checks the release first, then
    re-launches itself as Administrator (Start-Process -Verb RunAs) and waits.
    The UAC prompt is the only interaction, and it is the owner's to click.
    Declined: nothing changed, exit 1223.
  - It REMOVES EVERY OLDER COPY first: each installed Freally Sourcerer (and the
    one that shipped as plain "Freally", io.mikeweaver.freally, up to 0.23.2) is
    uninstalled with its own uninstaller, silently, after the app and its indexer
    are closed. The index and the settings are the person's: an uninstaller
    leaves them, and so does this.
  - It INSTALLS the release's NSIS installer silently (/S): the app, the indexer
    and the freally command, as the release build bundles them.
  - It writes install.log into the release folder, and exits 0 only if every step
    succeeded.

  Windows PowerShell 5.1: no ??, ?., && or || in here.
#>
param(
  [string]$Version,
  [string]$ReleaseDir,
  [switch]$WhatIf,
  [switch]$Elevated,
  # Set by the window that asked for elevation: the SHA-256 of the SHA256SUMS.txt
  # it checked. The elevated run installs against those sums and no others.
  [string]$SumsHash
)

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false } catch { }

$Name = 'Freally Sourcerer'
# What an installed copy is called in Windows' list of programs: this name, or
# the old one releases up to 0.23.2 used beside it.
$Names = @('Freally Sourcerer', 'Freally')
# Sourcerer's programs, closed by name. ⛔ Never 'freally-ui' by name alone: it was Sourcerer's up
# to 0.23.2 and Freally File Manager's until its own rename (2026-11-18), so a freally-ui may be
# either app's (an older Sourcerer's is closed below, from its own install folder only).
$Processes = @('freally-sourcerer', 'freally-indexd')
$RepoRoot = Split-Path -Parent $PSScriptRoot

$script:Lines = New-Object System.Collections.Generic.List[string]
function Say([string]$Line) {
  Write-Host $Line
  $script:Lines.Add(('{0}  {1}' -f (Get-Date -Format 's'), $Line))
}
function Save-Log {
  if ($WhatIf -or -not $script:LogPath) { return }
  try { [System.IO.File]::WriteAllLines($script:LogPath, $script:Lines, (New-Object System.Text.UTF8Encoding $false)) }
  catch { Write-Host "install-release: could not write $($script:LogPath): $($_.Exception.Message)" }
}
function Fail([string]$Line, [int]$Code = 1) {
  Say "install-release: $Line"
  Save-Log
  exit $Code
}

# ---- what to install, from where -----------------------------------------------------

if (-not $Version) {
  $toml = Get-Content -LiteralPath (Join-Path $RepoRoot 'Cargo.toml') -Raw
  if ($toml -match '(?ms)^\[workspace\.package\]\s*$.*?^version\s*=\s*"([^"]+)"') { $Version = $Matches[1] }
}
if ($Version -notmatch '^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$') { Fail "'$Version' is not a version like 0.24.0" 2 }
if (-not $ReleaseDir) { $ReleaseDir = Join-Path $RepoRoot "target\release-app\$Version" }
$ReleaseDir = [System.IO.Path]::GetFullPath($ReleaseDir).TrimEnd('\')
if (-not (Test-Path -LiteralPath $ReleaseDir -PathType Container)) {
  Fail "there is no release folder $ReleaseDir - run npm run release:local first"
}
if (-not $WhatIf) {
  $script:LogPath = Join-Path $ReleaseDir 'install.log'
  if (-not $Elevated -and (Test-Path -LiteralPath $script:LogPath)) { Remove-Item -LiteralPath $script:LogPath -Force }
}

# ---- 1. verify, before anything else (and before any UAC prompt) ---------------------

function Get-Sha256([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant() }

Say "install-release: $Name $Version from $ReleaseDir"
$sumsFile = Join-Path $ReleaseDir 'SHA256SUMS.txt'
if (-not (Test-Path -LiteralPath $sumsFile -PathType Leaf)) { Fail 'SHA256SUMS.txt is missing - nothing was changed' }
$bytes = [System.IO.File]::ReadAllBytes($sumsFile)
$sha = [System.Security.Cryptography.SHA256]::Create()
$sumsRead = -join ($sha.ComputeHash($bytes) | ForEach-Object { $_.ToString('x2') })
if ($SumsHash -and $sumsRead -ne $SumsHash.ToLowerInvariant()) { Fail 'SHA256SUMS.txt changed after it was checked, before the UAC prompt - nothing was changed' }
$listed = @{}
foreach ($line in ([System.Text.Encoding]::UTF8.GetString($bytes) -split "`r?`n")) {
  if ($line.Trim() -eq '') { continue }
  if ($line -notmatch '^([0-9a-f]{64})  ([^\\:]+)$' -or $Matches[2].Split('/') -contains '..') { Fail "SHA256SUMS.txt has a line that is not '<sha256>  <path inside the release>' - nothing was changed" }
  $listed[$Matches[2]] = $Matches[1]
}
foreach ($item in (Get-ChildItem -LiteralPath $ReleaseDir -Recurse -Force -File)) {
  $relative = $item.FullName.Substring($ReleaseDir.Length + 1) -replace '\\', '/'
  if ($relative -eq 'SHA256SUMS.txt' -or $relative -eq 'install.log') { continue }
  if (-not $listed.ContainsKey($relative)) { Fail "$relative is not in SHA256SUMS.txt - nothing was changed" }
  if ((Get-Sha256 $item.FullName) -ne $listed[$relative]) { Fail "$relative does not match its checksum - nothing was changed" }
}
$setup = @(Get-ChildItem -LiteralPath $ReleaseDir -File -Filter '*-setup.exe')
if ($setup.Count -ne 1) { Fail "the release holds $($setup.Count) NSIS installers (*-setup.exe), not one - nothing was changed" }
Say "install-release: every file matches SHA256SUMS.txt; installer $($setup[0].Name)"

# ---- 2. elevate: the one UAC prompt --------------------------------------------------

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $WhatIf -and -not $isAdmin) {
  if ($Elevated) { Fail 'still not running as Administrator after the UAC prompt - nothing was changed' }
  function Quote([string]$Value) { return '"' + ($Value -replace '(\\+)$', '$1$1') + '"' }
  $relaunch = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Quote $PSCommandPath),
    '-Version', (Quote $Version), '-ReleaseDir', (Quote $ReleaseDir), '-SumsHash', $sumsRead, '-Elevated') -join ' '
  Write-Host 'install-release: asking Windows for permission to remove the older copies and install (UAC)...'
  try {
    $child = Start-Process -FilePath (Get-Process -Id $PID).Path -Verb RunAs -ArgumentList $relaunch -Wait -PassThru
  } catch {
    Write-Host 'Install cancelled at the UAC prompt - nothing was changed.'
    exit 1223
  }
  $log = Join-Path $ReleaseDir 'install.log'
  if (Test-Path -LiteralPath $log) { Get-Content -LiteralPath $log -Encoding UTF8 | ForEach-Object { Write-Host ($_ -replace '^\S+  ', '') } }
  else { Write-Host 'install-release: the elevated install wrote no install.log' }
  exit $child.ExitCode
}

# ---- 3. the older copies ---------------------------------------------------------------

$roots = @(
  'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall',
  'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall',
  'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall'
)
$older = @()
foreach ($root in $roots) {
  if (-not (Test-Path $root)) { continue }
  foreach ($key in (Get-ChildItem $root -ErrorAction SilentlyContinue)) {
    $p = Get-ItemProperty $key.PSPath -ErrorAction SilentlyContinue
    if ($p -and $Names -contains $p.DisplayName) { $older += , $p }
  }
}
$prefix = ''
if ($WhatIf) { $prefix = 'would ' }
foreach ($copy in $older) { Say "install-release: ${prefix}uninstall $($copy.DisplayName) $($copy.DisplayVersion) ($($copy.PSChildName))" }
Say "install-release: ${prefix}install $($setup[0].Name) silently"
if ($WhatIf) {
  Say 'install-release: -WhatIf: nothing was changed.'
  exit 0
}

foreach ($name in $Processes) {
  foreach ($running in @(Get-Process -Name $name -ErrorAction SilentlyContinue)) {
    Say "install-release: closing $name ($($running.Id))"
    Stop-Process -Id $running.Id -Force -ErrorAction SilentlyContinue
  }
}
# An older copy (up to 0.23.2) ran as freally-ui: closed only where it runs from that copy's own
# install folder, never another app's freally-ui.
$folders = @($older | ForEach-Object { $_.InstallLocation } | Where-Object { $_ } | ForEach-Object { $_.TrimEnd('\') + '\' })
foreach ($running in @(Get-Process -Name 'freally-ui' -ErrorAction SilentlyContinue)) {
  $path = $running.Path
  if ($path -and @($folders | Where-Object { $path.StartsWith($_, [StringComparison]::OrdinalIgnoreCase) }).Count -gt 0) {
    Say "install-release: closing the older copy's freally-ui ($($running.Id))"
    Stop-Process -Id $running.Id -Force -ErrorAction SilentlyContinue
  }
}
Start-Sleep -Milliseconds 500

foreach ($copy in $older) {
  $line = $copy.QuietUninstallString
  if (-not $line) { $line = $copy.UninstallString }
  if (-not $line) { Fail "$($copy.DisplayName) $($copy.DisplayVersion) has no uninstaller - remove it from Settings, Apps, then run this again" }
  # This half runs elevated, and HKCU's uninstall keys can be written by any process of the
  # user: nothing from them runs unless it is what it says (Gemini's review, S-27).
  if ($line -match '(?i)msiexec') {
    $code = $copy.PSChildName
    if ($code -notmatch '^\{[0-9A-Fa-f-]{36}\}$') { Fail "$($copy.DisplayName) $($copy.DisplayVersion)'s product code is not a GUID - remove it from Settings, Apps, then run this again" }
    $run = Start-Process -FilePath 'msiexec.exe' -ArgumentList "/x $code /qn /norestart" -Wait -PassThru
  } else {
    # An NSIS uninstaller, quoted or not, run silently: only from the copy's own install
    # folder, under Program Files.
    $exe = $line
    if ($line -match '^"([^"]+)"') { $exe = $Matches[1] }
    $under = @($env:ProgramFiles, ${env:ProgramFiles(x86)}) | Where-Object { $_ } | ForEach-Object { $_.TrimEnd('\') + '\' }
    $ownFolder = "$($copy.InstallLocation)".Trim('"').TrimEnd('\') + '\'
    $inProgramFiles = @($under | Where-Object { $ownFolder.StartsWith($_, [StringComparison]::OrdinalIgnoreCase) }).Count -gt 0
    if (-not ($inProgramFiles -and (Test-Path -LiteralPath $exe -PathType Leaf) -and $exe.StartsWith($ownFolder, [StringComparison]::OrdinalIgnoreCase))) {
      Fail "$($copy.DisplayName) $($copy.DisplayVersion)'s uninstaller is not in its install folder under Program Files - remove it from Settings, Apps, then run this again"
    }
    $run = Start-Process -FilePath $exe -ArgumentList '/S' -Wait -PassThru
  }
  if ($run.ExitCode -ne 0) { Fail "uninstalling $($copy.DisplayName) $($copy.DisplayVersion) failed (exit $($run.ExitCode))" }
  Say "install-release: uninstalled $($copy.DisplayName) $($copy.DisplayVersion)"
}

# ---- 4. the new one ----------------------------------------------------------------------

$run = Start-Process -FilePath $setup[0].FullName -ArgumentList '/S' -Wait -PassThru
if ($run.ExitCode -ne 0) { Fail "the installer failed (exit $($run.ExitCode))" }
Say "install-release: $Name $Version installed"
Save-Log
exit 0
