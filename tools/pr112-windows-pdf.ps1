param([Parameter(Mandatory)][ValidateSet('Prepare','Verify')][string]$Mode)

$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:GITHUB_REPOSITORY -ne 'MrAdo88/ArnetOs-E-commerce-edition') {
  throw 'Uitsluitend voor het tijdelijke PR112-runnerprofiel'
}
if (-not $env:BEWIJS -or -not $env:ARNET_TEST_OPEN) { throw 'Ontbrekende proefconfiguratie' }
$stateFile = Join-Path $env:BEWIJS 'pdf-browser-windows.json'
if ($Mode -eq 'Prepare') {
  $existing = @(Get-Process -Name msedge -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0)
  if ($existing.Count) { throw 'Er bestaat al een zichtbaar browservenster vóór de geïsoleerde PDF-proef' }
  $edge = Join-Path ${env:ProgramFiles(x86)} 'Microsoft/Edge/Application/msedge.exe'
  # This GUI is the acceptance subject and must be visible in its screenshot.
  # No authentication dialog, default association, policy or debugging port is changed.
  Start-Process -FilePath $edge -ArgumentList '--no-first-run','--no-default-browser-check','about:blank' -WindowStyle Normal | Out-Null
  $deadline = [DateTime]::UtcNow.AddSeconds(45)
  do {
    $windows = @(Get-Process -Name msedge -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0)
    if ($windows.Count -gt 1) { throw 'Meer dan één browservenster vóór het openen van de factuur' }
    if ($windows.Count -eq 1) { break }
    Start-Sleep -Milliseconds 500
  } while ([DateTime]::UtcNow -lt $deadline)
  if ($windows.Count -ne 1) { throw 'Geen zichtbaar native Edge-venster' }
  if (-not $windows[0].Path.Equals($edge,[StringComparison]::OrdinalIgnoreCase)) { throw 'Onverwacht browser-executable' }
  @{ pid=$windows[0].Id; exe=$edge; initialTitle=$windows[0].MainWindowTitle;
     fixture=[IO.Path]::GetFullPath($env:ARNET_TEST_OPEN); sha256=(Get-FileHash -LiteralPath $env:ARNET_TEST_OPEN -Algorithm SHA256).Hash } |
    ConvertTo-Json | Set-Content -LiteralPath $stateFile
  exit 0
}

$state = Get-Content -LiteralPath $stateFile -Raw | ConvertFrom-Json
$expected = [IO.Path]::GetFullPath($env:ARNET_TEST_OPEN)
if (-not $expected.EndsWith('.pdf',[StringComparison]::OrdinalIgnoreCase) -or $expected -ne $state.fixture) { throw 'Onverwachte PDF-fixture' }
if ((Get-FileHash -LiteralPath $expected -Algorithm SHA256).Hash -ne $state.sha256) { throw 'De fixture is na voorbereiding gewijzigd' }
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$editCondition = New-Object System.Windows.Automation.PropertyCondition(
  [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
  [System.Windows.Automation.ControlType]::Edit)
function Get-ExactFixtureAddress($processWindow) {
  $root = [System.Windows.Automation.AutomationElement]::FromHandle($processWindow.MainWindowHandle)
  if ($root.Current.ProcessId -ne $processWindow.Id) { throw 'Venster hoort niet bij het vastgelegde proces' }
  # PDF metadata may replace the filename in the native title. Read only
  # non-password Edit controls; retain nothing except the exact fixture URL.
  foreach ($edit in $root.FindAll([System.Windows.Automation.TreeScope]::Descendants,$editCondition)) {
    try {
      if ($edit.Current.IsPassword) { continue }
      $value = $edit.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value
      $uri = [Uri]::new($value,[UriKind]::RelativeOrAbsolute)
      if ($uri.IsAbsoluteUri -and $uri.IsFile -and
          [IO.Path]::GetFullPath($uri.LocalPath).Equals($expected,[StringComparison]::OrdinalIgnoreCase)) {
        return $value
      }
    } catch { continue }
  }
  return $null
}
$deadline = [DateTime]::UtcNow.AddSeconds(45)
do {
  $matchedAddress = $null
  $viewer = Get-Process -Id $state.pid
  $viewer.Refresh()
  if (-not $viewer.Path.Equals($state.exe,[StringComparison]::OrdinalIgnoreCase)) { throw 'Browseridentiteit gewijzigd' }
  if ($viewer.MainWindowHandle -ne 0) { $matchedAddress = Get-ExactFixtureAddress $viewer }
  if ($matchedAddress -and $viewer.MainWindowTitle -ne $state.initialTitle) { break }
  Start-Sleep -Milliseconds 500
} while ([DateTime]::UtcNow -lt $deadline)
if (-not $matchedAddress -or $viewer.MainWindowTitle -eq $state.initialTitle) {
  throw 'PDF-routing NOT_VERIFIED: geen exacte fixture-URL in het vastgelegde native browservenster'
}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class PR112PdfWindow {
  [DllImport("user32.dll")] public static extern bool ShowWindowAsync(IntPtr window, int command);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
}
'@
[void][PR112PdfWindow]::ShowWindowAsync($viewer.MainWindowHandle,9)
[void][PR112PdfWindow]::SetForegroundWindow($viewer.MainWindowHandle)
Start-Sleep 5
$viewer.Refresh()
$matchedAddress = Get-ExactFixtureAddress $viewer
if (-not $matchedAddress) { throw 'Het exacte factuurpad is vóór de screenshot gewijzigd' }
if ([PR112PdfWindow]::GetForegroundWindow() -ne $viewer.MainWindowHandle) { throw 'Het factuurvenster staat niet op de voorgrond' }
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
$bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$bitmap = New-Object System.Drawing.Bitmap $bounds.Width,$bounds.Height
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
try {
  $graphics.CopyFromScreen($bounds.Location,[System.Drawing.Point]::Empty,$bounds.Size)
  $bitmap.Save((Join-Path $env:BEWIJS 'pdf-windows.png'))
} finally { $graphics.Dispose(); $bitmap.Dispose() }
@{ status='ROUTING_PASS'; pid=$viewer.Id; title=$viewer.MainWindowTitle; file=$expected;
   addressBar=$matchedAddress; sha256=$state.sha256; windowHandle=$viewer.MainWindowHandle.ToInt64(); visualReview='REQUIRED' } |
  ConvertTo-Json | Set-Content -LiteralPath (Join-Path $env:BEWIJS 'pdf-viewer-windows.json')
