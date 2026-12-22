//! Decides, once a tick, whether the player has arrived somewhere that has a title.
use crate::Title;
use crate::title_state::{Kind, TitleState};

/// How far inside a biome counts as having entered it, so walking along an edge shows nothing.
const DISTANCE_INTO_BIOME: i32 = 3;
/// Deeper than this under the surface is underground.
const UNDERGROUND_DEPTH: i32 = 8;
/// The columns, each way, asked whether a biome also exists at the surface nearby.
const SAMPLE_OFFSETS: [i32; 7] = [0, 16, -16, 32, -32, 48, -48];
const D: f64 = std::f64::consts::FRAC_1_SQRT_2;
const RING: [(f64, f64); 8] = [
    (1.0, 0.0),
    (D, D),
    (0.0, 1.0),
    (-D, D),
    (-1.0, 0.0),
    (-D, -D),
    (0.0, -1.0),
    (D, -D),
];

/// What the tracker asks of the level the player is in. A chunk that has not arrived answers
/// None, never a default biome.
pub trait World {
    fn dimension(&self) -> &'static str;
    /// The block the player's feet are in.
    fn player(&self) -> Option<[i32; 3]>;
    fn biome(&self, pos: [i32; 3]) -> Option<String>;
    fn has_sky(&self) -> bool;
    fn min_y(&self) -> i32;
    /// The first free block over the ground of each column. Leaves are not ground; water is.
    fn surfaces(&self, columns: &[(i32, i32)]) -> Vec<Option<i32>>;
    /// Whether something solid, not only water, is between `from` and `surface` in this column.
    fn solid_between(&self, x: i32, z: i32, from: i32, surface: i32) -> bool;
}

#[derive(Debug, Default)]
pub struct Tracker {
    dimension: Option<&'static str>,
    biome: Option<String>,
    /// The dimension just announced, until the first biome in it is decided.
    announced: Option<&'static str>,
    /// This biome's title was kept back underground, so climbing out counts as arriving.
    hidden: bool,
}

impl Tracker {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn tick(&mut self, world: &dyn World, titles: &mut TitleState) {
        // Until the chunk is here nothing is decided, so the arrival is still an arrival later.
        let Some(pos) = world.player() else { return };
        let Some(biome) = world.biome(pos) else {
            return;
        };
        let dimension = world.dimension();
        if self.dimension.is_some_and(|last| last != dimension) {
            // No title of the world just left belongs in this one.
            titles.clear();
            if let Some(title) = Title::of(dimension) {
                titles.show(title, Kind::Dimension);
                self.announced = Some(dimension);
            }
        }
        self.dimension = Some(dimension);

        let changed = self.biome.as_ref() != Some(&biome);
        if !changed && !(self.hidden && below_surface(world, pos).is_none()) {
            return;
        }
        if changed && self.biome.is_some() && !deep_inside(world, pos, &biome) {
            return;
        }
        if changed {
            titles.drop_waiting();
        }
        self.hidden = false;
        // A biome with its dimension's id is the same place, and was announced just now.
        let introduced = self.announced.take() == Some(biome.as_str());
        if !introduced {
            self.hidden = seen_from_underground(world, pos, &biome);
            if let Some(title) = Title::of(&biome).filter(|_| !self.hidden) {
                titles.show(title, Kind::Biome);
            }
        }
        self.biome = Some(biome);
    }
}

fn deep_inside(world: &dyn World, [x, y, z]: [i32; 3], biome: &str) -> bool {
    [DISTANCE_INTO_BIOME, (DISTANCE_INTO_BIOME + 1) / 2]
        .into_iter()
        .flat_map(|radius| RING.map(|(dx, dz)| (dx * radius as f64, dz * radius as f64)))
        .filter_map(|(dx, dz)| world.biome([x + dx.round() as i32, y, z + dz.round() as i32]))
        .all(|there| there == biome)
}

/// The surface over the player, when they are far enough below it. Never in a dimension without
/// a sky: its ceiling would make all of it read as underground.
fn below_surface(world: &dyn World, [x, y, z]: [i32; 3]) -> Option<i32> {
    if !world.has_sky() {
        return None;
    }
    let surface = (*world.surfaces(&[(x, z)]).first()?)?;
    (y < surface - UNDERGROUND_DEPTH).then_some(surface)
}

