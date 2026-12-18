package app.steadylanes.game;

import android.app.*;
import android.content.*;
import android.database.Cursor;
import android.net.Uri;
import android.os.*;
import android.provider.Settings;

/** DownloadManager owns the transfer across activity and process recreation. */
final class ApkUpdate {
    private final Activity activity;
    private final DownloadManager downloads;
    private final SharedPreferences state;
    private final Handler ui = new Handler(Looper.getMainLooper());
    private ProgressDialog progress;
    private boolean visible;
    private final Runnable poll = this::refresh;

    ApkUpdate(Activity activity) {
        this.activity = activity;
        downloads = activity.getSystemService(DownloadManager.class);
        state = activity.getSharedPreferences("apk-update", Context.MODE_PRIVATE);
    }

    void start(String url, String tag) {
        if (state.contains("id")) { refresh(); return; }
        try {
            String filename="SteadyLanes-" + tag + "-" + System.currentTimeMillis() + ".apk";
            DownloadManager.Request request = new DownloadManager.Request(Uri.parse(url))
                .setTitle("Steady Lanes " + tag)
                .setMimeType("application/vnd.android.package-archive")
                .setDestinationInExternalFilesDir(activity, Environment.DIRECTORY_DOWNLOADS,
                    filename);
            state.edit().putLong("id", downloads.enqueue(request)).putString("tag",tag).putString("file",filename).commit();
            refresh();
        } catch (RuntimeException ex) { fail("Couldn’t start the download."); }
    }

    void resume() { visible = true; refresh(); }
    void pause() { visible = false; ui.removeCallbacks(poll); hideProgress(); }

    private void hideProgress() {
        if (progress != null) { progress.dismiss(); progress = null; }
    }

    private void refresh() {
        ui.removeCallbacks(poll);
        long id = state.getLong("id", -1);
        if (!visible || id < 0 || activity.isFinishing()) return;
        try (Cursor c = downloads.query(new DownloadManager.Query().setFilterById(id))) {
            if (c == null || !c.moveToFirst()) { fail("Download unavailable. Check for updates to retry."); return; }
            int status = c.getInt(c.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS));
            if (status == DownloadManager.STATUS_FAILED) { fail("Download failed. Check your connection or storage and retry."); return; }
            if (status == DownloadManager.STATUS_SUCCESSFUL) {
                hideProgress();
                String tag = state.getString("tag","");
                if (tag.equals("v" + activity.getPackageManager().getPackageInfo(activity.getPackageName(),0).versionName)) {
                    clear(); return;
                }
                Uri uri = downloads.getUriForDownloadedFile(id);
                if (uri == null) { fail("Downloaded file unavailable."); return; }
                java.io.File file=new java.io.File(activity.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS),
                    state.getString("file",""));
                android.content.pm.PackageManager pm=activity.getPackageManager();
                android.content.pm.PackageInfo apk=pm.getPackageArchiveInfo(file.getAbsolutePath(),android.content.pm.PackageManager.GET_SIGNATURES);
                android.content.pm.PackageInfo installed=pm.getPackageInfo(activity.getPackageName(),android.content.pm.PackageManager.GET_SIGNATURES);
                if (apk==null || !installed.packageName.equals(apk.packageName) || !tag.equals("v"+apk.versionName)
                        || apk.versionCode<=installed.versionCode || apk.signatures==null || apk.signatures.length==0
                        || !java.util.Arrays.equals(installed.signatures,apk.signatures)) {
                    fail("The download doesn’t match this installation. Update cancelled."); return;
                }
                new AlertDialog.Builder(activity).setTitle("Update ready")
                    .setMessage("Install Steady Lanes " + tag + "?")
                    .setNegativeButton("Discard",(d,w)->clear())
                    .setPositiveButton("Install",(d,w)->install(uri)).show();
                return;
            }
            if (progress == null) {
                progress = new ProgressDialog(activity);
                progress.setTitle("Downloading Steady Lanes");
                progress.setProgressStyle(ProgressDialog.STYLE_HORIZONTAL);
                progress.setCancelable(false);
                progress.setButton(DialogInterface.BUTTON_NEGATIVE,"Cancel",(d,w)->clear());
                progress.show();
            }
            long total = c.getLong(c.getColumnIndexOrThrow(DownloadManager.COLUMN_TOTAL_SIZE_BYTES));
            long bytes = c.getLong(c.getColumnIndexOrThrow(DownloadManager.COLUMN_BYTES_DOWNLOADED_SO_FAR));
            progress.setIndeterminate(total <= 0);
            if (total > 0) progress.setProgress((int)(100L*bytes/total));
            ui.postDelayed(poll,400);
        } catch (Exception ex) { fail("Couldn’t read the download. Please retry."); }
    }

    private void install(Uri uri) {
        try {
            if (!activity.getPackageManager().canRequestPackageInstalls()) {
                activity.startActivity(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                    Uri.parse("package:" + activity.getPackageName())));
                return;
            }
            activity.startActivity(new Intent(Intent.ACTION_VIEW)
                .setDataAndType(uri,"application/vnd.android.package-archive")
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
        } catch (ActivityNotFoundException | SecurityException ex) { fail("Android couldn’t open the installer."); }
    }

    private void clear() {
        long id = state.getLong("id",-1);
        state.edit().clear().apply();
        ui.removeCallbacks(poll);
        hideProgress();
        if (id >= 0) downloads.remove(id);
    }

    private void fail(String message) {
        clear();
        if (visible) android.widget.Toast.makeText(activity,message,android.widget.Toast.LENGTH_LONG).show();
    }
}
