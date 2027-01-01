package io.github.enceladuspy.alaz;

import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.content.res.Resources;
import android.net.Uri;
import android.os.Bundle;
import android.os.Process;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.system.ErrnoException;
import android.system.Os;
import android.util.Log;
import android.view.ViewGroup;
import android.view.WindowManager;

import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.WindowInsetsControllerCompat;

import com.google.androidgamesdk.GameActivity;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

import javax.net.ssl.HttpsURLConnection;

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

    /** Milliseconds the loading screen stays at most, should the game never
     * say that it draws. */
    private static final int LOADING_LONGEST = 45_000;

    /** How long sending play stats may take to connect, and to be answered. */
    private static final int STATS_PATIENCE = 10_000;

    /** Sends play stats, one batch after another, off the game's threads. */
    private final ExecutorService stats = Executors.newSingleThreadExecutor();

    /** Asks the day's ranking, apart from the stats so that neither waits for
     * the other; which ask is the last; and its answer. */
    private final ExecutorService ranking = Executors.newSingleThreadExecutor();
    private int rankingTurn;
    private String rankingAnswer;

    /** How long the ranking may take to be reached, and then to answer, in ms:
     * together less than the game waits, so that one ask never holds the next. */
    private static final int RANKING_PATIENCE = 5_000;

    /** The longest answer read, in bytes: a ranking is well under one. */
    private static final int MOST_ANSWER = 16_384;

    /** The loading screen, over the game until it draws. */
    private LoadingScreen loading;

    /** The player's Google Play Games account; none if the build has no IDs. */
    private PlayGamesAccount games;

    @Override
    protected void onCreate(Bundle state) {
        // Before the game starts, which asks for it from its own thread.
        if (PlayGamesAccount.offered()) games = new PlayGamesAccount(this);
        if (games != null && gamesLinked()) {
            try {
                games.start();
            } catch (RuntimeException error) {
                Log.w("Alaz", "Play Games did not start", error);
            }
        }
        super.onCreate(state);
        try {
            loading = new LoadingScreen(this, "tr".equals(language()), this::takeLoadingAway);
            addContentView(loading, new ViewGroup.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
            loading.postDelayed(this::gameReady, LOADING_LONGEST);
        } catch (IOException | RuntimeException error) {
            // The game starts all the same, from a dark screen.
            Log.w("Alaz", "no loading screen", error);
        }
    }

    /**
     * The game's language, as src/language.rs picks it: the one its save
     * keeps, else (no save, or one that follows the device) the phone's.
     */
    private String language() {
        String kept = null;
        File save = new File(getFilesDir(), "emberbound-profile.txt");
        try {
            for (String line : Files.readAllLines(save.toPath(), StandardCharsets.UTF_8)) {
                if (line.matches("settings\\.language=(en|tr)")) kept = line.substring(line.indexOf('=') + 1);
                if (line.equals("settings.language_by=device")) return deviceLanguage();
            }
        } catch (IOException | RuntimeException error) {
            // No save yet.
        }
        return kept != null ? kept : deviceLanguage();
    }

    /** Whether the player linked the game to their Google Play Games account, as
     * the save keeps it. */
    private boolean gamesLinked() {
        File save = new File(getFilesDir(), "emberbound-profile.txt");
        try {
            return Files.readAllLines(save.toPath(), StandardCharsets.UTF_8).contains("settings.game_account=1");
        } catch (IOException | RuntimeException error) {
            // No save yet.
            return false;
        }
    }

    /**
     * The phone's own language, not Locale.getDefault(): that is the first one
     * the app has resources for, which can be English on a Turkish phone.
     */
    private static String deviceLanguage() {
        return Resources.getSystem().getConfiguration().getLocales().get(0).getLanguage();
    }

    /** The game draws: called by it, from its own thread (src/loading.rs). */
    public void gameReady() {
        runOnUiThread(() -> {
            if (loading != null) loading.ready();
        });
    }

    private void takeLoadingAway() {
        if (loading == null) return;
        ((ViewGroup) loading.getParent()).removeView(loading);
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

    /** Opens the system's share sheet with `text`: called by the game, from
     * its own thread (crates/ui/src/share.rs). */
    public void share(String text) {
        Intent send = new Intent(Intent.ACTION_SEND)
                .setType("text/plain")
                .putExtra(Intent.EXTRA_TEXT, text);
        runOnUiThread(() -> startActivity(Intent.createChooser(send, null)));
    }

    /** Opens a web page in the phone's browser: called by the game, from its
     * own thread (crates/ui/src/share.rs). */
    public void openPage(String address) {
        Intent view = new Intent(Intent.ACTION_VIEW, Uri.parse(address));
        runOnUiThread(() -> {
            try {
                startActivity(view);
            } catch (ActivityNotFoundException noBrowser) {
                Log.w("Alaz", "No browser for " + address);
            }
        });
    }

    /** Sends a batch of play stats, of a player who shares them: called by the
     * game (src/analytics.rs) with the address, a line break and the batch. One
     * that does not get through is let go. */
    public void sendStats(String addressAndBatch) {
        int end = addressAndBatch.indexOf('\n');
        String address = addressAndBatch.substring(0, end);
        byte[] batch = addressAndBatch.substring(end + 1).getBytes(StandardCharsets.UTF_8);
        stats.execute(() -> {
            HttpsURLConnection connection = null;
            try {
                connection = (HttpsURLConnection) new URL(address).openConnection();
                connection.setConnectTimeout(STATS_PATIENCE);
                connection.setReadTimeout(STATS_PATIENCE);
                connection.setRequestMethod("POST");
                connection.setRequestProperty("Content-Type", "text/plain;charset=UTF-8");
                // The system's own names the phone's model.
                connection.setRequestProperty("User-Agent", "Alaz");
                connection.setDoOutput(true);
                connection.setFixedLengthStreamingMode(batch.length);
                try (OutputStream body = connection.getOutputStream()) {
                    body.write(batch);
                }
                int answer = connection.getResponseCode();
                if (answer >= 300) Log.w("Alaz", "play stats refused: " + answer);
            } catch (IOException | RuntimeException error) {
                Log.w("Alaz", "play stats not sent", error);
            } finally {
                if (connection != null) connection.disconnect();
            }
        });
    }

    /** Asks the day's ranking: called by the game (src/ranking.rs) with the
     * address, a line break and the request. {@link #rankingAnswer} has the
     * answer once it is there. */
    public void askRanking(String addressAndRequest) {
        int end = addressAndRequest.indexOf('\n');
        String address = addressAndRequest.substring(0, end);
        byte[] request = addressAndRequest.substring(end + 1).getBytes(StandardCharsets.UTF_8);
        int turn;
        synchronized (ranking) {
            turn = ++rankingTurn;
            rankingAnswer = null;
        }
        ranking.execute(() -> {
            String answer = post(address, request);
            synchronized (ranking) {
                // One asked again meanwhile waits for its own.
                if (turn == rankingTurn) rankingAnswer = answer;
            }
        });
    }

    /** The answer to the last {@link #askRanking}, once: empty if none was to be
     * had, null while it is on its way. */
    public String rankingAnswer() {
        synchronized (ranking) {
            String answer = rankingAnswer;
            rankingAnswer = null;
            return answer;
        }
    }

    /** What `address` answers to `body`, or nothing if it can't be reached or
     * says more than a ranking holds. */
    private static String post(String address, byte[] body) {
        HttpsURLConnection connection = null;
        try {
            connection = (HttpsURLConnection) new URL(address).openConnection();
            connection.setConnectTimeout(RANKING_PATIENCE);
            connection.setReadTimeout(RANKING_PATIENCE);
            connection.setRequestMethod("POST");
            connection.setRequestProperty("Content-Type", "text/plain;charset=UTF-8");
            // The system's own names the phone's model.
            connection.setRequestProperty("User-Agent", "Alaz");
            connection.setDoOutput(true);
            connection.setFixedLengthStreamingMode(body.length);
            try (OutputStream out = connection.getOutputStream()) {
                out.write(body);
            }
            // A refusal says why, in words that are no ranking.
            boolean taken = connection.getResponseCode() < 400;
            try (InputStream in = taken ? connection.getInputStream() : connection.getErrorStream()) {
                if (in == null) return "";
                ByteArrayOutputStream text = new ByteArrayOutputStream();
                byte[] piece = new byte[1024];
                for (int read; (read = in.read(piece)) > 0; ) {
                    text.write(piece, 0, read);
                    if (text.size() > MOST_ANSWER) return "";
                }
                return new String(text.toByteArray(), StandardCharsets.UTF_8);
            }
        } catch (IOException | RuntimeException error) {
            Log.w("Alaz", "the ranking did not answer", error);
            return "";
        } finally {
            if (connection != null) connection.disconnect();
        }
    }

    /** How the player's Google Play Games account stands ("in", "asking" or
     * "out"), null where the build offers none. This and the next three are
     * called by the game, from its own thread (src/game_account.rs). */
    public String gameAccount() {
        return games == null ? null : games.standing();
    }

    /** Links it: `asked` is 1 when the player just pressed the button. */
    public void linkGames(int asked) {
        if (games != null) games.signIn(asked == 1);
    }

    public void reportGames(String marks) {
        if (games != null) games.report(marks);
    }

    public void showGames() {
        if (games != null) games.show();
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
