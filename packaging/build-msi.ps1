# Windows PowerShell 5.1+. No downloads, elevation, WiX or third-party packager.
param([Parameter(Mandatory=$true)][string]$Version,[Parameter(Mandatory=$true)][string]$Output)
$ErrorActionPreference='Stop'
if ($Version -notmatch '^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$') {throw 'Invalid version'}
$v=[version]$Version;if($v.Major -gt 255 -or $v.Minor -gt 255 -or $v.Build -gt 65535){throw 'Version exceeds MSI limit'}
$root=Split-Path $PSScriptRoot;$app=Join-Path $root dist/SimpleCAD.exe
$out=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output);if(Test-Path $out){throw "Already exists: $out"}
$tmp=Join-Path $env:TEMP ('SimpleCAD-msi-'+[guid]::NewGuid());$null=mkdir $tmp
function method($o,$n,$a){$o.GetType().InvokeMember($n,'InvokeMethod',$null,$o,$a)}
function prop($o,$n,$a){$o.GetType().InvokeMember($n,'GetProperty',$null,$o,$a)}
function put($o,$n,$a){$o.GetType().InvokeMember($n,'SetProperty',$null,$o,$a)}
function table($name,$cols,$types,$keys,[string[]]$rows){$data=@($cols,$types,"$name|$keys")+$rows;[IO.File]::WriteAllLines("$tmp\$name.idt",[string[]]($data | ForEach-Object {$_.Replace('|',"`t")}),[Text.Encoding]::ASCII);$db.Import([string]$tmp,[string]"$name.idt")}
try {
if(!(Test-Path "$PSScriptRoot\offline\help-en.html")){throw 'Generate standalone guides with packaging/publish.py --docs-only first'}
Copy-Item $app "$tmp\appfile";Copy-Item "$PSScriptRoot\offline\help.html" "$tmp\helpfile";Copy-Item "$PSScriptRoot\offline\help-en.html" "$tmp\helpen"
Push-Location $tmp
try { [IO.File]::WriteAllLines("$tmp\cab.ddf",[string[]]@('.OPTION EXPLICIT','.Set CabinetNameTemplate=data.cab','.Set DiskDirectoryTemplate=.','.Set Cabinet=on','.Set Compress=on','.Set CompressionType=MSZIP','.Set MaxDiskSize=0','appfile','helpfile','helpen')); & "$env:SystemRoot\System32\makecab.exe" /F cab.ddf | Out-Null;if($LASTEXITCODE){throw 'makecab failed'} } finally {Pop-Location}
$wi=New-Object -ComObject WindowsInstaller.Installer;$db=method $wi OpenDatabase @("$tmp\setup.msi",3)
$upgrade='{F55FBE9F-D3F6-4466-BCB8-186B3B46635A}';$product='{A1BA3EB9-ECB2-4702-AE11-'+('{0:X2}{1:X2}{2:X8}' -f $v.Major,$v.Minor,$v.Build)+'}';$null=[guid]::Parse($product)
table Property 'Property|Value' 's72|l0' Property @("ProductCode|$product","UpgradeCode|$upgrade","ProductVersion|$Version",'ProductLanguage|1033','ProductName|SimpleCAD','Manufacturer|SimpleCAD','ARPNOMODIFY|1','ARPNOREPAIR|1','ARPPRODUCTICON|SimpleCAD.ico','ARPURLINFOABOUT|https://www.nexsys.nl/simplecad/','SecureCustomProperties|PREVIOUS;NEWER')
table Directory 'Directory|Directory_Parent|DefaultDir' 's72|S72|l255' Directory @('TARGETDIR||SourceDir','LocalAppDataFolder|TARGETDIR|.','ProgramsDir|LocalAppDataFolder|Programs','INSTALLDIR|ProgramsDir|SimpleCAD','ProgramMenuFolder|TARGETDIR|.')
table Component 'Component|ComponentId|Directory_|Attributes|Condition|KeyPath' 's72|S38|s72|i2|S255|S72' Component @('App|{357369FE-67AF-4776-B149-B8868C97E073}|INSTALLDIR|256||appfile','Help|{F1211708-C46C-4AE7-9C5D-B8BD041C614F}|INSTALLDIR|256||helpfile','HelpEn|{A6D8414E-8244-4EFD-9BF1-50121B4F8EAE}|INSTALLDIR|256||helpen','OpenWith|{5E6F71C8-8868-4EDB-96E7-B74F48153F60}|INSTALLDIR|260||ProjectName','LegacyDefault|{ECF0489F-7DAA-4ADF-AD87-CBED2F083185}|INSTALLDIR|260|LEGACYHANDLER="SimpleCAD.Project" OR (NOT LEGACYHANDLER AND NOT MACHINELEGACY)|LegacyHandler')
table Feature 'Feature|Feature_Parent|Title|Description|Display|Level|Directory_|Attributes' 's38|S38|L64|L255|I2|i2|S72|i2' Feature @('Main||SimpleCAD||1|1|INSTALLDIR|0')
table FeatureComponents 'Feature_|Component_' 's38|s72' 'Feature_|Component_' @('Main|App','Main|Help','Main|HelpEn','Main|OpenWith','Main|LegacyDefault')
table File 'File|Component_|FileName|FileSize|Version|Language|Attributes|Sequence' 's72|s72|l255|i4|S72|S20|I2|i4' File @("appfile|App|SimpleCAD.exe|$((Get-Item $app).Length)|||512|1","helpfile|Help|help.html|$((Get-Item "$tmp\helpfile").Length)|||512|2","helpen|HelpEn|help-en.html|$((Get-Item "$tmp\helpen").Length)|||512|3")
table Media 'DiskId|LastSequence|DiskPrompt|Cabinet|VolumeLabel|Source' 'i2|i4|L64|S255|S32|S72' DiskId @('1|3||#data.cab||')
table Shortcut 'Shortcut|Directory_|Name|Component_|Target|Arguments|Description|Hotkey|Icon_|IconIndex|ShowCmd|WkDir' 's72|s72|l128|s72|s72|S255|L255|I2|S72|I2|I2|S72' Shortcut @('AppShortcut|ProgramMenuFolder|SimpleCAD|App|[#appfile]||||SimpleCAD.ico|0|1|INSTALLDIR')
# Register only this user's application and Open With values. Never write .scad's
# default value, any other application's ProgID, or Explorer's UserChoice hash.
table Registry 'Registry|Root|Key|Name|Value|Component_' 's72|i2|l255|L255|L0|s72' Registry @(
 'ProjectName|1|Software\Classes\SimpleCAD.Project||SimpleCAD-project|OpenWith',
 'ProjectIcon|1|Software\Classes\SimpleCAD.Project\DefaultIcon||"[#appfile]",0|OpenWith',
 'ProjectCommand|1|Software\Classes\SimpleCAD.Project\shell\open\command||"[#appfile]" "%1"|OpenWith',
 'ScadChoice|1|Software\Classes\.scad\OpenWithProgids|SimpleCAD.Project|#x|OpenWith',
 'LegacyChoice|1|Software\Classes\.scadje\OpenWithProgids|SimpleCAD.Project|#x|OpenWith',
 'LegacyHandler|1|Software\Classes\.scadje||SimpleCAD.Project|LegacyDefault')
table Signature 'Signature|FileName|MinVersion|MaxVersion|MinSize|MaxSize|MinDate|MaxDate|Languages' 's72|s255|S20|S20|I4|I4|I4|I4|S255' Signature @()
table RegLocator 'Signature_|Root|Key|Name|Type' 's72|i2|s255|S255|I2' Signature_ @('ExistingLegacy|1|Software\Classes\.scadje||18','MachineLegacy|2|Software\Classes\.scadje||18')
table AppSearch 'Property|Signature_' 's72|s72' 'Property|Signature_' @('LEGACYHANDLER|ExistingLegacy','MACHINELEGACY|MachineLegacy')
table Icon 'Name|Data' 's72|v0' Name @()
$iv=method $db OpenView @('INSERT INTO `Icon` (`Name`,`Data`) VALUES (?,?)');$ir=method $wi CreateRecord @(2);put $ir StringData @(1,'SimpleCAD.ico');$null=method $ir SetStream @(2,"$root\assets\branding\favicon.ico");$null=method $iv Execute @($ir);$null=method $iv Close @();$ir=$null;$iv=$null
table Upgrade 'UpgradeCode|VersionMin|VersionMax|Language|Attributes|Remove|ActionProperty' 's38|S20|S20|S255|i4|S255|s72' 'UpgradeCode|VersionMin|VersionMax|Language|Attributes' @("$upgrade||$Version||0||PREVIOUS","$upgrade|$Version|||2||NEWER")
table LaunchCondition 'Condition|Description' 's255|l255' Condition @('Installed OR NOT NEWER|A newer SimpleCAD version is already installed.')
$seq=@('FindRelatedProducts||25','AppSearch||50','LaunchConditions||100','CostInitialize||800','FileCost||900','CostFinalize||1000','InstallValidate||1400','InstallInitialize||1500','RemoveExistingProducts|PREVIOUS|1510','ProcessComponents||1600','UnpublishFeatures||1800','RemoveRegistryValues||2600','RemoveShortcuts||3200','RemoveFiles||3500','InstallFiles||4000','CreateShortcuts||4500','WriteRegistryValues||5000','RegisterUser||6000','RegisterProduct||6100','PublishFeatures||6300','PublishProduct||6400','InstallFinalize||6600'); table InstallExecuteSequence 'Action|Condition|Sequence' 's72|S255|I2' Action $seq
$view=method $db OpenView @('INSERT INTO `_Streams` (`Name`,`Data`) VALUES (?,?)');$rec=method $wi CreateRecord @(2);put $rec StringData @(1,'data.cab');$null=method $rec SetStream @(2,"$tmp\data.cab");$null=method $view Execute @($rec);$null=method $view Close @()
$si=prop $db SummaryInformation @(20);foreach($kv in @(@(2,'Installation Database'),@(3,'SimpleCAD'),@(4,'SimpleCAD'),@(7,'x64;1033'),@(9,([guid]::NewGuid().ToString('B').ToUpper())),@(14,500),@(15,10))){put $si Property $kv};$null=method $si Persist @();$null=method $db Commit @();$db=$null;$si=$null;$view=$null;$rec=$null;$wi=$null;[GC]::Collect();[GC]::WaitForPendingFinalizers();Copy-Item "$tmp\setup.msi" $out
} finally {Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue}
