# Publiceren op https://www.nexsys.nl/simplecad/

1. Pak `dist/SimpleCAD-website.zip` lokaal uit. Upload de **inhoud**, niet de zip of een extra map `website`, naar de map die op `/simplecad/` uitkomt. Er is geen PHP, database of build op de server nodig.
2. Zet eerst `downloads/`, `examples/` en `assets/` online, daarna de HTML-bestanden in `en/` en in de hoofdmap (`index.html`, `help.html`, `lessons.html`, `privacy.html`), als laatste `update.json`. Vervang JSON bij voorkeur via tijdelijke naam + hernoemen. Serveer alles rechtstreeks via HTTPS. Laat `update.json` niet langdurig cachen (`Cache-Control: no-cache`), gebruik `application/json`. Sta `.msi` toe als download (`application/octet-stream`, niet een HTML-foutpagina).
3. Open de site en hulp op telefoon en laptop. Download de MSI, vergelijk de SHA-256 van de gedownloade bytes (`Get-FileHash .\SimpleCAD-0.1.0-win-x64.msi`) met `update.json`. Test op een standaardaccount. Er is geen Authenticode-handtekening; voor distributie op beheerde scholen is ondertekenen met een eigen code-signingcertificaat aanbevolen. Omzeil geen SmartScreen/IT-beleid.
4. Gebruik de installer eenmalig voor gebruikers van de oude losse exe. De oude exe heeft zelf nog geen updatecontrole. De installer installeert in `%LOCALAPPDATA%\Programs\SimpleCAD`, met snelkoppeling in Start en `help.html` in de installatiemap. Verwijderen kan via Windows Instellingen → Apps. Persoonlijke projecten worden niet tijdens installatie of verwijderen opgezocht of aangepast.

`dist/` en `website/downloads/` zijn lokale releasebestanden, geen Git-bronnen. Na een schone clone: voor een overzicht van de webpagina’s is `python packaging/publish.py --docs-only` voldoende. Voor een sitewijziging bij een bestaande release heb je ook de vorige websitezip in `dist/` nodig. Pak daaruit de ongewijzigde `downloads/` en `update.json` uit onder `website/`.

Voor alleen websitewijzigingen bij een bestaande release: `python packaging/publish.py --site-only`. Dit controleert dat de downloads en `update.json` byte voor byte overeenkomen met de vorige websitezip. Upload bij zo’n wijziging alleen de gewijzigde webbestanden; laat de releasebestanden staan.

## Licenties en broncode

Publiceer de versiegebonden `downloads/SimpleCAD-<versie>-source.zip` samen met de installer, vóór `update.json`. De link staat in Over SimpleCAD en op alle webpagina’s. Laat eerdere bestanden bereikbaar. De bronzip bevat de eigen broncode, assets, licentieteksten en de bijbehorende boolmesh-broncode. Controleer publicatierechten (ook van de eigen lesmodellen en logo’s) met de rechthebbende vóór upload. `packaging/publish.py` vermeldt de Linux-versie afzonderlijk zolang de 0.1.4-Flatpak niet beschikbaar is.

## Volgende release

Kies een **hoger** versienummer in `Cargo.toml` (drie getallen, binnen MSI-limieten), werk de lockfile en vertaalde release notes in `packaging/publish.py` bij en test de app. Bouw de release voor x64 Windows en plaats die als `dist/SimpleCAD.exe`. Bouw op Windows vanuit de projectmap:

```powershell
# Met Python 3.11+ (mag ook op de Linux-buildhost):
python packaging/publish.py --docs-only
# Voorbeeld: alleen nadat de app zelf als 0.1.1 is gebouwd
.\packaging\build-msi.ps1 -Version 0.1.1 -Output website/downloads/SimpleCAD-0.1.1-win-x64.msi
# Optioneel: onderteken de MSI nu, vóór het berekenen van de hash.
.\packaging\smoke-msi.ps1 -Installer website/downloads/SimpleCAD-0.1.1-win-x64.msi
python packaging/publish.py
```

De smoke-test installeert, start en verwijdert de app; gebruik een schoon testaccount. `publish.py` vereist Python 3.11+. Bouw ook de Linux-release voordat je `publish.py` uitvoert: op een glibc-compatibele Linux x86-64-host met Rust, de Cargo-cache en Flatpak CLI, voer `bash packaging/build-flatpak.sh` uit. De bundel gebruikt `org.freedesktop.Platform//25.08`, app-ID `nl.nexsys.SimpleCAD`, OpenGL, Wayland/X11 en de desktopbestandsportal. Voor installeren en starten staan de commando’s in beide indexpagina’s. Geen Snap, geen automatische Linux-updatebron en geen Flathub-appvermelding. Alleen de runtime komt van Flathub. De zip bevat beide actuele downloads; laat eerder gepubliceerde installers op de server staan. Hergebruik nooit een uitgegeven versienummer voor andere bytes. Verifieer na upload de download en update-indicator met een oudere release. Gelijke, lagere of ongeldige versies geven geen melding. Een hogere, geldige release verschijnt als link in de statusbalk. De klik opent de officiële MSI in de standaardbrowser; de app voert de installer niet uit. De SHA-256 is ter controle van het gepubliceerde bestand en is geen digitale handtekening.
