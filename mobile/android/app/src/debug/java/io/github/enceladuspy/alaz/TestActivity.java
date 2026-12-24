package io.github.enceladuspy.alaz;

import android.app.Activity;
import android.app.ActivityManager;
import android.app.Application;
import android.app.ApplicationExitInfo;
import android.content.Intent;
import android.os.Build;
import android.os.Bundle;
import android.os.Debug;
import android.os.SystemClock;
import android.system.ErrnoException;
import android.system.Os;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import java.io.BufferedReader;
import java.io.File;
import java.io.FileReader;
import java.io.IOException;
import java.io.RandomAccessFile;
import java.util.ArrayDeque;
import java.util.Arrays;
import java.util.Date;
import java.util.regex.Pattern;

/** The first screen of debug APKs: starts the game, and shows why its last
 * starts ended, for a phone without a cable. */
public class TestActivity extends Activity {
    private static final int LINES = 100;
    private static final int STARTS = 3;
    /** What the system says around every app, and says nothing about ours. */
    private static final Pattern NOISE = Pattern.compile(
            // A crash's registers, and the phone's own chatter.
            "DEBUG +: +(x\\d|lr )|Davey!|libMEOW|AudioTrack|AAudio|" +
            "AlazPadding|HostConnection|EGL_emulation|threaded_app|TODO:|chatty|ViewRootImpl|Choreographer");

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        String report = report();

        LinearLayout buttons = new LinearLayout(this);
        buttons.addView(button("Play", this::play));
        buttons.addView(button("Share report", () -> share(report)));

