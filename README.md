# Wandering Traveler

An RPG-style title when you enter a new biome or dimension, drawn as hand made 3D artwork rather
than as plain text.

| | |
|---|---|
| Minecraft | 1.20 to 1.20.1, 1.21 to 1.21.11, and 26.1 to 26.4 |
| Loaders | Fabric, NeoForge, Forge, Quilt (untested) |
| Environment | Client only. A server neither needs it nor knows about it |
| Licence | All Rights Reserved. Modpacks may include an unmodified build without asking, see `LICENSE` |

An original mod. Not a fork or a port of any other project.

## What it ships

69 hand made titles for vanilla: every Overworld, Nether and End biome, plus the Overworld, the Nether
and the End themselves. Ice Caves ships in the 26.4 jars only, since no older world can have it.

40 more for other mods, each checked against that mod's own biome and dimension ids:

| Mod | Titles |
|---|---|
| Alex's Caves | Magnetic Caves, Primordial Caves, Toxic Caves, Abyssal Chasm, Forlorn Hollows, Candy Cavity |
| YUNG's Cave Biomes | Frosted Caves, Lost Caves |
| Darker Depths | Glowshroom Forest, Molten Cavern, Sandy Catacombs |
| Galosphere | Crystal Canyons, Lichen Caves, Pink Salt Caves |
| Mythic Upgrades | Cold Mythic Caves, Warm Mythic Caves, Mythic Rifts, Mythic Barrens |
| Ad Astra | Moon, Mars, Venus, Mercury, Glacio |
| Blue Skies | Everbright, Everdawn |
| Eternal Starlight | Starlight |
| The Midnight | The Midnight |
| Advanced Mining Dimension | Mining Dimension |
| Deeper and Darker | Otherside |
| Paradise Lost | Paradise |
| The Bumblezone | The Bumblezone |
| Tropicraft | Tropics |
| The Undergarden | The Undergarden |
| The Aether | The Aether |
| Dimensional Dungeons | Dungeon Dimension, Build Dimension |
| The Twilight Forest | Twilight Forest |
| The Lost Cities | The Lost Cities |
| Dimensional Doors | Limbo |

A biome that shares its id with the dimension it sits in is announced once, as the dimension.

**Every other biome still gets a title.** Anything without artwork is announced as plain text taken
from its own translation, so modded and datapack biomes work untouched and there is no such thing as
an unsupported biome. A name with no translation at all is humanised rather than shown as a raw key.

No mixins, at all. Nothing is injected into another mod's code or into a Minecraft method.

## Versions and loaders

| | Fabric | NeoForge | Forge |
|---|---|---|---|
| 26.4 | yes | yes | |
| 26.1 to 26.3 | yes | yes | |
| 1.21.11 | yes | yes | |
| 1.21 and 1.21.1 | yes | yes | |
| 1.20 and 1.20.1 | yes | 1.20.1 | yes |

NeoForge at 1.20.1 is a fork of Forge 47 that still uses the `net.minecraftforge` packages, so it
runs the Forge build.

Minecraft 1.21.2 to 1.21.10, and Forge on 1.21.1 and 1.21.11, get no further updates: their last
release is 1.6.0, which stays available.

## Dependencies

| | Fabric | NeoForge | Forge |
|---|---|---|---|
| Fabric API | required | | |
| Cloth Config | required, optional at 1.20.x | required, optional at 1.20.1 | optional |
| Mod Menu | optional, adds the Config button | | |

Nothing is bundled. Cloth Config is LGPL-3.0 and stays a separate download for that reason.
NeoForge and Forge both supply their own Config button, so Mod Menu is only useful on Fabric.

**Without Cloth Config, where it is optional, the titles run on their default settings**, the
settings file is not written, and the Config button goes nowhere. It is optional on everything at
1.20.x because Cloth publishes nothing tagged for NeoForge there.

## Adding titles for other biomes

A resource pack can add a title for any biome or dimension, including one from another mod, with one
PNG and no code. Nothing needs to be registered and nothing needs asking for.

The mod lists its own title images on every resource reload, so a title exists as soon as its image
does. The path is derived from the biome id, which is why there is no table to collide over:

```
assets/wanderingtraveler/textures/title/<namespace>/<path>.png
```

For `terralith:cave_forest` that is `textures/title/terralith/cave_forest.png`. The image is drawn
as one picture, scaled to the same height as every other title, so any width works. Crop it to the
artwork: transparent margins are drawn too. The shipped titles are 288 pixels tall; a shorter image
works, but is magnified on large screens and high GUI scales. Keep both sides under 8192 pixels,
which is the largest texture some graphics cards accept.

A pack that ships an image at the same path as one of ours replaces that title, and packs that add
different biomes do not conflict with each other.

**Draw your own artwork.** Everything that ships with this mod is All Rights Reserved and may not be
copied, retextured or reused, but the mechanism above is yours to use and needs no permission.

