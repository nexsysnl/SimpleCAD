# SimpleCAD

[English](README.md) · **Nederlands**

SimpleCAD is een offline 3D-editor voor leerlingen vanaf 11 jaar. Bouw een ontwerp met vormen, tekst en gaten en exporteer het in millimeters naar STL of 3MF om het te printen.

[Download SimpleCAD](https://www.nexsys.nl/simplecad/) · [Handleiding](https://www.nexsys.nl/simplecad/help.html) · [Lessen](https://www.nexsys.nl/simplecad/lessons.html)

![Een bewerkbaar naamplaatje op het werkvlak van SimpleCAD](website/assets/editor.png)

## Wegwijs in de repository

| Map | Inhoud |
|---|---|
| `src/`, `locales/` | De Rust-app, tests en vertalingen. `Cargo.lock` legt de gebruikte versies vast. |
| `assets/`, `licenses/` | Gebundelde lettertypen, appicoon, originele logo’s in `assets/branding/` en licentieteksten. |
| `voorbeelden/`, `website/examples/` | Bewerkbare voorbeelden, waaronder het naamplaatje uit de lessen. |
| `packaging/` | Bouwscripts, publicatie-instructies en de NL/EN-webteksten in `pages/`. |
| `website/assets/` | De publieke screenshots die de websitegenerator en deze README gebruiken. |
| `.github/workflows/` | Automatische build- en testopdrachten voor GitHub Actions. |

**Niet in Git:** `dist/` bevat lokaal de losse Windows-app en de uploadklare websitezip. De installers en versiebundels staan lokaal in `website/downloads/` en horen als downloads bij een release. Gegenereerde webpagina’s en interne werknotities zijn geen bronbestanden.

## Licenties

SimpleCAD-code: **MPL-2.0**. Eigen handleiding, lessen en lesmodellen: **CC BY 4.0** (vermeld SimpleCAD en eventuele wijzigingen). Naam en logo’s vallen hier buiten; ontwerpen van leerlingen krijgen niet automatisch een licentie. Zie [LICENSING.md](LICENSING.md) en **Instellingen → Over SimpleCAD** voor details.

## Starten vanuit broncode

Installeer een recente stabiele Rust-toolchain (minimaal 1.95) en op Windows de MSVC C++ Build Tools. Voer in deze map `cargo run --release --locked` uit. De eerste build haalt afhankelijkheden op; ontwerpen, opslaan en exporteren werken offline. Alleen de optionele Windows-updatecontrole vraagt bij opstarten en na 24 uur gebruik `https://www.nexsys.nl/simplecad/update.json` op (standaard aan; uitzetten bij Instellingen). Een nieuwere versie geeft een link in de statusbalk, geen pop-up. De desktopinterface gebruikt egui en OpenGL. Linux-bestandsdialogen gebruiken de XDG-desktopportal.

## Sneltoetsen

Ga naar **Instellingen → Hulp** of druk op **F1** voor het overzicht. Gebruik **Del**, **Ctrl+C/X/V**, **Ctrl+A/D** voor verwijderen, kopiëren/knippen/plakken, alles selecteren en dupliceren. Knippen en plakken gebruiken het systeemklembord en behouden bewerkbare groepen en gaten. Pijltjes verplaatsen de selectie met 1 mm (Shift: 10 mm). Ctrl+S schrijft naar het geopende project, Ctrl+Shift+S kiest een nieuwe naam. Gebruik op macOS Cmd in plaats van Ctrl.

## Website en installatie

`dist/SimpleCAD-website.zip` bevat de uploadklare website met afzonderlijke Nederlandse en Engelse startpagina’s, geïllustreerde handleidingen en lessen, het bewerkbare lesvoorbeeld, `update.json`, de Windows x64-installer en een Linux x86-64 Flatpak. Zie [publicatie en volgende releases](packaging/OPLEVERING.md).

De Windows-installer plaatst een snelkoppeling met het eigen SimpleCAD-icoon in Start. Bij `.scad` verschijnt SimpleCAD onder **Openen met**: de bestaande standaard (bijvoorbeeld OpenSCAD) blijft behouden. Een nog niet gekoppeld `.scadje`-bestand opent na installatie met SimpleCAD. De losse exe wijzigt geen koppelingen.

## Vormprofiel

Selecteer een **Blok**, **Buis** of **Torus** en open **Eigenschappen → Vormprofiel**. Bij een blok bepaalt de afrondstraal de ronding van alle twaalf randen; 0 mm geeft scherpe randen. Bij een buis bepaalt de binnendiameter de opening, zonder de buitenmaat te veranderen. Bij een torus zijn de ringdiameter (hartlijn) en ringdikte (doorsnede van het materiaal) onafhankelijk instelbaar: buitenmaat = hartlijndiameter + ringdikte. Bij ovaal geschaalde vormen gelden de diametermaten langs de lokale X-as. Deze parameters blijven bewerkbaar na opslaan.

## Tekst als vorm

Kies **Vormen → Tekst**, klik op het werkvlak, typ je naam in **Eigenschappen** en klik **Tekst toepassen** (of druk op Enter). Breedte en diepte bepalen het formaat op het werkvlak; hoogte is de dikte. Voor reliëf: laat de letters een stukje in de basis steken, selecteer beide en kies **Samenvoegen**. Voor graveren: kies eerst **Gat** voor de tekst. Eén regel, maximaal 48 tekens, met spaties, cijfers, leestekens en West-Europese letters zoals ë en é. Kies in Eigenschappen bij **Lettertype** uit 20 ingebouwde open lettertypen: schreefloos, met schreef, handschrift en marker, speels en opvallend, of technisch. Alle lettertypen werken offline; de ingestelde buitenmaten blijven bij wisselen gelijk. Vrijstaande letters worden als losse delen geprint als je ze niet met een basis verbindt.

Bij een groep of samengevoegde vorm zijn X en Y bij **Eigenschappen → Positie** het midden van de buitenmaten ten opzichte van het werkvlak. Z is de onderkant. Vul X = 0 en Y = 0 in om het geheel op het werkvlak te centreren; na het samenvoegen telt de vorm na het uitsnijden.

Selecteer een gewone groep of samengevoegde vorm om in **Eigenschappen → Afmetingen (wereldassen)** de breedte, diepte en hoogte van het geheel te wijzigen. De hoek met de laagste X-, Y- en Z-coördinaten blijft op zijn plaats; onderdelen en gaten schalen mee.

## Objecten draaien

Selecteer één of meer vormen. Sleep een van de drie blauwe boogpijlen rond het selectiemidden: X, Y of Z geeft de wereldas aan. De hoek springt per 5°; Shift maakt stappen van 45°, Ctrl draait vrij. Esc annuleert de sleepbeweging. Bij één object of groep kun je onder **Eigenschappen → Rotatie** de absolute X-, Y- en Z-hoek in graden instellen (oriëntatie Rz · Ry · Rx). Bij meerdere losse objecten blijven de knoppen onder **Selectie draaien** relatief aan hun gezamenlijke selectie. De afmetingen in Eigenschappen horen bij de oorspronkelijke vorm; de handgrepen meten de selectie langs de wereldassen.

## Navigatiekubus

Klik op een kubusvlak voor een recht aanzicht. De vier driehoeken zwenken of kantelen de camera met 22,5°; de gebogen pijlen rollen het beeld om de kijkas. Via het bolletje rechtsboven kies je rechtstreeks uit de zes aanzichten. Het kleine kubusje herstelt een isometrische kijkrichting zonder je zoom of pan te veranderen. Het huisje herstelt ook zoom en pan. Raster- en kubusteksten worden op hun eigen vlak geprojecteerd; de CAD-camera blijft orthografisch. Maatvelden blijven rechtop leesbaar.

## Wat werkt

- Linkermuisknop: selecteren, verplaatsen en grepen bedienen (Shift+klik voor meervoudige selectie). Sleep met de middelste knop om te pannen, draai het wiel om bij de muisaanwijzer te zoomen en sleep met rechts om de camera te draaien en te kantelen.
- Bij **Vormen** vind je blok, cilinder, bol, kegel, buis, torus, piramide, dak en wig, plus blokgat en cilindergat. Zoek op naam of filter op massief/gat. Klik op een kaart en daarna op het werkvlak, of sleep de kaart ernaartoe. Escape annuleert de plaatsing. Onder **Objecten** vind je selectie, maten en groeperen.
- Vormen op het XY-vlak verslepen met stappen van 1 mm en XYZ-posities en afmetingen invoeren. X/Y verwijzen naar het midden, Z naar de onderkant. Klik op een maat om te typen.
- De handgrepen gelden voor de hele selectie, ook zonder te groeperen: de vier witte hoeken schalen breedte en diepte, de donkere zijgrepen één maat. Het witte vierkant bovenop wijzigt de hoogte; de driehoek tilt het hele object op. Klik op een greep om de bijbehorende maten direct in te typen in mm (ook met een decimale komma). Enter past ze toe, Escape annuleert.
- Sleep vanaf leeg werkvlak een selectiekader: alle vormen waarvan een zichtbaar deel wordt geraakt, worden geselecteerd. Shift voegt toe. De selectie krijgt een onderbroken contour en één set handgrepen. Ook Shift+klik en de vinkjes blijven beschikbaar.
- Een los gatobject is doorschijnend en toont tijdens plaatsen of slepen een tijdelijke uitsparing in overlappende massieve vormen. Beweeg het weg en het materiaal verschijnt weer. Met **Instellingen → Voorbeeld van uitsparingen** schakel je de simulatie uit. Gaten binnen een gewone bundel worden niet automatisch als losse snijvorm ingezet. Probeer `voorbeelden/Gatvoorbeeld.scadje`.
- **Groeperen** houdt objecten bij elkaar, zonder gaten uit te snijden of volumes te verenigen. **Samenvoegen** verenigt de geselecteerde massieve volumes en trekt de geselecteerde gaten daarvan af. Dit kan ook op een bestaande gewone groep. Beide typen kun je opheffen.
- Ongedaan maken (Ctrl+Z) en opnieuw uitvoeren (Ctrl+Y of Ctrl+Shift+Z; op macOS Cmd in plaats van Ctrl). De selectie komt met de vormen terug; na een nieuwe bewerking vervalt de oude redo-tak. Escape annuleert een lopende versleepbewerking.
- Lokaal opslaan en openen (`.scad`, SimpleCAD-JSON met bewerkbare vormen en groepen; geen OpenSCAD-script). Oude `.scadje`-projecten blijven leesbaar. Gebruik Opslaan als voor een `.scad`-kopie; gewoon Opslaan houdt de bestaande naam.
- Export naar binaire STL (coördinaten in mm) en 3MF Core (expliciete mm). Losse massieve vormen worden bij export verenigd; losse gaten moet je eerst met **Samenvoegen** verwerken. 3MF is een geometriebestand voor import in bijvoorbeeld Bambu Studio, geen printerprofiel of gesliced printbestand.

## Snelle controle

Plaats een blok en een cilindergat op hetzelfde rasterpunt. Vink in **Objecten** ook het blok aan en kies **Samenvoegen**. Je ziet een blok met een rond doorgaand gat. Exporteer naar 3MF: het resultaat hoort in de slicer **24 × 20 × 8 mm** te meten, met een gat van **10 mm**.

`cargo test --locked` controleert volumes, gesloten meshes, het teruglezen van een groep en de exportstructuren. `.github/workflows/desktop.yml` bevat builds voor Windows, Linux en macOS. Acceptatietests op echte Windows 10/11-computers, macOS en in Bambu Studio staan nog open.

## Grenzen van dit prototype

Nog geen uitlijngereedschap of automatisch herstel. Het beeld kan wel worden gedraaid en ingezoomd. Sla je project op vóór afsluiten.
