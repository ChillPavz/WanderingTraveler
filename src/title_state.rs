//! The title on screen, the one waiting behind it, and how opaque the first one is.
//!
//! Opacity is the state; a phase only says which way it moves, so nothing on screen can jump. A
//! title always fades all the way in and all the way out. Meeting another title ends only its
//! hold, and never before `MIN_HOLD_TICKS`. The numbers are the Java edition's defaults.
use crate::Title;

pub const FADE_IN_TICKS: u32 = 8;
pub const HOLD_TICKS: u32 = 40;
pub const FADE_OUT_TICKS: u32 = 16;
/// Ticks at full opacity a title is sure of when another one is waiting.
pub const MIN_HOLD_TICKS: u32 = 20;
/// The pause between a dimension's title and the biome title behind it.
pub const AFTER_DIMENSION_TICKS: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Dimension,
    Biome,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Gone,
    FadeIn,
    Hold,
    FadeOut,
}

#[derive(Debug, Default)]
pub struct TitleState {
    phase: Phase,
    /// The title on screen, or the last one that was.
    current: Option<(&'static Title, Kind)>,
    /// One title at most: a newer arrival replaces it, so nobody is shown places left behind.
    waiting: Option<(&'static Title, Kind)>,
    alpha: f32,
    /// Last tick's opacity, so a frame between two ticks can sit between them.
    previous: f32,
    held: u32,
    cut: bool,
    pause: u32,
}

impl TitleState {
    /// A new title: at once when the screen is free, else behind the one showing.
    pub fn show(&mut self, title: &'static Title, kind: Kind) {
        let same = self.current.is_some_and(|(shown, _)| shown == title);
        if same && (self.phase != Phase::Gone || self.waiting.is_some()) {
            // Back where the title on screen belongs: it plays on, and nothing follows it.
            self.waiting = None;
            self.cut = false;
        } else if self.phase == Phase::Gone && self.pause == 0 && self.waiting.is_none() {
            self.begin(title, kind);
        } else {
            self.waiting = Some((title, kind));
            // A dimension introduces the biome behind it, so it is never cut short.
            self.cut |= self.current.is_some_and(|(_, shown)| shown == Kind::Biome);
        }
    }

    /// The player moved on, so a biome still waiting names a place already left.
    pub fn drop_waiting(&mut self) {
        if self.waiting.is_some_and(|(_, kind)| kind == Kind::Biome) {
            self.waiting = None;
            self.cut = false;
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn tick(&mut self) {
        self.previous = self.alpha;
        match self.phase {
            Phase::Gone => {
                if self.pause > 0 {
                    self.pause -= 1;
                } else if let Some((title, kind)) = self.waiting {
                    self.begin(title, kind);
                }
            }
            Phase::FadeIn => {
                self.alpha += 1.0 / FADE_IN_TICKS as f32;
                if self.alpha >= 1.0 {
                    self.alpha = 1.0;
                    self.phase = Phase::Hold;
                }
            }
            Phase::Hold => {
                self.held += 1;
                if self.held >= HOLD_TICKS || self.cut && self.held >= MIN_HOLD_TICKS {
                    self.phase = Phase::FadeOut;
                }
            }
            Phase::FadeOut => {
                self.alpha -= 1.0 / FADE_OUT_TICKS as f32;
                if self.alpha <= 0.0 {
                    self.end();
                }
            }
        }
    }

    fn begin(&mut self, title: &'static Title, kind: Kind) {
        eprintln!("[wanderingtraveler] title: {}", title.id);
        *self = Self {
            phase: Phase::FadeIn,
            current: Some((title, kind)),
            ..Self::default()
        };
    }

    fn end(&mut self) {
        self.phase = Phase::Gone;
        self.alpha = 0.0;
        self.previous = 0.0;
        self.cut = false;
        if self
            .current
            .is_some_and(|(_, kind)| kind == Kind::Dimension)
        {
            self.pause = AFTER_DIMENSION_TICKS;
        }
    }

    /// The title to draw and its opacity `partial` of the way from the last tick to this one.
    pub fn visible(&self, partial: f32) -> Option<(&'static Title, f32)> {
        let (title, _) = self.current.filter(|_| self.phase != Phase::Gone)?;
        let alpha = self.previous + (self.alpha - self.previous) * partial.clamp(0.0, 1.0);
        Some((title, alpha.clamp(0.0, 1.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn title(id: &'static str) -> Title {
        Title {
            id,
            texture: "",
            width: 1,
            height: 1,
        }
    }
    static A: Title = title("a");
    static B: Title = title("b");
    static C: Title = title("c");

    /// `ticks` ticks from now: what shows, and how opaque it is.
    fn play(state: &mut TitleState, ticks: usize) -> Vec<(&'static str, f32)> {
        let played: Vec<_> = (0..ticks)
            .map(|_| {
                state.tick();
                state.visible(1.0).map_or(("", 0.0), |(t, a)| (t.id, a))
            })
            .collect();
        for pair in played.windows(2) {
            assert!((pair[1].1 - pair[0].1).abs() <= 0.125, "a jump: {pair:?}");
        }
        played
    }

    fn count(played: &[(&str, f32)], id: &str, alpha: f32) -> usize {
        played.iter().filter(|p| **p == (id, alpha)).count()
    }

    #[test]
    fn a_title_fades_in_holds_and_fades_out() {
        let mut state = TitleState::default();
        state.show(&A, Kind::Biome);
        assert_eq!(state.visible(1.0), Some((&A, 0.0)));
        let played = play(&mut state, 70);
        assert_eq!(played[3], ("a", 0.5));
        assert!(played[7..=47].iter().all(|p| *p == ("a", 1.0)));
        assert_eq!(played[55], ("a", 0.5));
        assert_eq!(played[62], ("a", 0.0625));
        assert!(played[63..].iter().all(|p| *p == ("", 0.0)));
    }

    #[test]
    fn a_frame_sits_between_its_two_ticks() {
        let mut state = TitleState::default();
        state.show(&A, Kind::Biome);
        state.tick();
        assert_eq!(state.visible(0.5), Some((&A, 0.0625)));
    }

    #[test]
    fn a_waiting_biome_shortens_the_hold_and_the_newest_one_wins() {
        let mut state = TitleState::default();
        state.show(&A, Kind::Biome);
        state.show(&B, Kind::Biome);
        state.show(&C, Kind::Biome);
        let played = play(&mut state, 120);
        // The tick that reaches full opacity, then the least a hold can be.
        assert_eq!(count(&played, "a", 1.0), 21);
        assert_eq!(count(&played, "a", 0.0625), 1, "the fade out is whole");
        assert!(played.iter().all(|p| p.0 != "b"));
        assert_eq!(count(&played, "c", 1.0), 41);
    }

    #[test]
    fn a_dimension_plays_whole_and_the_biome_follows_after_a_pause() {
        let mut state = TitleState::default();
        state.show(&A, Kind::Dimension);
        state.show(&B, Kind::Biome);
        let played = play(&mut state, 140);
        assert_eq!(count(&played, "a", 1.0), 41);
        let gone = played.iter().position(|p| p.0.is_empty()).unwrap();
        let next = played.iter().position(|p| p.0 == "b").unwrap();
        assert_eq!(next - gone, 11);
        assert_eq!(count(&played, "b", 1.0), 41);
    }

    #[test]
    fn coming_back_lets_the_title_play_on_alone() {
        let mut state = TitleState::default();
        state.show(&A, Kind::Biome);
        play(&mut state, 4);
        state.show(&B, Kind::Biome);
        state.show(&A, Kind::Biome);
        assert_eq!(state.visible(1.0), Some((&A, 0.5)), "not restarted");
        let played = play(&mut state, 120);
        assert_eq!(count(&played, "a", 1.0), 41);
        assert!(played.iter().all(|p| p.0 != "b"));
    }

    #[test]
    fn only_a_waiting_biome_is_dropped() {
        let mut state = TitleState::default();
        state.show(&A, Kind::Biome);
        state.show(&B, Kind::Biome);
        state.drop_waiting();
        assert!(play(&mut state, 120).iter().all(|p| p.0 != "b"));
        state.show(&A, Kind::Biome);
        state.show(&B, Kind::Dimension);
        state.drop_waiting();
        assert!(play(&mut state, 120).iter().any(|p| p.0 == "b"));
    }
}
