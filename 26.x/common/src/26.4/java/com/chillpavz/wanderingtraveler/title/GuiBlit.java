package com.chillpavz.wanderingtraveler.title;

import com.chillpavz.wanderingtraveler.Constants;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.GuiPipeline;
import net.minecraft.resources.Identifier;

/**
 * The faded GUI blit for the 26.4 band.
 *
 * <p>26.4 passes a {@code GuiPipeline} where 26.1 to 26.3 passed a {@code RenderPipeline}, and
 * {@code RenderPipelines.GUI_TEXTURED} is gone; {@code GuiPipeline.TEXTURED} is its successor.
 * The 26.4 jar serves 26.4 alone, so this is a plain call.
 *
 * <p>DEGRADE, NEVER CRASH: if a call fails, it logs once and every title from then on draws
 * as plain text.
 */
final class GuiBlit {

    private static boolean failed;

    private GuiBlit() {
    }

    static boolean available() {
        return !failed;
    }

    /** The whole texture, {@code w x h}, at the pose origin, one source pixel per unit. */
    static void draw(GuiGraphicsExtractor gfx, Identifier texture, int w, int h, int argb) {
        try {
            gfx.blit(GuiPipeline.TEXTURED, texture, 0, 0, 0.0F, 0.0F, w, h, w, h, argb);
        } catch (Throwable t) {
            failed = true;
            Constants.LOG.warn("Title image draw failed; titles will show as plain text "
                    + "from now on ({})", t.toString());
        }
    }
}
