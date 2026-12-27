package io.github.enceladuspy.alaz;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Rect;
import android.os.SystemClock;
import android.view.MotionEvent;
import android.view.View;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** The loading screen: the web page's scene (index.html), the camp at night
 * over a bar, drawn here because a WebView takes longer to start than the
 * game does. The sprites and the font are the page's own, which the build
 * packs as `loading-art.txt`; a change to the scene there is made here too.
 *
 * Every pixel of a small picture is a few of the screen's. */
class LoadingScreen extends View {
    private static final String DIGITS = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    private static final int[] SKY = {
            0xff12101a, 0xff1a1428, 0xff281a38, 0xff3d2142, 0xff5b2a47, 0xff7f3a48, 0xffa5524a};
    private static final int[] BAR = {
            0xfffacd4e, 0xfffdf1b0, 0xfffacd4e, 0xfff5932e, 0xfff5932e, 0xffee6a4c, 0xffc23a3e};
    private static final int[] TITLE = {
            0xfffdf1b0, 0xfffacd4e, 0xfffacd4e, 0xfff5932e, 0xfff5932e, 0xffee6a4c, 0xffc23a3e};
    private static final int[] DITHER = {0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5};
    private static final int NIGHT = 0xff12101a;
    /** How long the full bar and then the fade take, in seconds. */
    private static final float FADE = 0.35f;

    /** A letter: its width, its rise above the capitals and its rows as bits. */
    private static class Glyph {
        int width;
        int rise;
        int[] rows;
    }

    private final Map<String, Bitmap[]> art = new HashMap<>();
    private final Map<Character, Glyph> font = new HashMap<>();
    /** Colours the boxes, and lays the picture on the screen. */
    private final Paint paint = new Paint();
    /** The picture's place on the screen: the same scale both ways. */
    private final Rect place = new Rect();
    private final String words;
    private final Runnable gone;

    private Bitmap backdrop;
    private Bitmap picture;
    private int width;
    private int height;
    private int ground;
    private int moonX;
    private int moonY;

    /** When it was first drawn, so that the bar starts empty; 0 before. */
    private long started;
    private long last;
    private float shown;
    private float left = 1;
    private boolean ready;

    /** `gone` is run once the game is ready and the screen has faded. */
    LoadingScreen(Context context, boolean turkish, Runnable gone) throws IOException {
        super(context);
        this.gone = gone;
        words = turkish ? "EJDER UYANIYOR" : "WAKING THE DRAGON";
        // Since Android 10 a paint smooths the pictures it scales, which
        // smears pixel art.
        paint.setFilterBitmap(false);
        read(context);
    }

    /** The game draws: the bar fills, and the screen fades. */
    void ready() {
        ready = true;
    }

    /** Nothing under it is pressed by accident. */
    @Override
    public boolean onTouchEvent(MotionEvent event) {
        return true;
    }

