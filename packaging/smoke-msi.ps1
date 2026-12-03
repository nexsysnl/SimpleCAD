# Destructive only to THIS test installation; refuse to touch an existing install.
param([Parameter(Mandatory=$true)][string]$Installer)
$ErrorActionPreference='Stop';$root=Split-Path $PSScriptRoot;$msi=(Resolve-Path $Installer).Path
$dir=Join-Path $env:LOCALAPPDATA 'Programs\SimpleCAD';$shortcut=Join-Path ([Environment]::GetFolderPath('Programs')) 'SimpleCAD.lnk'
$wi=New-Object -ComObject WindowsInstaller.Installer
if((Test-Path $dir) -or (Test-Path $shortcut) -or @($wi.RelatedProducts('{F55FBE9F-D3F6-4466-BCB8-186B3B46635A}') | Where-Object {$_}).Count){throw 'Existing SimpleCAD installation; use a clean account.'}
function msi($op){$log=Join-Path $env:TEMP "simplecad-$($op.Substring(1))-smoke.log";$p=Start-Process msiexec.exe -ArgumentList "$op `"$msi`" /qn /norestart /l*v `"$log`"" -PassThru -Wait;if($p.ExitCode){throw "msiexec $op exit $($p.ExitCode): $log"}}
msi '/i'
try{if(!(Test-Path $shortcut) -or !(Test-Path "$dir/help.html")){throw 'Missing shortcut or offline help'};if((Get-FileHash "$dir/SimpleCAD.exe").Hash -ne (Get-FileHash "$root/dist/SimpleCAD.exe").Hash){throw 'Payload mismatch'};$p=Start-Process "$dir/SimpleCAD.exe" -PassThru;try{$null=$p.WaitForInputIdle(12000);Start-Sleep -Milliseconds 750;$p.Refresh();if(!$p.Responding -or $p.MainWindowTitle -ne 'SimpleCAD'){throw 'Launch failed'}}finally{if(!$p.HasExited){Stop-Process -Id $p.Id -Force;$p.WaitForExit()}}}finally{msi '/x'}
if((Test-Path "$dir/SimpleCAD.exe") -or (Test-Path $shortcut)){throw 'Uninstall incomplete'};'Installed per user; verified payload, offline help, shortcut, launch and uninstall.'