        TextView text = new TextView(this);
        text.setText(report);
        text.setTextSize(11);
        text.setTextIsSelectable(true);
        ScrollView scroll = new ScrollView(this);
        scroll.addView(text);

        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setPadding(48, 48, 48, 16);
        page.addView(buttons);
        page.addView(scroll);
        setContentView(page);
    }

    private Button button(String label, Runnable action) {
        Button button = new Button(this);
        button.setText(label);
        button.setOnClickListener(view -> action.run());
        return button;
    }

    /** Starts the game in this process, its log going to a file: the
     * system's own keeps too little for a long run. */
    private void play() {
        try {
            Os.setenv("RUST_BACKTRACE", "1", true);
            File[] old = logs();
            for (int i = 0; i <= old.length - STARTS; i++) old[i].delete();
            File file = new File(getFilesDir(), "log-" + System.currentTimeMillis() + ".txt");
            new ProcessBuilder("logcat", "-b", "main,crash", "-T", "1", "-f", file.getPath()).start();
        } catch (ErrnoException | IOException error) {
            android.util.Log.e("AlazTest", "no log file", error);
        }
        android.util.Log.i("AlazTest", "starting");
        getApplication().registerActivityLifecycleCallbacks(new EndWatcher());
        Thread memory = new Thread(this::watchMemory, "memory");
        memory.setDaemon(true);
        memory.start();
        startActivity(new Intent(this, MainActivity.class));
    }

    /** Logs how much memory the game takes and the phone has left. */
    private void watchMemory() {
        ActivityManager manager = getSystemService(ActivityManager.class);
        ActivityManager.MemoryInfo phone = new ActivityManager.MemoryInfo();
        while (true) {
            manager.getMemoryInfo(phone);
            android.util.Log.i("AlazTest", "memory: game " + Debug.getPss() / 1024
                    + " MB, phone has " + phone.availMem / 1048576 + " MB left"
                    + (phone.lowMemory ? ", LOW" : ""));
            for (int second = 0; second < 10; second++) {
                flushLog();
                SystemClock.sleep(1000);
                keepLog();
            }
        }
    }

    /** `logcat` writes its file 4 KB at a time, and what it still holds is
     * lost with the app. A line that long pushes out everything before it. */
    private static void flushLog() {
        char[] padding = new char[4000];
        Arrays.fill(padding, '.');
        android.util.Log.v("AlazPadding", new String(padding));
    }

    /** Has the last log written to the phone's storage, so that it outlives
     * the phone freezing and being restarted. */
    private void keepLog() {
        File[] logs = logs();
        if (logs.length == 0) return;
        try (RandomAccessFile file = new RandomAccessFile(logs[logs.length - 1], "rw")) {
            file.getFD().sync();
        } catch (IOException error) {
            android.util.Log.e("AlazTest", "log not kept", error);
        }
    }

    /** Notes when the game ends by itself. Its process is then killed, which
     * the system reports no differently from a kill from outside. */
    private static class EndWatcher implements Application.ActivityLifecycleCallbacks {
        @Override
        public void onActivityPaused(Activity activity) {
            if (!(activity instanceof MainActivity)) return;
            android.util.Log.i("AlazTest", activity.isFinishing() ? "the game ended itself" : "paused");
            flushLog();
            if (activity.isFinishing()) SystemClock.sleep(300);
        }

        @Override public void onActivityCreated(Activity activity, Bundle state) {}
        @Override public void onActivityStarted(Activity activity) {}
        @Override public void onActivityResumed(Activity activity) {}
        @Override public void onActivityStopped(Activity activity) {}
        @Override public void onActivitySaveInstanceState(Activity activity, Bundle state) {}
        @Override public void onActivityDestroyed(Activity activity) {}
    }

    /** The log files of the last starts, the oldest first. */
    private File[] logs() {
        File[] files = getFilesDir().listFiles((dir, name) -> name.startsWith("log-"));
        if (files == null) return new File[0];
        Arrays.sort(files);
        return files;
    }

    private void share(String report) {
        Intent send = new Intent(Intent.ACTION_SEND)
                .setType("text/plain")
                .putExtra(Intent.EXTRA_TEXT, report);
        startActivity(Intent.createChooser(send, "Share report"));
    }

    private String report() {
        StringBuilder report = new StringBuilder();
        report.append(Build.MANUFACTURER).append(' ').append(Build.MODEL)
                .append(", Android ").append(Build.VERSION.RELEASE)
                .append(" (API ").append(Build.VERSION.SDK_INT).append("), ")
                .append(Build.HARDWARE).append('\n');
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            ActivityManager manager = getSystemService(ActivityManager.class);
            for (ApplicationExitInfo exit
                    : manager.getHistoricalProcessExitReasons(getPackageName(), 0, 3)) {
                report.append("Ended ").append(new Date(exit.getTimestamp()))
                        .append(": ").append(reason(exit.getReason()))
                        .append(", status ").append(exit.getStatus())
                        .append(", ").append(exit.getPss() / 1024).append(" MB")
                        .append(", importance ").append(exit.getImportance())
                        .append(", ").append(exit.getDescription()).append('\n');
            }
        }
        return report.append('\n').append(log()).toString();
    }

    private static String reason(int reason) {
        switch (reason) {
            case ApplicationExitInfo.REASON_CRASH: return "Java crash";
            case ApplicationExitInfo.REASON_CRASH_NATIVE: return "native crash";
            case ApplicationExitInfo.REASON_SIGNALED: return "signal";
            case ApplicationExitInfo.REASON_LOW_MEMORY: return "low memory";
            case ApplicationExitInfo.REASON_ANR: return "not responding";
            case ApplicationExitInfo.REASON_INITIALIZATION_FAILURE: return "failed to start";
            default: return "reason " + reason;
        }
    }

    /** The last lines of the last starts' logs. */
    private String log() {
        StringBuilder log = new StringBuilder();
        for (File file : logs()) {
            ArrayDeque<String> lines = new ArrayDeque<>();
            try (BufferedReader reader = new BufferedReader(new FileReader(file))) {
                for (String line; (line = reader.readLine()) != null; ) {
                    if (NOISE.matcher(line).find()) continue;
                    lines.add(line);
                    if (lines.size() > LINES) lines.remove();
                }
            } catch (IOException error) {
                lines.add("no log: " + error);
            }
            log.append("==== ").append(String.join("\n", lines)).append("\n\n");
        }
        return log.toString();
    }
}
