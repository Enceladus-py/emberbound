package io.github.enceladuspy.alaz;

import android.app.Activity;
import android.util.Log;

import com.google.android.gms.games.AchievementsClient;
import com.google.android.gms.games.AuthenticationResult;
import com.google.android.gms.games.GamesSignInClient;
import com.google.android.gms.games.PlayGames;
import com.google.android.gms.games.PlayGamesSdk;
import com.google.android.gms.tasks.Task;

import java.util.HashMap;
import java.util.Map;

/**
 * The player's Google Play Games account (#143), for those who link the game to
 * it. Google's library signs in by itself as soon as it starts, so it starts
 * only once the player has asked for it: the manifest takes out the part that
 * would start it with the app. What is asked when is the game's to say
 * (src/game_account.rs).
 */
final class PlayGamesAccount {
    private static final String OUT = "out";
    private static final String ASKING = "asking";
    private static final String IN = "in";

    /** Any number: nothing is done with the answer. */
    private static final int ACHIEVEMENTS_SCREEN = 9003;

    private final Activity activity;
    /** Google's ID of each achievement, by its name in games-ids.xml. */
    private final Map<String, String> ids = new HashMap<>();
    private boolean started;
    /** How the sign-in stands: the game asks from its own thread. */
    private volatile String standing = OUT;

    PlayGamesAccount(Activity activity) {
        this.activity = activity;
        for (String line : BuildConfig.PLAY_GAMES_ACHIEVEMENTS.split("\n")) {
            int end = line.indexOf('=');
            if (end > 0) ids.put(line.substring(0, end), line.substring(end + 1));
        }
    }

    /** Whether this build has the game's IDs: without them Google knows no such
     * game. The test edition would unlock everything at once. */
    static boolean offered() {
        return !BuildConfig.PLAY_GAMES_PROJECT.isEmpty() && !BuildConfig.TEST_EDITION;
    }

    String standing() {
        return standing;
    }

    /** Starts Google's library, which then looks whether the player is signed
     * in. On the screen's thread. */
    void start() {
        if (started) return;
        PlayGamesSdk.initialize(activity.getApplicationContext());
        started = true;
    }

    /** Signs the player in, if they just `asked` with Google's own screens. */
    void signIn(boolean asked) {
        standing = ASKING;
        activity.runOnUiThread(() -> {
            try {
                start();
                GamesSignInClient client = PlayGames.getGamesSignInClient(activity);
                Task<AuthenticationResult> answer = asked ? client.signIn() : client.isAuthenticated();
                answer.addOnCompleteListener(done -> {
                    boolean in = done.isSuccessful() && done.getResult().isAuthenticated();
                    if (!in) Log.i("Alaz", "not signed in to Play Games", done.getException());
                    standing = in ? IN : OUT;
                });
            } catch (RuntimeException error) {
                Log.w("Alaz", "Play Games did not start", error);
                standing = OUT;
            }
        });
    }

    /** Tells how achievements stand, a line each: its name, how far it has got,
     * and of how many. Google keeps what it cannot send at once for later. */
    void report(String marks) {
        activity.runOnUiThread(() -> {
            try {
                AchievementsClient client = PlayGames.getAchievementsClient(activity);
                for (String mark : marks.split("\n")) {
                    String[] parts = mark.split(" ");
                    String id = ids.get(parts[0]);
                    if (id == null) {
                        Log.w("Alaz", parts[0] + " has no ID in games-ids.xml");
                    } else if (Integer.parseInt(parts[2]) > 1) {
                        // All the steps there are unlock it.
                        client.setSteps(id, Integer.parseInt(parts[1]));
                    } else {
                        client.unlock(id);
                    }
                }
            } catch (RuntimeException error) {
                Log.w("Alaz", "achievements not told to Play Games", error);
            }
        });
    }

    /** Opens Google's list of the game's achievements. */
    void show() {
        activity.runOnUiThread(() -> {
            try {
                PlayGames.getAchievementsClient(activity).getAchievementsIntent()
                        .addOnSuccessListener(screen -> activity.startActivityForResult(screen, ACHIEVEMENTS_SCREEN))
                        .addOnFailureListener(error -> {
                            // Signed out there meanwhile, most likely.
                            Log.w("Alaz", "Play Games shows no achievements", error);
                            standing = OUT;
                        });
            } catch (RuntimeException error) {
                Log.w("Alaz", "Play Games shows no achievements", error);
            }
        });
    }
}
