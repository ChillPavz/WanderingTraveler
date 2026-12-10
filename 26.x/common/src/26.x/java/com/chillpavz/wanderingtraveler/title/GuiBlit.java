package com.chillpavz.wanderingtraveler.title;

import com.chillpavz.wanderingtraveler.Constants;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.resources.Identifier;

import java.lang.reflect.Field;
import java.lang.reflect.Method;

/**
 * The faded GUI blit for the 26.x band (26.1 to 26.3).
 *
 * <p>{@code GuiGraphicsExtractor.blit(RenderPipeline, Identifier, int x, int y, float u,
 * float v, int width, int height, int textureWidth, int textureHeight, int argb)}, found once
 * by reflection, and the pipeline to pass it.
 *
 * <p><b>WHY REFLECTION: ONE JAR SERVES 26.1 TO 26.3, AND 26.3 MOVED THE TYPE.</b>
 * {@code RenderPipeline} is {@code com.mojang.blaze3d.pipeline} on 26.1 and 26.2 and
 * {@code com.mojang.renderpearl.api.pipeline} on 26.3, so a direct call compiled here names
 * the 26.2 class and throws {@code NoSuchMethodError} on 26.3. The method's name and every
 * other parameter are the same on all of them, so the type is taken from the
 * {@code GUI_TEXTURED} field itself and never written down. 26.x is not obfuscated, so the
 * name is stable. 26.4 takes a {@code GuiPipeline} instead and has its own jar.
 *
 * <p>DEGRADE, NEVER CRASH: if the lookup or a call fails, it logs once and every title from
 * then on draws as plain text.
 */
final class GuiBlit {

    private static Method blit;
    private static Object pipeline;
    private static boolean lookedUp;

    private GuiBlit() {
    }

    static boolean available() {
        if (!lookedUp) {
            lookedUp = true;
            try {
                Field field = RenderPipelines.class.getField("GUI_TEXTURED");
                Method method = GuiGraphicsExtractor.class.getMethod("blit", field.getType(),
                        Identifier.class, int.class, int.class, float.class, float.class,
                        int.class, int.class, int.class, int.class, int.class);
                pipeline = field.get(null);
                blit = method;
            } catch (Throwable t) {
                Constants.LOG.warn("No GUI blit found on this version; titles will show as "
                        + "plain text ({})", t.toString());
            }
        }
        return blit != null;
    }

    /** The whole texture, {@code w x h}, at the pose origin, one source pixel per unit. */
    static void draw(GuiGraphicsExtractor gfx, Identifier texture, int w, int h, int argb) {
        try {
            blit.invoke(gfx, pipeline, texture, 0, 0, 0.0F, 0.0F, w, h, w, h, argb);
        } catch (Throwable t) {
            blit = null;
            Constants.LOG.warn("Title image draw failed; titles will show as plain text "
                    + "from now on ({})", t.toString());
        }
    }
}
