# SimpleCAD

**English** · [Nederlands](README.nl.md)

SimpleCAD is an offline 3D editor for students aged 11 and up. Build a model from shapes, text and holes, then export it as an STL or 3MF file in millimetres for 3D printing. The editor currently uses Dutch labels; the guide and lessons are available in English and Dutch.

[Download SimpleCAD](https://www.nexsys.nl/simplecad/en/index.html) · [User guide](https://www.nexsys.nl/simplecad/en/help.html) · [Lessons](https://www.nexsys.nl/simplecad/en/lessons.html)

![An editable name tag on the SimpleCAD workplane](website/assets/editor.png)

## Try it: cut a hole in a block

1. Place a block (**Blok**) and a cylinder hole (**Cilindergat**) at the same grid point.
2. Select both in the object list and choose **Samenvoegen** (Merge). **Groeperen** (Group) only keeps parts together; it does not cut a hole. You can ungroup either result to edit its parts again.
3. Save your editable project, then export to 3MF. With the default shapes, your slicer should show a **24 × 20 × 8 mm** block with a **10 mm** through-hole.

For a project with lettering and rounded edges, open the [example name tag](website/examples/tag.scad) and follow the [three lessons](https://www.nexsys.nl/simplecad/en/lessons.html).

## Projects, installation and updates

- Save projects as `.scad` to keep shapes, groups and holes editable. These files contain **SimpleCAD JSON, not OpenSCAD scripts**. Older `.scadje` projects still open. Save keeps their original filename; Save As makes a `.scad` copy.
- Export binary STL or 3MF to a slicer such as Bambu Studio. Both exports use millimetres. Loose solids are joined on export; merge loose holes with a solid first. A 3MF export contains geometry, not a printer profile or a sliced print job.
- The Windows installer creates a Start menu shortcut and adds SimpleCAD to **Open with** for `.scad`, without taking over an existing default such as OpenSCAD. Previously unassociated `.scadje` files open in SimpleCAD. The standalone executable does not register file associations.
- Designing, saving and exporting work offline. On Windows, an optional update check requests `https://www.nexsys.nl/simplecad/update.json` at startup and every 24 hours while the app stays open. A newer release appears as a status-bar link, not a pop-up. Turn checks off under **Instellingen** (Settings). Linux releases are distributed as x86-64 Flatpak bundles.

## Modelling controls

| To… | Use… |
|---|---|
| Add a shape | Search **Vormen** (Shapes) for a block, cylinder, sphere, cone, tube, torus, pyramid, roof or wedge. Click a card and then the workplane, or drag the card into place. Esc cancels placement. |
| Select and move | Left-click an object, Shift-click to add or remove one, or drag from empty space to select visible parts inside a rectangle. Drag a selection along the workplane in 1 mm steps. |
| Set exact dimensions | Drag a white corner to resize width and depth, or a side grip to resize one axis. The top square changes height; the triangle lifts the object. Click a grip to type a value in mm. Enter applies it; Esc cancels. Grips work on the whole selection without grouping. |
| Rotate a selection | Drag a blue axis arrow for 5° steps, hold Shift for 45° or Ctrl for free rotation. For one object or group, **Eigenschappen → Rotatie** sets absolute XYZ angles. For several objects, rotation is relative to their shared centre. |
| Move the camera | Middle-drag to pan, scroll to zoom around the pointer and right-drag to orbit. Click a navigation cube face for a straight-on view, or use the dot to choose from all six views. Arrows turn or tilt by 22.5°; curved arrows roll. The small cube restores an isometric angle without changing pan or zoom; Home resets both. |

**Shape profiles.** Under **Eigenschappen → Vormprofiel** (Properties → Shape profile), round all twelve edges of a block, set the bore of a tube without changing its outside diameter, or adjust a torus’s centreline diameter and section thickness separately. For a torus, outside diameter is centreline diameter plus section thickness. These dimensions refer to the local X axis when the shape is stretched into an oval. Profiles remain editable after saving.

**Text.** Choose **Vormen → Tekst**, click the workplane, type a name and select **Tekst toepassen** (Apply text) or press Enter. Width and depth size the lettering; height is its extrusion thickness. For raised letters, let them overlap the base slightly and merge them with it. For engraving, mark the text as **Gat** (Hole) first. Text supports one line of up to 48 characters including Western European accents. All 20 bundled typefaces work offline; changing fonts preserves the specified dimensions. Unconnected letters print as separate pieces.

**Groups and holes.** For a group or merged shape, X and Y in **Positie** refer to the centre of its bounding box; Z is the bottom. Set X and Y to zero to centre it on the workplane. Group dimensions are measured along world axes, and a merged shape is measured *after* its holes are cut. Resizing keeps the minimum XYZ corner fixed and scales parts and cutters together. A loose hole previews a cut without removing material: move it away and the material reappears. Toggle this under **Instellingen → Voorbeeld van uitsparingen**. Try the [hole preview example](voorbeelden/Gatvoorbeeld.scadje).

**Keyboard shortcuts.** Press F1 or open **Instellingen → Hulp** for the list. Del deletes; Ctrl+C/X/V copy, cut and paste editable parts; Ctrl+A selects all; Ctrl+D duplicates. Arrow keys move by 1 mm (Shift: 10 mm). Ctrl+Z undoes; Ctrl+Y or Ctrl+Shift+Z redoes. Ctrl+S saves; Ctrl+Shift+S saves as. Use Cmd instead of Ctrl on macOS.

## Build and test

Install stable Rust 1.95 or later and, on Windows, the MSVC C++ Build Tools. From the repository root:

```sh
cargo run --release --locked
cargo test --locked
```

The first build downloads dependencies. The desktop uses egui and OpenGL; file dialogs on Linux use the XDG Desktop Portal. Tests check geometry, closed meshes, project round trips and export structure. GitHub Actions defines builds for Windows, Linux and macOS; this does not imply a supported macOS release. Full acceptance testing on physical Windows 10/11 devices, macOS and in Bambu Studio is still pending. There is no alignment tool or automatic crash recovery yet; save your work before closing.

## Repository guide

| Directory | Contents |
|---|---|
| `src/`, `locales/` | Rust application, tests and translations. `Cargo.lock` pins dependency versions. |
| `assets/`, `licenses/` | Bundled fonts, app icon, original logos in `assets/branding/`, and license notices. |
| `voorbeelden/`, `website/examples/` | Editable projects, including the lesson name tag. |
| `packaging/` | Build and publication scripts, plus Dutch and English website sources in `pages/`. |
| `website/assets/` | Screenshots used by the website and this README. |
| `.github/workflows/` | GitHub Actions build and test workflow. |

Release artifacts are not tracked in Git. Local builds put the standalone Windows app and the upload-ready `SimpleCAD-website.zip` in `dist/`; installers and versioned downloads go in `website/downloads/`. The website bundle includes both languages, illustrated lessons, the example project, the update feed and the Windows and Linux downloads. See the [release and publishing instructions (Dutch)](packaging/OPLEVERING.md).

## Licenses

SimpleCAD code is licensed under **MPL-2.0**. Original guides, lessons and teaching models are **CC BY 4.0**: credit SimpleCAD and indicate changes. The name and logos are excluded. Using SimpleCAD does not impose a license on students’ own designs. See [LICENSING.md](LICENSING.md) or **Instellingen → Over SimpleCAD** for details.
