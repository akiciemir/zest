#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'zest'),
    [switch]$KeepConfig
)

$ErrorActionPreference = 'Stop'

Get-Process zest -ErrorAction SilentlyContinue | Stop-Process -Force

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

Remove-Item -Recurse -Force $InstallDir -ErrorAction SilentlyContinue
if (-not $KeepConfig) {
    Remove-Item -Recurse -Force (Join-Path $env:USERPROFILE '.config\aea\.zest') -ErrorAction SilentlyContinue
}

Write-Host 'zest removed.'
