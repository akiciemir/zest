#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'zest'),
    [string]$Token = $env:GH_TOKEN,
    [switch]$FromSource
)

$ErrorActionPreference = 'Stop'
$repo = 'akiciemir/zest'
$exe = Join-Path $InstallDir 'zest.exe'

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

# Fetch before touching the running copy, so a failed download or build leaves it working.
$new = "$exe.new"
if ($FromSource) {
    $root = $PSScriptRoot
    if (-not (Test-Path (Join-Path $root 'Cargo.toml'))) {
        throw 'Cargo.toml not found next to install.ps1.'
    }
    Push-Location $root
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE." }
    } finally {
        Pop-Location
    }
    Copy-Item (Join-Path $root 'target\release\zest.exe') $new -Force
} else {
    $headers = @{}
    if ($Token) {
        $headers.Authorization = "Bearer $Token"
    }
    $url = "https://github.com/$repo/releases/latest/download/zest.exe"
    Invoke-WebRequest -Uri $url -OutFile $new -UseBasicParsing -Headers $headers
}

Get-Process zest -ErrorAction SilentlyContinue | Stop-Process -Force -PassThru | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue

$dataDir = Join-Path $env:USERPROFILE '.config\aea\.zest'
if (-not (Test-Path $dataDir)) {
    New-Item -ItemType Directory -Force -Path $dataDir | Out-Null
    $oldData = @((Join-Path $env:USERPROFILE '.zest\*'), (Join-Path $env:LOCALAPPDATA 'zest\*.json'), (Join-Path $env:LOCALAPPDATA 'zest\zest.log'))
    Move-Item -Path $oldData -Destination $dataDir -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force (Join-Path $env:USERPROFILE '.zest') -ErrorAction SilentlyContinue
}

# Windows holds the exe for a moment after the process ends. It cannot be overwritten then, but it can be renamed.
$old = "$exe.old"
if (Test-Path $exe) { Move-Item $exe $old -Force }
Move-Item $new $exe

$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if (-not (Test-Path $runKey)) { New-Item -Path $runKey | Out-Null }
Set-ItemProperty -Path $runKey -Name 'zest' -Value ('"' + $exe + '" --background')

$advanced = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'
if (-not (Test-Path $advanced)) { New-Item -Path $advanced | Out-Null }
$disabled = [string](Get-ItemProperty -Path $advanced -Name DisabledHotkeys -ErrorAction SilentlyContinue).DisabledHotkeys
$disabled = ($disabled -replace '[Ff]', '') + 'F'
Set-ItemProperty -Path $advanced -Name DisabledHotkeys -Value $disabled

Start-Process $exe -ArgumentList '--background'

Write-Host "zest installed at $exe"
Write-Host 'Press Win+F to open zest. Press Escape to hide it.'

Start-Sleep 1
Remove-Item $old -Force -ErrorAction SilentlyContinue
