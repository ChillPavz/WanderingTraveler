//! Wandering Traveler for Horizon: a biome's title image fades in at the top of the screen when
//! the player enters that biome.
mod fade;
mod titles;

use std::sync::Mutex;

use fade::Fade;
use mod_api::{
    ClientHost, ClientTickPostEvent, GuiDraw, GuiLayer, GuiLayerDrawEvent, GuiLayerPlacement,
    Hooks, Identifier, RegisterGuiLayersEvent, RegistrationContext, RenderFramePreEvent,
};

const LAYER: &str = "wanderingtraveler:title";

/// The size and place of a title, in GUI pixels: the Java edition's defaults.
const HEIGHT_UNITS: f32 = 12.0;
const TOP_MARGIN: f32 = 30.0;
const EDGE_MARGIN: f32 = 8.0;

/// One title image; `width` and `height` are its pixels.
#[derive(Debug, PartialEq, Eq)]
pub struct Title {
    pub id: &'static str,
    pub texture: &'static str,
    pub width: i32,
    pub height: i32,
}

impl Title {
    fn of(biome: &str) -> Option<&'static Title> {
        titles::TITLES.iter().find(|title| title.id == biome)
    }

    /// `[x, y, w, h]` on a screen `width` GUI pixels wide: centred, smaller only when it would
    /// not fit.
    fn place(&self, width: f32) -> [i32; 4] {
        let units = self.width as f32 * HEIGHT_UNITS / self.height as f32;
        // Longer names are drawn a little smaller.
        let scale = match units {
            u if u <= 85.0 => 3.0,
            u if u <= 120.0 => 2.75,
            _ => 2.5,
        };
        let scale = f32::min(scale, (width - 2.0 * EDGE_MARGIN).max(1.0) / units);
        let [w, h] = [units * scale, HEIGHT_UNITS * scale];
        let x = (width - w.round()) * 0.5;
        [x, TOP_MARGIN, w, h].map(|v| v.round() as i32)
    }
}

/// Where the player was last tick, and the title that is showing.
#[derive(Default)]
struct State {
    dimension: Option<&'static str>,
    biome: Option<String>,
    title: Option<&'static Title>,
    fade: Fade,
    partial: f32,
    draw_failed: bool,
}

impl State {
    /// The player stands in `biome`; true when that is a new biome with a title of its own.
    fn enter(&mut self, dimension: &'static str, biome: String) -> bool {
        if self.dimension != Some(dimension) {
            // A title of the world just left has nothing to say about this one.
            self.leave();
            self.dimension = Some(dimension);
        }
        if self.biome.as_ref() == Some(&biome) {
            return false;
        }
        let title = Title::of(&biome);
        self.biome = Some(biome);
        // A title on screen always plays to its end; coming back during it does not restart it.
        if title.is_none() || !self.fade.is_gone() {
            return false;
        }
        self.title = title;
        self.fade.start();
        true
    }

    fn leave(&mut self) {
        self.dimension = None;
        self.biome = None;
        self.title = None;
        self.fade = Fade::default();
    }
}

#[derive(Default)]
struct WanderingTraveler(Mutex<State>);

impl WanderingTraveler {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// The biome at the player's feet. None for a chunk that has not arrived yet.
fn biome_here(host: &dyn ClientHost) -> Option<String> {
    let [x, y, z] = host.local_player()?.entity().position(host)?;
    let block = [x, y, z].map(|v| v.floor() as i32);
    host.client_session()
        .client_level()?
        .client_biome(host, block)
}

#[mod_api::horizon_mod]
impl Hooks for WanderingTraveler {
    fn register_gui_layers(&self, _: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        event.layers.push(GuiLayer {
            id: LAYER.into(),
            placement: GuiLayerPlacement::Below("minecraft:title".into()),
        });
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let mut state = self.state();
        state.fade.tick();
        if host.client_session().client_level().is_none() {
            state.leave();
            return;
        }
        let Some(biome) = biome_here(host) else {
            return;
        };
        if state.enter(host.dimension(), biome) {
            eprintln!(
                "[wanderingtraveler] title for {}",
                state.biome.as_deref().unwrap_or_default()
            );
        }
    }

    fn render_frame_pre(&self, _: &mut dyn ClientHost, event: &mut RenderFramePreEvent) {
        self.state().partial = event.world_partial_tick;
    }

    fn gui_layer_draw(&self, _: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        if event.layer != LAYER {
            return;
        }
        let mut state = self.state();
        let Some(title) = state.title else {
            return;
        };
        let opacity = (state.fade.alpha(state.partial) * 255.0).round() as u32;
        if opacity == 0 || state.draw_failed {
            return;
        }
        let Ok(id) = Identifier::parse(title.texture) else {
            return;
        };
        let [x, y, w, h] = title.place(event.draw.size()[0]);
        let size = [title.width, title.height];
        let drawn = event.draw.gui_paint_checked(&[GuiDraw::Texture {
            id,
            x,
            y,
            w,
            h,
            uv: [0.0, 0.0],
            src: size,
            tex: size,
            color: opacity << 24 | 0x00FF_FFFF,
        }]);
        if let Err(why) = drawn {
            // Once: a title that cannot be drawn must not fill the log every frame.
            state.draw_failed = true;
            eprintln!(
                "[wanderingtraveler] titles are off, {} was refused: {why:?}",
                title.texture
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OVERWORLD: &str = "minecraft:overworld";

    fn play_out(state: &mut State) {
        while !state.fade.is_gone() {
            state.fade.tick();
        }
    }

    #[test]
    fn a_title_starts_on_entering_its_biome_and_not_while_standing_in_it() {
        let mut state = State::default();
        assert!(state.enter(OVERWORLD, "minecraft:plains".into()));
        play_out(&mut state);
        assert!(!state.enter(OVERWORLD, "minecraft:plains".into()));
        assert!(!state.enter(OVERWORLD, "somemod:no_title".into()));
        assert!(state.enter(OVERWORLD, "minecraft:plains".into()));
    }

    #[test]
    fn stepping_out_and_back_does_not_restart_a_title() {
        let mut state = State::default();
        assert!(state.enter(OVERWORLD, "minecraft:plains".into()));
        (0..4).for_each(|_| state.fade.tick());
        state.enter(OVERWORLD, "somemod:no_title".into());
        assert!(!state.enter(OVERWORLD, "minecraft:plains".into()));
        assert_eq!(state.fade.alpha(1.0), 0.5);
    }

    #[test]
    fn changing_dimension_drops_the_title() {
        let mut state = State::default();
        state.enter(OVERWORLD, "minecraft:plains".into());
        state.enter("minecraft:the_nether", "somemod:no_title".into());
        assert!(state.fade.is_gone());
        assert_eq!(state.title, None);
    }

    #[test]
    fn a_title_is_centred_and_shrinks_only_when_it_does_not_fit() {
        let title = Title {
            id: "a:b",
            texture: "a:b.png",
            width: 960,
            height: 288,
        };
        // 40 units wide at scale 3.
        assert_eq!(title.place(480.0), [180, 30, 120, 36]);
        assert_eq!(title.place(76.0), [8, 30, 60, 18]);
    }

    #[test]
    fn every_shipped_title_is_an_id_the_game_can_look_up() {
        assert!(!titles::TITLES.is_empty());
        for title in titles::TITLES {
            assert!(Identifier::parse(title.id).is_ok(), "{}", title.id);
            assert!(
                Identifier::parse(title.texture).is_ok(),
                "{}",
                title.texture
            );
        }
    }
}