    private void read(Context context) throws IOException {
        Pattern sprite = Pattern.compile("(\\w+): \\{ width: (\\d+), colors: \\[(.*?)], frames: \\[(.*?)] \\}");
        Pattern letter = Pattern.compile("\"(.)\": \\[(\\d+),(\\d+),\\[(.*?)]]");
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(
                context.getAssets().open("loading-art.txt"), StandardCharsets.UTF_8))) {
            for (String line; (line = reader.readLine()) != null; ) {
                Matcher found = sprite.matcher(line);
                if (found.find()) {
                    String[] colors = found.group(3).replace("\"", "").split(",");
                    String[] frames = found.group(4).replace("\"", "").split(",");
                    Bitmap[] drawn = new Bitmap[frames.length];
                    for (int i = 0; i < frames.length; i++) {
                        drawn[i] = frame(Integer.parseInt(found.group(2)), colors, frames[i]);
                    }
                    art.put(found.group(1), drawn);
                    continue;
                }
                found = letter.matcher(line);
                if (found.find()) {
                    Glyph glyph = new Glyph();
                    glyph.width = Integer.parseInt(found.group(2));
                    glyph.rise = Integer.parseInt(found.group(3));
                    String[] rows = found.group(4).split(", *");
                    glyph.rows = new int[rows.length];
                    for (int i = 0; i < rows.length; i++) glyph.rows[i] = Integer.parseInt(rows[i]);
                    font.put(found.group(1).charAt(0), glyph);
                }
            }
        }
        for (String name : new String[] {"fire", "yurt", "hero", "hatchling", "drake"}) {
            if (!art.containsKey(name)) throw new IOException("no " + name + " in the loading art");
        }
    }

    private static Bitmap frame(int width, String[] colors, String pixels) {
        int[] argb = new int[pixels.length()];
        for (int i = 0; i < argb.length; i++) {
            int index = DIGITS.indexOf(pixels.charAt(i));
            if (index < 0) continue;
            // `#rrggbbaa`
            int rgba = (int) Long.parseLong(colors[index].substring(1), 16);
            argb[i] = rgba >>> 8 | rgba << 24;
        }
        return Bitmap.createBitmap(argb, width, argb.length / width, Bitmap.Config.ARGB_8888);
    }

    /** `sprite` with `color` over it, `share` of the way. */
    private static Bitmap shaded(Bitmap sprite, int color, float share) {
        Bitmap out = sprite.copy(Bitmap.Config.ARGB_8888, true);
        for (int y = 0; y < out.getHeight(); y++) {
            for (int x = 0; x < out.getWidth(); x++) {
                int pixel = out.getPixel(x, y);
                int mixed = pixel & 0xff000000;
                for (int shift = 0; shift <= 16; shift += 8) {
                    int from = pixel >> shift & 0xff;
                    int to = color >> shift & 0xff;
                    mixed |= Math.round(from + (to - from) * share) << shift;
                }
                out.setPixel(x, y, mixed);
            }
        }
        return out;
    }

    /** The same scatter every time. */
    private static double noise(double n) {
        double x = Math.sin(n * 127.1 + 11.7) * 43758.5453;
        return x - Math.floor(x);
    }

    private static double dither(int x, int y) {
        return (DITHER[(y & 3) * 4 + (x & 3)] + 0.5) / 16;
    }

    private void box(Canvas canvas, int color, int x, int y, int w, int h) {
        paint.setColor(color);
        canvas.drawRect(x, y, x + w, y + h, paint);
    }

    private int measure(String text, int size) {
        int x = -size;
        for (char c : text.toCharArray()) {
            Glyph glyph = font.get(c);
            x += ((glyph == null ? 3 : glyph.width) + 1) * size;
        }
        return x;
    }

    /** Writes `text`, each row of it in its colour of `colors` if there are several. */
    private void write(Canvas canvas, String text, int x, int y, int size, int... colors) {
        for (char c : text.toCharArray()) {
            Glyph glyph = font.get(font.containsKey(c) ? c : ' ');
            for (int row = 0; row < glyph.rows.length; row++) {
                int up = row - glyph.rise;
                int color = colors[Math.max(0, Math.min(up, colors.length - 1))];
                for (int px = 0; px < glyph.width; px++) {
                    if ((glyph.rows[row] >> (glyph.width - 1 - px) & 1) != 0) {
                        box(canvas, color, x + px * size, y + up * size, size, size);
                    }
                }
            }
            x += (glyph.width + 1) * size;
        }
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldW, int oldH) {
        if (w == 0 || h == 0) return;
        // Whole pixels of the screen, so every pixel of the art is as large.
        int scale = Math.max(1, (int) Math.min(w / 200.0, h / 124.0));
        width = (int) Math.ceil((double) w / scale);
        height = (int) Math.ceil((double) h / scale);
        // Rounded up, it may reach a little past the right and bottom edges.
        place.set(0, 0, width * scale, height * scale);
        ground = (int) Math.round(height * 0.68);
        moonX = (int) Math.round(width * 0.85);
        moonY = (int) Math.round(height * 0.26);
        picture = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
        backdrop = Bitmap.createBitmap(standing(), width, height, Bitmap.Config.ARGB_8888)
                .copy(Bitmap.Config.ARGB_8888, true);
        Canvas canvas = new Canvas(backdrop);
        // Two yurts, the far one in the dark.
        Bitmap yurt = art.get("yurt")[0];
        canvas.drawBitmap(shaded(yurt, 0x1a1428, 0.2f), width / 2 - 78, ground - 25, null);
        mirrored(canvas, shaded(yurt, 0x1a1428, 0.53f), width / 2 + 100, ground - 28);
        // The title.
        int x = Math.round((width - measure("ALAZAR", 3)) / 2f);
        write(canvas, "ALAZAR", x + 1, 16, 3, NIGHT);
        write(canvas, "ALAZAR", x, 14, 3, TITLE);
        x = Math.round((width - measure("DRAGON OF EMBERS", 1)) / 2f);
        write(canvas, "DRAGON OF EMBERS", x + 1, 42, 1, NIGHT);
        write(canvas, "DRAGON OF EMBERS", x, 41, 1, 0xffefdba6);
    }

    /** The sky, the moon, the mountains and the steppe. */
    private int[] standing() {
        int[] out = new int[width * height];
        int middle = width / 2;
        for (int y = 0; y < ground; y++) {
            double band = Math.pow((double) y / ground, 1.5) * (SKY.length - 1);
            int low = (int) band;
            for (int x = 0; x < width; x++) {
                int color = SKY[band - low > dither(x, y) ? low + 1 : low];
                double far = Math.hypot(x - moonX, y - moonY);
                if (far < 17.5) {
                    color = Math.hypot(x - moonX + 4, y - moonY + 4) < 14 ? 0xfffdf1b0 : 0xffefdba6;
                } else if (far < 34 && (34 - far) / 34 > dither(x, y)) {
                    color = 0xff5b3a55;
                }
                out[y * width + x] = color;
            }
        }
        for (int[] spot : new int[][] {{-7, -5, 4}, {4, 3, 5}, {-3, 7, 3}, {6, -8, 2}}) {
            for (int y = 0; y < spot[2] - 1; y++) {
                for (int x = 0; x < spot[2]; x++) dot(out, moonX + spot[0] + x, moonY + spot[1] + y, 0xffdcc084);
            }
        }
        // Two ranges of mountains, the nearer the darker, snow on the far one.
        range(out, 46, 58, 3, 0xff33203f, 0xff8a6a86);
        range(out, 24, 31, 17, 0xff241a33, 0);
        // The steppe, warmed by the fire.
        for (int y = ground; y < height; y++) {
            for (int x = 0; x < width; x++) {
                double warm = 1 - Math.hypot((x - middle) / 84.0, (y - ground - 9) / 20.0)
                        + (dither(x, y) - 0.5) * 0.35;
                out[y * width + x] = warm > 0.72 ? 0xffa5583a : warm > 0.48 ? 0xff74402f
                        : warm > 0.22 ? 0xff3f3336 : y == ground ? 0xff2b3040 : 0xff1f2430;
            }
        }
        for (int i = 0; i < width / 3; i++) {
            int x = (int) (noise(i + 500) * width);
            int y = ground + 2 + (int) (noise(i + 900) * (height - ground));
            dot(out, x, y, Math.abs(x - middle) < 60 ? 0xffc98a4a : 0xff33405a);
            dot(out, x + 1, y - 1, 0xff2b3040);
        }
        return out;
    }

    private void dot(int[] out, int x, int y, int color) {
        if (x >= 0 && y >= 0 && x < width && y < height) out[y * width + x] = color;
    }

    private void range(int[] out, int tall, int wide, int seed, int color, int snow) {
        for (int x = 0; x < width; x++) {
            double at = (x - width / 2.0) / wide + 100;
            double peak = Math.floor(at);
            double way = Math.abs(at - peak - 0.5) * 2;
            int crag = (int) Math.round(noise(Math.floor(x / 3.0) + seed) * 3);
            int high = (int) Math.round((0.45 + 0.55 * noise(peak + seed)) * tall * (1 - way)) + crag;
            for (int y = ground - high; y < ground; y++) dot(out, x, y, color);
            if (snow != 0 && high > tall * 0.5) {
                for (int y = 0; y < 2 + crag; y++) dot(out, x, ground - high + y, snow);
            }
        }
    }

    /** `sprite` the other way round, its right edge at `right`. */
    private static void mirrored(Canvas canvas, Bitmap sprite, int right, int y) {
        canvas.save();
        canvas.translate(right, y);
        canvas.scale(-1, 1);
        canvas.drawBitmap(sprite, 0, 0, null);
        canvas.restore();
    }

    @Override
    protected void onDraw(Canvas screen) {
        if (picture == null) return;
        long now = SystemClock.uptimeMillis();
        if (started == 0) started = last = now;
        float seconds = Math.min((now - last) / 1000f, 0.1f);
        last = now;
        // Nobody knows how long a phone takes: quick at first, never quite full.
        float target = ready ? 1 : (float) (0.99 * (1 - Math.exp(-(now - started) / 2500.0)));
        shown += (target - shown) * Math.min(seconds * (ready ? 14 : 6), 1);
        if (ready && shown > 0.995f) left -= seconds / FADE;
        if (left <= 0) {
            post(gone);
            return;
        }
        draw(new Canvas(picture), now - started);
        paint.setAlpha(Math.round(left * 255));
        screen.drawBitmap(picture, null, place, paint);
        paint.setAlpha(255);
        postInvalidateOnAnimation();
    }

    private void draw(Canvas canvas, long now) {
        int beat = (int) (now / 125);
        int middle = width / 2;
        canvas.drawBitmap(backdrop, 0, 0, null);
        for (int i = 0; i < 40; i++) {
            int x = (int) (noise(i) * width);
            int y = (int) (noise(i + 60) * ground * 0.55);
            boolean title = y > 6 && y < 52 && Math.abs(x - middle) < 58;
            if (title || Math.hypot(x - moonX, y - moonY) < 24) continue;
            boolean bright = noise(i + Math.floor(now / 700.0 + noise(i) * 9)) > 0.25;
            box(canvas, bright ? 0xffefdba6 : 0xff5b3a55, x, y, 1, 1);
        }
        // A grown dragon flies across the moon, again and again.
        Bitmap[] drake = art.get("drake");
        canvas.save();
        Path moon = new Path();
        moon.addCircle(moonX + 0.5f, moonY + 0.5f, 17.5f, Path.Direction.CW);
        canvas.clipPath(moon);
        canvas.drawBitmap(silhouette(drake[(int) (now / 130) % drake.length]),
                Math.round(moonX - 70 + now / 70f % 140),
                Math.round(moonY - 10 + Math.sin(now / 700.0) * 2), null);
        canvas.restore();
        // The camp: the hero and the hatchling by the fire.
        int breath = (int) (now / 520) % 2;
        Bitmap[] hatchling = art.get("hatchling");
        Bitmap[] fire = art.get("fire");
        canvas.drawBitmap(art.get("hero")[breath], middle - 34, ground - 4, null);
        mirrored(canvas, hatchling[(int) (now / 260) % hatchling.length], middle + 32, ground - 1 + breath);
        canvas.drawBitmap(fire[beat % fire.length], middle - 16, ground - 18, null);
        for (int i = 0; i < 14; i++) {
            double life = (now / 2600.0 + noise(i + 30)) % 1;
            if (life >= 0.92) continue;
            double sway = Math.sin(now / 500.0 + i * 2) * 4 * life;
            box(canvas, life < 0.35 ? 0xfffacd4e : life < 0.7 ? 0xfff5932e : 0xffc23a3e,
                    (int) Math.round(middle - 7 + noise(i) * 14 + sway),
                    (int) Math.round(ground - 8 - life * 58), 1, 1);
        }
        bar(canvas, beat);
    }

    private final Map<Bitmap, Bitmap> dark = new HashMap<>();

    private Bitmap silhouette(Bitmap sprite) {
        return dark.computeIfAbsent(sprite, lit -> shaded(lit, 0x1b1428, 1));
    }

    private void bar(Canvas canvas, int beat) {
        int wide = Math.min(width - 40, 168);
        int x = Math.round((width - wide) / 2f);
        int y = height - 14;
        String line = words + " " + (int) (shown * 100) + "%";
        int at = Math.round((width - measure(line, 1)) / 2f);
        write(canvas, line, at + 1, y - 11, 1, NIGHT);
        write(canvas, line, at, y - 12, 1, 0xffefdba6);
        box(canvas, NIGHT, x - 2, y - 1, wide + 4, 9);
        box(canvas, NIGHT, x - 1, y - 2, wide + 2, 11);
        box(canvas, 0xff8a5a3a, x - 1, y, wide + 2, 7);
        box(canvas, 0xff8a5a3a, x, y - 1, wide, 9);
        box(canvas, 0xff231c33, x, y, wide, 7);
        int full = Math.round(wide * shown);
        for (int row = 0; row < BAR.length; row++) box(canvas, BAR[row], x, y + row, full, 1);
        // Heat runs along it, and its end burns.
        for (int i = 0; i < full; i++) {
            if (noise(i - beat * 2 + 4000) > 0.86) box(canvas, 0xfffdf1b0, x + i, y + 2 + i % 3, 1, 1);
        }
        if (full > 1 && full < wide) {
            box(canvas, 0xfffbf7ec, x + full - 1, y, 1, 7);
            for (int i = 0; i < 4; i++) {
                box(canvas, i % 2 != 0 ? 0xfff5932e : 0xfffacd4e,
                        x + full - 2 + (int) (noise(beat + i * 7) * 4),
                        y - 1 - (int) (noise(beat * 3 + i) * 5), 1, 1);
            }
        }
    }
}