/// A surface biome, met in a cave below it. A cave biome is nowhere at the surface, so it shows.
fn seen_from_underground(world: &dyn World, pos: [i32; 3], biome: &str) -> bool {
    let [x, y, z] = pos;
    let Some(surface) = below_surface(world, pos) else {
        return false;
    };
    // Deep water and open ravines are not caves. The block right over the head does not count.
    if !world.solid_between(x, z, y + 2, surface) {
        return false;
    }
    // Underground, a border can be tens of blocks from where it is at the surface, so one column
    // is not enough to tell.
    let columns: Vec<_> = SAMPLE_OFFSETS
        .iter()
        .flat_map(|dx| SAMPLE_OFFSETS.map(|dz| (x + dx, z + dz)))
        .collect();
    let floor = world.min_y();
    columns
        .iter()
        .zip(world.surfaces(&columns))
        .filter_map(|((x, z), top)| Some((*x, top.filter(|top| *top > floor + 1)?, *z)))
        .any(|(x, top, z)| world.biome([x, top, z]).as_deref() == Some(biome))
}

#[cfg(test)]
mod tests {
    use super::*;

    const OVERWORLD: &str = "minecraft:overworld";
    const PLAINS: &str = "minecraft:plains";
    const FOREST: &str = "minecraft:forest";
    const LUSH: &str = "minecraft:lush_caves";

    /// Ground at y 64: plains for x < 0, forest from there on, lush caves below y 0.
    struct Flat {
        dimension: &'static str,
        pos: [i32; 3],
        loaded: bool,
        water_only: bool,
        cave: &'static str,
    }

    impl Default for Flat {
        fn default() -> Self {
            Self {
                dimension: OVERWORLD,
                pos: [-100, 64, 0],
                loaded: true,
                water_only: false,
                cave: LUSH,
            }
        }
    }

