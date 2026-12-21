package com.chillpavz.wanderingtraveler;

import com.chillpavz.wanderingtraveler.title.TitleRenderer;
import net.minecraft.resources.Identifier;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.client.event.RegisterHudLayersEvent;
import net.neoforged.neoforge.client.gui.VanillaHudLayers;

/**
 * Registers the title layer. Its own class per band because the event's name is per band:
 * NeoForge 26.4.0.6-beta renamed RegisterGuiLayersEvent and VanillaGuiLayers to
 * RegisterHudLayersEvent and VanillaHudLayers.
 */
final class TitleLayer {

    private TitleLayer() {
    }

    /** A MOD bus event; registering it on the game bus fails silently. */
    static void register(IEventBus modBus) {
        modBus.addListener(RegisterHudLayersEvent.class, event ->
                // Below the vanilla title layer, so a /title from a datapack or another mod
                // still draws over ours rather than being hidden by it.
                event.registerBelow(VanillaHudLayers.TITLE,
                        Identifier.fromNamespaceAndPath(Constants.MOD_ID, "biome_title"),
                        TitleRenderer::render));
    }
}
