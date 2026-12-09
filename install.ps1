<#
 Installs MarvEdit and creates the `xedit` command on Windows (PowerShell).

   .\install.ps1              install for the current user
   .\install.ps1 -Uninstall   uninstall

 If script execution is blocked:
   powershell -ExecutionPolicy Bypass -File .\install.ps1
#>
param([switch]$Uninstall)

$ErrorActionPreference = 'Stop'
$InstallDir = Join-Path $env:LOCALAPPDATA 'xedit'
$Dest = Join-Path $InstallDir 'xedit.exe'

function Remove-FromUserPath($dir) {
    $cur = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not $cur) { return }
    $parts = $cur.Split(';') | Where-Object { $_ -and ($_.TrimEnd('\') -ne $dir.TrimEnd('\')) }
    [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User')
}

if ($Uninstall) {
    if (Test-Path $InstallDir) { Remove-Item -Recurse -Force $InstallDir; Write-Host "✔ $InstallDir supprimé." }
    else { Write-Host "Rien à supprimer." }
    Remove-FromUserPath $InstallDir
    Write-Host "✔ PATH nettoyé. (Configuration éventuelle : %APPDATA%\marvedit)"
    exit 0
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "✘ Rust (cargo) est introuvable." -ForegroundColor Red
    Write-Host "  Installe-le depuis https://rustup.rs puis relance ce script dans un nouveau terminal."
    exit 1
}

Set-Location $PSScriptRoot
Write-Host "▶ Compilation (release)…"
cargo build --release
if ($LASTEXITCODE -ne 0) { Write-Host "✘ La compilation a échoué." -ForegroundColor Red; exit 1 }

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Copy-Item -Force 'target\release\marvedit.exe' $Dest
Write-Host "✔ Installé : $Dest"

$cur = [Environment]::GetEnvironmentVariable('Path', 'User')
$already = $cur -and ($cur.Split(';') | Where-Object { $_.TrimEnd('\') -eq $InstallDir.TrimEnd('\') })
if (-not $already) {
    $new = if ($cur) { "$cur;$InstallDir" } else { $InstallDir }
    [Environment]::SetEnvironmentVariable('Path', $new, 'User')
    Write-Host "✔ $InstallDir ajouté au PATH utilisateur."
}
Write-Host ""
Write-Host "Terminé ! Ouvre un NOUVEAU terminal puis essaie :  xedit fichier.rs"
