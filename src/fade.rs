//! How opaque the title on screen is. Opacity is the state; a phase only says which way it moves,
//! so nothing on screen can jump. The numbers are the Java edition's defaults.

pub const FADE_IN_TICKS: u32 = 8;
pub const HOLD_TICKS: u32 = 40;
pub const FADE_OUT_TICKS: u32 = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Gone,
    FadeIn,
    Hold,
    FadeOut,
}

#[derive(Debug, Default)]
pub struct Fade {
    phase: Phase,
    alpha: f32,
    /// Last tick's opacity, so a frame between two ticks can sit between them.
    previous: f32,
    held: u32,
}

impl Fade {
    pub fn start(&mut self) {
        *self = Self {
            phase: Phase::FadeIn,
            ..Self::default()
        };
    }

    pub fn is_gone(&self) -> bool {
        self.phase == Phase::Gone
    }

    pub fn tick(&mut self) {
        self.previous = self.alpha;
        match self.phase {
            Phase::Gone => {}
            Phase::FadeIn => {
                self.alpha += 1.0 / FADE_IN_TICKS as f32;
                if self.alpha >= 1.0 {
                    self.alpha = 1.0;
                    self.phase = Phase::Hold;
                }
            }
            Phase::Hold => {
                self.held += 1;
                if self.held >= HOLD_TICKS {
                    self.phase = Phase::FadeOut;
                }
            }
            Phase::FadeOut => {
                self.alpha -= 1.0 / FADE_OUT_TICKS as f32;
                if self.alpha <= 0.0 {
                    *self = Self::default();
                }
            }
        }
    }

    /// Opacity `partial` of the way from the last tick to this one, 0 to 1.
    pub fn alpha(&self, partial: f32) -> f32 {
        (self.previous + (self.alpha - self.previous) * partial.clamp(0.0, 1.0)).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_fades_in_holds_and_fades_out_without_a_jump() {
        let mut fade = Fade::default();
        assert_eq!(fade.alpha(1.0), 0.0);
        fade.start();
        assert_eq!(fade.alpha(1.0), 0.0, "starts invisible");
        let mut seen = vec![0.0];
        while !fade.is_gone() {
            fade.tick();
            seen.push(fade.alpha(1.0));
            assert!(seen.len() < 200, "never ended");
        }
        // 8 ticks in, 40 held, 16 out, plus the starting sample.
        assert_eq!(seen.len(), 65);
        assert_eq!(seen[4], 0.5);
        assert!(seen[8..=48].iter().all(|a| *a == 1.0));
        assert_eq!(seen[56], 0.5);
        assert_eq!(seen[64], 0.0);
        assert!(seen.windows(2).all(|w| (w[1] - w[0]).abs() <= 0.125));
    }

    #[test]
    fn a_frame_sits_between_its_two_ticks() {
        let mut fade = Fade::default();
        fade.start();
        fade.tick();
        assert_eq!(fade.alpha(0.0), 0.0);
        assert_eq!(fade.alpha(0.5), 0.0625);
        assert_eq!(fade.alpha(1.0), 0.125);
    }
}