## Configuration

27 settings in six categories, reachable from the mods list on every loader, and stored in
`config/wanderingtraveler.json`.

| Category | What is in it |
|---|---|
| General | Master switch, artwork or plain text, dimension titles, tooltips |
| Appearance | Size per name length, and the colour and shadow of plain text |
| Placement | Nine screen positions, each already clear of the HUD, plus a nudge on each axis |
| Timing | Fade in, time on screen, fade out, the minimum time on screen, how far into a biome a title waits for, and two pacing switches |
| When to Show | Elytra flight, and what to do with surface biomes while you are underground |
| Repeats | How many recent titles to remember, how soon the same name may show again, and a list that is never announced |

Two of these answer complaints that are worth spelling out. **Crossing several borders quickly**
shows the first title and the one you ended up in, rather than stamping each over the last. And
**while you are underground**, a biome that also exists at the surface can be hidden or shown as
plain text, so a cave stops announcing the meadow above your head. Cave biomes always show.

Changing a default only affects players who have no config file yet, because the file wins for every
setting it already contains. Delete it to pick up new defaults.

## Repository layout

One folder per toolchain generation. Each is a complete Gradle build of its own, and every one
builds the same mod version.

| Folder | Builds | Minecraft | Gradle runs on |
|---|---|---|---|
| `26.x` | Fabric, NeoForge, two bands, see below | 26.1 to 26.4 | JDK 25 |
| `1.21` | Fabric, NeoForge, two bands, see below | 1.21, 1.21.1 and 1.21.11 | JDK 24 |
| `1.20.1` | Fabric, Forge | 1.20 and 1.20.1 | JDK 22 |

`1.21` builds the whole 1.21.x line from one source tree. `-Pmc` picks a file in `1.21/versions/`
that holds everything that changes with Minecraft, including which loaders the band builds and which
era source folders it compiles:

| `-Pmc` | Jars | Serves |
|---|---|---|
| `1.21` | Fabric, NeoForge | 1.21 to 1.21.1 |
| `1.21.11` | Fabric, NeoForge | 1.21.11 |

`26.x` works the same way, with its files in `26.x/versions/`:

| `-Pmc` | Jars | Serves |
|---|---|---|
| `26.x` (the default) | Fabric, NeoForge | 26.1 to 26.3 |
| `26.4` | Fabric, NeoForge | 26.4 |

A jar is named after the newest version it serves, so all of them sit side by side in each loader's
`build/libs`. The JDK is what Gradle and its plugins need to run, not what the jar targets: the
classes are compiled for the Java version Mojang requires (17 at 1.20.x, 21 at 1.21.x, 25 at 26.x).

| Path | What it holds |
|---|---|
| `shared/java/` | Code that is identical in every band: title timing, the config holder, the platform plumbing |
| `shared/resources/` | The artwork, the icon and the translations, identical in every band |
| `shared/loaders/<loader>/` | Files identical in every band of one loader: the platform helpers |
| `shared/eras/<bands>/<modules>/` | Files identical in the bands named, joined by `+`, for the modules named the same way |
| `shared/gradle/` | The script that adds those folders to each module of each band |
| `1.20.1/fabric+forge/` | Files both 1.20.1 loaders share, which no other band does |
| `<folder>/common/` | Shared code that differs by version: title discovery, the tracker, the renderer |
| `<folder>/fabric/`, `neoforge/`, `forge/` | Loader entry points |
| `1.21/<module>/src/<era>/`, `26.x/common/src/<era>/` | What changes shape inside a folder, one folder per band |
| `1.21/cloth-config/<era>/` | The Cloth Config data class, one source per era, compiled into every loader |
| `<folder>/tools/audit_jar.py` | The jar audit described below |

Each folder's `common` module compiles `shared/java` with its own sources and hands both, and
`shared/resources`, to its loaders, so a folder builds only from inside this repository. In `1.20.1`
and `26.x` the Cloth Config class is duplicated across the loader modules on purpose and must stay
identical; the audit checks that. It cannot live in `common`, because loader dependencies are not on
its classpath.

## Building

From inside `1.20.1` or `26.x`:

```
./gradlew build
py -3 tools/audit_jar.py
```

In `26.x`, `./gradlew build -Pmc=26.4` and `py -3 tools/audit_jar.py --mc 26.4` build and audit the
26.4 band.

From inside `1.21`, every band and the audit in one go (or name the bands to build):

```
py -3 tools/build_all.py
```

Jars land in each loader's `build/libs`. Take the plain jar, not the `-sources` or `-javadoc` one.
The audit checks the built jars rather than the source tree, which is the only check that sees what
the game sees: every title image and its size, the config screen against its
translations, the metadata, the icon, the class-file target, and on 1.20.1 whether each jar carries
the member names its loader expects.

## Credits

Built on [MultiLoader Template](https://github.com/jaredlll08/MultiLoader-Template) by jaredlll08.
