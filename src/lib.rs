//! Wandering Traveler for Horizon: a title image fades in at the top of the screen when the player
//! enters a biome or a dimension.
mod title_state;
mod titles;
mod tracker;
mod world;

use std::sync::Mutex;

use mod_api::{
    ClientHost, ClientPlayerLoggingOutEvent, ClientTickPostEvent, GuiDraw, GuiLayer,
    GuiLayerDrawEvent, GuiLayerPlacement, Hooks, Identifier, RegisterGuiLayersEvent,
    RegistrationContext, RenderFramePreEvent,
};
use title_state::TitleState;
use tracker::Tracker;
use world::ClientWorld;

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
    /// The title of a biome or a dimension.
    fn of(id: &str) -> Option<&'static Title> {
        titles::TITLES.iter().find(|title| title.id == id)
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

#[derive(Default)]
struct State {
    tracker: Tracker,
    titles: TitleState,
    partial: f32,
    draw_failed: bool,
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

#[mod_api::horizon_mod]
impl Hooks for WanderingTraveler {
    fn register_gui_layers(&self, _: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        event.layers.push(GuiLayer {
            id: LAYER.into(),
            placement: GuiLayerPlacement::Below("minecraft:title".into()),
        });
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let state = &mut *self.state();
        state.titles.tick();
        // No level is a portal as often as it is the title screen, so nothing is forgotten here.
        if let Some(world) = ClientWorld::new(host) {
            state.tracker.tick(&world, &mut state.titles);
        }
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        let state = &mut *self.state();
        state.tracker.clear();
        state.titles.clear();
    }

    fn render_frame_pre(&self, _: &mut dyn ClientHost, event: &mut RenderFramePreEvent) {
        self.state().partial = event.world_partial_tick;
    }

    fn gui_layer_draw(&self, _: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        if event.layer != LAYER {
            return;
        }
        let mut state = self.state();
        let Some((title, alpha)) = state.titles.visible(state.partial) else {
            return;
        };
        let opacity = (alpha * 255.0).round() as u32;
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
