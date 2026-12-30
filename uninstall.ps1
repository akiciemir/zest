#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'zest'),
    [switch]$KeepConfig
)

$ErrorActionPreference = 'Stop'

Get-Process zest -ErrorAction SilentlyContinue | Stop-Process -Force -PassThru | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue

$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
Remove-ItemProperty -Path $runKey -Name 'zest' -ErrorAction SilentlyContinue

$advanced = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'
$disabled = [string](Get-ItemProperty -Path $advanced -Name DisabledHotkeys -ErrorAction SilentlyContinue).DisabledHotkeys
$disabled = $disabled -replace '[Ff]', ''
if ($disabled) {
    Set-ItemProperty -Path $advanced -Name DisabledHotkeys -Value $disabled
} else {
    Remove-ItemProperty -Path $advanced -Name DisabledHotkeys -ErrorAction SilentlyContinue
}

$exe = Join-Path $InstallDir 'zest.exe'
# Windows holds the exe for a moment after the process ends.
for ($i = 0; (Test-Path $exe) -and $i -lt 20; $i++) {
    Remove-Item -Force $exe -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 100
}
if ($InstallDir.TrimEnd('\') -eq (Join-Path $env:LOCALAPPDATA 'zest')) {
    Remove-Item -Recurse -Force $InstallDir -ErrorAction SilentlyContinue
} else {
    # A custom folder may hold files that are not zest's.
    Remove-Item -Force "$exe.new", "$exe.old" -ErrorAction SilentlyContinue
    if ((Test-Path $InstallDir) -and -not (Get-ChildItem $InstallDir -Force)) { Remove-Item $InstallDir }
}
if (Test-Path $exe) { throw "$exe could not be deleted. Close zest and run this script again." }

if (-not $KeepConfig) {
    Remove-Item -Recurse -Force (Join-Path $env:USERPROFILE '.config\aea\.zest') -ErrorAction SilentlyContinue
}

Write-Host 'zest removed.'
