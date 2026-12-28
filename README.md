# Wandering Traveler

An RPG-style title when you enter a new biome or dimension, drawn as hand made 3D artwork rather
than as plain text.

| | |
|---|---|
| Minecraft | 1.20 to 1.20.1, 1.21 to 1.21.1, 1.21.11, and 26.1 to 26.4.1, see [Versions](#versions-and-loaders) |
| Loaders | Fabric, NeoForge, Forge, Quilt (untested) |
| Environment | Client only. A server neither needs it nor knows about it |
| Licence | All Rights Reserved. Modpacks may include an unmodified build without asking, see `LICENSE` |

An original mod. Not a fork or a port of any other project.

## What it ships

69 hand made titles for vanilla: every Overworld, Nether and End biome, plus the Overworld, the Nether
and the End themselves. Ice Caves ships in the 26.4 jars only, since no older world can have it.

39 more for biomes and dimensions of 20 other mods:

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

A biome or dimension without artwork is announced as plain text, with its own name. That includes biomes
added by mods and data packs.

## Versions and loaders

| | Fabric | NeoForge | Forge |
|---|---|---|---|
| 26.4 | yes | 26.4 and 26.4.1 | |
| 26.1 to 26.3 | yes | yes | |
| 1.21.11 | yes | yes | |
| 1.21 and 1.21.1 | yes | yes | |
| 1.20 and 1.20.1 | yes | 1.20.1 | yes |

On 26.4, NeoForge 26.4.0.34-beta or newer is needed. The NeoForge download also
covers NeoForge 1.20.1.

Minecraft 1.21.2 to 1.21.10, and Forge on 1.21.1 and 1.21.11, get no further updates: their last
release is 1.6.0, which stays available.

## Dependencies

| | Fabric | NeoForge | Forge |
|---|---|---|---|
| Fabric API | required | | |
| Cloth Config | required, optional at 1.20.x | required, optional at 1.20.1 | optional |
| Mod Menu | optional, adds the Config button | | |

Where Cloth Config is optional, the titles run on their default settings without it.

## Adding titles for other biomes

A resource pack can add a title for any biome or dimension, including one from another mod, with one PNG:

```
assets/wanderingtraveler/textures/title/<namespace>/<path>.png
```

For `terralith:cave_forest` that is `textures/title/terralith/cave_forest.png`. Any width works: the image is
scaled to the same height as every other title. Crop it to the artwork, and keep both sides under 8192
pixels. The shipped titles are 288 pixels tall. An image at the path of a shipped title replaces it.

**Draw your own artwork.** Everything that ships with this mod is All Rights Reserved and may not be
copied, retextured or reused. Adding titles this way needs no permission.

## Configuration

29 settings in six categories, reachable from the mods list on every loader, and stored in
`config/wanderingtraveler.json`.

| Category | What is in it |
|---|---|
| General | Master switch, artwork or plain text, dimension titles, tooltips |
| Appearance | Size per name length, and the colour and shadow of plain text |
| Placement | Nine screen positions, each already clear of the HUD, plus a nudge on each axis |
| Timing | Fade in, time on screen, fade out, the minimum time on screen, how far into a biome a title waits for, and two pacing switches |
| When to Show | Elytra flight, and what to do with surface biomes while you are underground |
| Repeats | How many recent titles to remember, how soon the same name may show again, and a list that is never announced |

## Building

Each folder is a Gradle build of its own. Jars land in each loader's `build/libs`.

| Folder | JDK | Command |
|---|---|---|
| `26.x` | 25 | `./gradlew build` and `./gradlew build -Pmc=26.4` |
| `1.21` | 24 | `py -3 tools/build_all.py` |
| `1.20.1` | 22 | `./gradlew build` |

## Credits

Built on [MultiLoader Template](https://github.com/jaredlll08/MultiLoader-Template) by jaredlll08.
