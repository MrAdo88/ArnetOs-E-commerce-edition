# Isolated Windows GitHub runner only: drive the real native Open dialog.
param([Parameter(Mandatory=$true)][string]$WindowTitle,[Parameter(Mandatory=$true)][string]$FilePath)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms
if (-not (Test-Path -LiteralPath $FilePath -PathType Leaf)) { throw "Fixture missing: $FilePath" }
$wsh=New-Object -ComObject WScript.Shell
$seen=$false
for ($i=0; $i -lt 120; $i++) {
  if ($wsh.AppActivate($WindowTitle)) { $seen=$true; break }
  Start-Sleep -Milliseconds 250
}
if (-not $seen) { throw "Native Windows file dialog did not open: $WindowTitle" }
Start-Sleep -Milliseconds 400
[System.Windows.Forms.Clipboard]::SetText($FilePath)
[System.Windows.Forms.SendKeys]::SendWait('%n')
Start-Sleep -Milliseconds 150
[System.Windows.Forms.SendKeys]::SendWait('^a')
[System.Windows.Forms.SendKeys]::SendWait('^v')
Start-Sleep -Milliseconds 150
[System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
Write-Output "Selected official fixture through native file dialog"