    impl World for Flat {
        fn dimension(&self) -> &'static str {
            self.dimension
        }
        fn player(&self) -> Option<[i32; 3]> {
            Some(self.pos)
        }
        fn biome(&self, [x, y, _]: [i32; 3]) -> Option<String> {
            let biome = match self.dimension {
                "minecraft:the_nether" => "minecraft:nether_wastes",
                // With `cave` set, the main island ends at x 3.
                "minecraft:the_end" if x >= 3 && self.cave != LUSH => self.cave,
                "minecraft:the_end" => "minecraft:the_end",
                _ if y < 0 => self.cave,
                _ if x < 0 => PLAINS,
                _ => FOREST,
            };
            self.loaded.then(|| biome.into())
        }
        fn has_sky(&self) -> bool {
            self.dimension != "minecraft:the_nether"
        }
        fn min_y(&self) -> i32 {
            -64
        }
        fn surfaces(&self, columns: &[(i32, i32)]) -> Vec<Option<i32>> {
            columns.iter().map(|_| self.loaded.then_some(64)).collect()
        }
        fn solid_between(&self, _: i32, _: i32, from: i32, surface: i32) -> bool {
            !self.water_only && from < surface
        }
    }

    /// Ticks until every title has played, and says which ones did, in order.
    fn shown(world: &Flat, tracker: &mut Tracker, titles: &mut TitleState) -> Vec<&'static str> {
        let mut seen = Vec::new();
        for _ in 0..200 {
            titles.tick();
            tracker.tick(world, titles);
            if let Some((title, _)) = titles.visible(1.0)
                && seen.last() != Some(&title.id)
            {
                seen.push(title.id);
            }
        }
        seen
    }

    fn visit(places: impl IntoIterator<Item = Flat>) -> Vec<Vec<&'static str>> {
        let (mut tracker, mut titles) = Default::default();
        places
            .into_iter()
            .map(|world| shown(&world, &mut tracker, &mut titles))
            .collect()
    }

    fn at(x: i32, y: i32) -> Flat {
        Flat {
            pos: [x, y, 0],
            ..Flat::default()
        }
    }

    #[test]
    fn joining_shows_the_biome_and_not_the_dimension() {
        assert_eq!(visit([at(-100, 64), at(-90, 64)]), [vec![PLAINS], vec![]]);
    }

    #[test]
    fn a_biome_counts_from_three_blocks_in() {
        let places = [at(-100, 64), at(0, 64), at(2, 64), at(3, 64), at(-3, 64)];
        assert_eq!(
            visit(places),
            [vec![PLAINS], vec![], vec![], vec![FOREST], vec![]]
        );
    }

    #[test]
    fn a_portal_shows_the_dimension_and_then_the_biome() {
        let nether = Flat {
            dimension: "minecraft:the_nether",
            pos: [0, 40, 0],
            ..Flat::default()
        };
        assert_eq!(
            visit([at(-100, 64), nether, at(-100, 64)]),
            [
                vec![PLAINS],
                vec!["minecraft:the_nether", "minecraft:nether_wastes"],
                vec![OVERWORLD, PLAINS],
            ]
        );
    }

    #[test]
    fn a_biome_named_like_its_dimension_is_not_shown_twice() {
        let end = Flat {
            dimension: "minecraft:the_end",
            ..Flat::default()
        };
        assert_eq!(visit([at(-100, 64), end])[1], ["minecraft:the_end"]);
    }

    #[test]
    fn a_portal_drops_the_title_of_the_world_left() {
        let (mut tracker, mut titles) = (Tracker::default(), TitleState::default());
        tracker.tick(&at(-100, 64), &mut titles);
        (0..12).for_each(|_| titles.tick());
        let nether = Flat {
            dimension: "minecraft:the_nether",
            ..Flat::default()
        };
        tracker.tick(&nether, &mut titles);
        assert_eq!(titles.visible(1.0).unwrap().0.id, "minecraft:the_nether");
        assert_eq!(titles.visible(1.0).unwrap().1, 0.0);
    }

    #[test]
    fn a_chunk_that_has_not_arrived_decides_nothing() {
        let waiting = Flat {
            loaded: false,
            ..Flat::default()
        };
        assert_eq!(visit([waiting, at(-100, 64)]), [vec![], vec![PLAINS]]);
    }

    #[test]
    fn a_surface_biome_is_hidden_in_a_cave_until_the_player_climbs_out() {
        let places = [at(-100, 64), at(50, 30), at(50, 40), at(50, 60)];
        assert_eq!(visit(places), [vec![PLAINS], vec![], vec![], vec![FOREST]]);
    }

    #[test]
    fn a_cave_biome_shows_underground() {
        assert_eq!(visit([at(-100, 64), at(-100, -20)])[1], [LUSH]);
    }

    #[test]
    fn deep_water_is_not_a_cave() {
        let sea = Flat {
            pos: [50, 30, 0],
            water_only: true,
            ..Flat::default()
        };
        assert_eq!(visit([at(-100, 64), sea])[1], [FOREST]);
    }

    #[test]
    fn a_biome_without_a_title_shows_nothing_and_still_counts_as_left() {
        let cave = Flat {
            pos: [-100, -20, 0],
            cave: "somemod:grotto",
            ..Flat::default()
        };
        assert_eq!(
            visit([at(-100, 64), cave, at(-100, 64)]),
            [vec![PLAINS], vec![], vec![PLAINS]]
        );
    }

    #[test]
    fn the_surface_biome_is_found_beside_a_border() {
        // Some of the columns around x 10 are plains; the forest is still at the surface here.
        assert_eq!(visit([at(-100, 64), at(10, 30)])[1], [""; 0]);
    }

    #[test]
    fn a_place_already_left_is_not_announced_late() {
        let (mut tracker, mut titles) = (Tracker::default(), TitleState::default());
        tracker.tick(&at(-100, 64), &mut titles);
        (0..12).for_each(|_| titles.tick());
        tracker.tick(&at(50, 64), &mut titles);
        let cave = Flat {
            pos: [50, -20, 0],
            cave: "somemod:grotto",
            ..Flat::default()
        };
        assert_eq!(shown(&cave, &mut tracker, &mut titles), [PLAINS]);
    }

    #[test]
    fn the_dimension_still_introduces_a_biome_whose_edge_the_player_arrives_at() {
        let end = |x, cave| Flat {
            dimension: "minecraft:the_end",
            pos: [x, 64, 0],
            cave,
            ..Flat::default()
        };
        let edge = "minecraft:end_highlands";
        let places = [at(-100, 64), end(1, edge), end(-100, edge)];
        assert_eq!(visit(places)[1..], [vec!["minecraft:the_end"], vec![]]);
    }
}
