package io.github.enceladuspy.alaz;

import android.graphics.Color;
import android.os.Bundle;
import android.os.Process;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.system.ErrnoException;
import android.system.Os;
import android.util.Log;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.webkit.WebView;

import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.WindowInsetsControllerCompat;

import com.google.androidgamesdk.GameActivity;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

/** The game's only screen. The game itself is Rust: see crates/android. */
public class MainActivity extends GameActivity {
    static {
        if (BuildConfig.TEST_EDITION) {
            try {
                Os.setenv("ALAZ_TEST_EDITION", "1", true);
            } catch (ErrnoException error) {
                Log.e("Alaz", "not a test edition", error);
            }
        }
        System.loadLibrary("emberbound_android");
    }

    /** Milliseconds the loading screen takes to fill its bar and fade once
     * the game draws, and the longest it stays should the game never say so. */
    private static final int LOADING_GOES = 1200;
    private static final int LOADING_LONGEST = 45_000;

    /** The loading screen, over the game until it draws. */
    private WebView loading;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        try {
            showLoading();
        } catch (RuntimeException error) {
            // A phone whose WebView is missing or being updated: the game
            // starts all the same, from a dark screen.
            Log.w("Alaz", "no loading screen", error);
            loading = null;
        }
    }

    /** Shows the web page's loading screen (index.html), which the build
     * packs into the app. */
    private void showLoading() {
        loading = new WebView(this);
        loading.setBackgroundColor(getColor(R.color.background));
        loading.getSettings().setJavaScriptEnabled(true);
        // The keys and the Back button stay the game's.
        loading.setFocusable(false);
        addContentView(loading, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        loading.loadUrl("file:///android_asset/loading.html?lang=" + language());
        loading.postDelayed(this::takeLoadingAway, LOADING_LONGEST);
    }

    /** The language of the game's save, `en` before there is one. */
    private String language() {
        File save = new File(getFilesDir(), "emberbound-profile.txt");
        try {
            for (String line : Files.readAllLines(save.toPath(), StandardCharsets.UTF_8)) {
                if (line.equals("settings.language=tr")) return "tr";
            }
        } catch (IOException | RuntimeException error) {
            // No save yet.
        }
        return "en";
    }

    /** The game draws: called by it, from its own thread (src/loading.rs). */
    public void gameReady() {
        runOnUiThread(() -> {
            if (loading == null) return;
            loading.setBackgroundColor(Color.TRANSPARENT);
            loading.evaluateJavascript("document.body.style.background = 'transparent';"
                    + "document.documentElement.style.background = 'transparent';"
                    + "document.getElementById('loading').setAttribute('data-ready', '')", null);
            loading.postDelayed(this::takeLoadingAway, LOADING_GOES);
        });
    }

    private void takeLoadingAway() {
        if (loading == null) return;
        ((ViewGroup) loading.getParent()).removeView(loading);
        loading.destroy();
        loading = null;
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            fillTheScreen();
        }
    }

    /** Hides the system's bars (a swipe from the edge shows them for a moment)
     * and keeps the screen on, since a fight can go on without a new touch. */
    private void fillTheScreen() {
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        WindowInsetsControllerCompat bars =
                WindowCompat.getInsetsController(getWindow(), getWindow().getDecorView());
        bars.setSystemBarsBehavior(
                WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
        bars.hide(WindowInsetsCompat.Type.systemBars());
    }

    /** A buzz of `milliseconds`, asked for by the game (src/haptics.rs). */
    public void vibrate(int milliseconds) {
        Vibrator vibrator = getSystemService(Vibrator.class);
        if (vibrator != null && vibrator.hasVibrator()) {
            vibrator.vibrate(VibrationEffect.createOneShot(
                    milliseconds, VibrationEffect.DEFAULT_AMPLITUDE));
        }
    }

    /** Ends the process with its activity. The game's event loop never ends by
     * itself and can start only once in a process, so waiting for it here would
     * hang, and opening the game again would crash. The profile was saved when
     * the game went into the background. */
    @Override
    protected void onDestroy() {
        Process.killProcess(Process.myPid());
        super.onDestroy();
    }
}
