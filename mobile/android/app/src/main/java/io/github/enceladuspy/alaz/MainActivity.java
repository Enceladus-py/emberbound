package io.github.enceladuspy.alaz;

import android.os.Process;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.view.WindowManager;

import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.WindowInsetsControllerCompat;

import com.google.androidgamesdk.GameActivity;

/** The game's only screen. The game itself is Rust: see crates/android. */
public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("emberbound_android");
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
