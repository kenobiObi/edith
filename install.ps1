<#
 Installs edith and creates the `edith` command on Windows (PowerShell).

   .\install.ps1              install for the current user
   .\install.ps1 -Uninstall   uninstall
   .\install.ps1 -KeepBuild   keep the build files (target\) after installing

 If script execution is blocked:
   powershell -ExecutionPolicy Bypass -File .\install.ps1
#>
param([switch]$Uninstall, [switch]$KeepBuild)

$ErrorActionPreference = 'Stop'
$InstallDir = Join-Path $env:LOCALAPPDATA 'edith'
$Dest = Join-Path $InstallDir 'edith.exe'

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
    Write-Host "✔ PATH nettoyé. (Configuration éventuelle : %APPDATA%\edith)"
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
Copy-Item -Force 'target\release\edith.exe' $Dest
Write-Host "✔ Installé : $Dest"

$cur = [Environment]::GetEnvironmentVariable('Path', 'User')
$already = $cur -and ($cur.Split(';') | Where-Object { $_.TrimEnd('\') -eq $InstallDir.TrimEnd('\') })
if (-not $already) {
    $new = if ($cur) { "$cur;$InstallDir" } else { $InstallDir }
    [Environment]::SetEnvironmentVariable('Path', $new, 'User')
    Write-Host "✔ $InstallDir ajouté au PATH utilisateur."
}
# Cleanup: remove what is no longer needed to run the editor
# (the installed .exe is standalone, so build files and optionally the sources can go)
$SrcDir = $PSScriptRoot
$RemoveSrc = $false
if (-not $KeepBuild) {
    Remove-Item -Recurse -Force (Join-Path $SrcDir 'target') -ErrorAction SilentlyContinue
    Write-Host "✔ Fichiers de compilation supprimés (target\)."

    # Safety: only offer to delete the folder if it really is the edith project
    $cargoToml = Join-Path $SrcDir 'Cargo.toml'
    $isProject = (Test-Path $cargoToml) -and (Select-String -Path $cargoToml -Pattern '^name = "edith"' -Quiet)
    if ($isProject -and ($SrcDir.TrimEnd('\') -ne $env:USERPROFILE.TrimEnd('\'))) {
        if (Test-Path (Join-Path $SrcDir '.git')) {
            Write-Host "ℹ Dossier source conservé (dépôt git détecté)."
        } else {
            $rep = Read-Host "  Supprimer aussi le dossier source ($SrcDir) ? [o/N]"
            if ($rep -match '^[oOyY]') { $RemoveSrc = $true }
        }
    }
}

Write-Host ""
Write-Host "Terminé ! Ouvre un NOUVEAU terminal puis essaie :  edith fichier.rs"

# Must stay the last command: the script itself lives in the folder being removed
if ($RemoveSrc) {
    Set-Location $env:USERPROFILE
    Remove-Item -Recurse -Force $SrcDir
    Write-Host "✔ Dossier source supprimé."
}
