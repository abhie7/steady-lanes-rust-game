public String dataDirectory() {
        return getFilesDir().getAbsolutePath();
    }

    public void pulse() {
        runOnUiThread(() -> view.performHapticFeedback(
            android.view.HapticFeedbackConstants.KEYBOARD_TAP));
    }

    private static native void onDisplayFrame(long frameTimeNanos);

    private final android.view.Choreographer.FrameCallback frameClock =
        new android.view.Choreographer.FrameCallback() {
            @Override public void doFrame(long frameTimeNanos) {
                if (view.getHolder().getSurface().isValid()) {
                    onDisplayFrame(frameTimeNanos);
                }
                android.view.Choreographer.getInstance().postFrameCallback(this);
            }
        };

    private static native void traceTouch(long eventMillis);
    private static final String TIMING_TAG = "SteadyTiming";

    @Override public boolean dispatchTouchEvent(MotionEvent event) {
        int action = event.getActionMasked();
        if ((action == MotionEvent.ACTION_DOWN || action == MotionEvent.ACTION_UP
                || action == MotionEvent.ACTION_POINTER_DOWN || action == MotionEvent.ACTION_POINTER_UP)
                && Log.isLoggable(TIMING_TAG, Log.DEBUG)) {
            traceTouch(event.getEventTime());
        }
        return super.dispatchTouchEvent(event);
    }

    public void reportInputTiming(long eventMillis) {
        Log.d(TIMING_TAG, "touch to game frame (before swap): "
            + (android.os.SystemClock.uptimeMillis() - eventMillis) + " ms");
    }

    private boolean showedDisplayRate;
    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (!focused || view == null) return;
        Window window = getWindow();
        if (Build.VERSION.SDK_INT >= 30) {
            android.view.WindowInsetsController bars = window.getInsetsController();
            if (bars != null) {
                bars.setSystemBarsBehavior(android.view.WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                bars.hide(WindowInsets.Type.systemBars());
            }
        } else {
            setFullScreen(true);
        }
        requestDisplayRate(view.getHolder().getSurface());
        if (!showedDisplayRate) {
            view.postDelayed(() -> {
                android.view.Display active = view.getDisplay();
                if (!showedDisplayRate && hasWindowFocus() && active != null) {
                    showedDisplayRate = true;
                    android.widget.Toast.makeText(this, "Display · " + Math.round(active.getRefreshRate()) + " Hz",
                        android.widget.Toast.LENGTH_SHORT).show();
                }
            }, 1200);
        }
    }

    void requestDisplayRate(Surface surface) {
        android.view.Display display = view.getDisplay();
        if (display == null) return;
        android.view.Display.Mode current = display.getMode();
        float rate = 0;
        for (android.view.Display.Mode mode : display.getSupportedModes()) {
            if (mode.getPhysicalWidth() == current.getPhysicalWidth()
                    && mode.getPhysicalHeight() == current.getPhysicalHeight()) {
                rate = Math.max(rate, Math.min(120f, mode.getRefreshRate()));
            }
        }
        if (Log.isLoggable(TIMING_TAG, Log.DEBUG)) {
            Log.d(TIMING_TAG, "display reports " + display.getRefreshRate() + " Hz, requesting " + rate + " Hz");
        }
        LayoutParams params = getWindow().getAttributes();
        if (params.preferredRefreshRate != rate) {
            params.preferredRefreshRate = rate;
            getWindow().setAttributes(params);
        }
        if (Build.VERSION.SDK_INT >= 30 && surface.isValid()) {
            surface.setFrameRate(rate, Surface.FRAME_RATE_COMPATIBILITY_DEFAULT);
        }
    }

    private int pendingIcon = -1;

    public void themeIcon(int chosen) {
        runOnUiThread(() -> pendingIcon = chosen);
    }

    private void applyBackgroundIcon() {
        int chosen = pendingIcon;
        if (chosen < 0 || chosen >= 6) return;
        pendingIcon = -1;
        android.content.pm.PackageManager pm = getPackageManager();
        // Enable the chosen alias first so there is always a launcher entry.
        for (int n = 0; n < 6; n++) {
            int index = (chosen + n) % 6;
            android.content.ComponentName name = new android.content.ComponentName(this, getPackageName() + ".Launcher" + index);
            int current = pm.getComponentEnabledSetting(name);
            boolean enabled = current == 1 || (current == 0 && index == 0);
            if (enabled != (index == chosen)) {
                pm.setComponentEnabledSetting(name, index == chosen
                    ? android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_ENABLED
                    : android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                    android.content.pm.PackageManager.DONT_KILL_APP);
            }
        }
    }

    private ApkUpdate apkUpdate;
    private static native void saveActiveRun();

    public void showMemory() {
        runOnUiThread(() -> {
            android.os.Debug.MemoryInfo info=new android.os.Debug.MemoryInfo();
            android.os.Debug.getMemoryInfo(info);
            new android.app.AlertDialog.Builder(this).setTitle("Memory use")
                .setMessage(String.format(java.util.Locale.getDefault(),"%.1f MiB total PSS · sampled now. Includes this process’s share of shared pages.",info.getTotalPss()/1024.0))
                .setPositiveButton("Done",null).show();
        });
    }

    private boolean checkingUpdates;
    public void checkUpdates() {
        runOnUiThread(() -> {
            if (checkingUpdates) return;
            checkingUpdates = true;
            android.widget.Toast.makeText(this, "Checking GitHub releases…", android.widget.Toast.LENGTH_SHORT).show();
            new Thread(() -> {
                java.net.HttpURLConnection connection = null;
                String message;
                String download = null;
                String releaseTag = null;
                try {
                    String repo = "abhie7/steady-lanes-rust-game";
                    connection = (java.net.HttpURLConnection) new java.net.URL(
                        "https://api.github.com/repos/" + repo + "/releases/latest").openConnection();
                    connection.setConnectTimeout(6000);
                    connection.setReadTimeout(6000);
                    connection.setRequestProperty("User-Agent", "Steady-Lanes-Android");
                    org.json.JSONObject release;
                    try (java.util.Scanner input = new java.util.Scanner(connection.getInputStream(), "UTF-8")) {
                        release = new org.json.JSONObject(input.useDelimiter("\\A").next());
                    }
                    String tag = release.getString("tag_name");
                    if (!tag.matches("v[0-9]+\\.[0-9]+\\.[0-9]+")) throw new IllegalArgumentException();
                    releaseTag = tag;
                    String installed = getPackageManager().getPackageInfo(getPackageName(), 0).versionName;
                    String[] remote = tag.substring(1).split("\\.");
                    String[] local = installed.split("\\.");
                    int cmp = 0;
                    for (int i = 0; i < 3 && cmp == 0; i++)
                        cmp = Integer.compare(Integer.parseInt(remote[i]), Integer.parseInt(local[i]));
                    message = "You’re up to date.";
                    if (cmp > 0) {
                        String expected="https://github.com/" + repo + "/releases/download/" + tag + "/SteadyLanes-debug.apk";
                        org.json.JSONArray assets=release.getJSONArray("assets");
                        for (int i=0;i<assets.length();i++) {
                            if (expected.equals(assets.getJSONObject(i).optString("browser_download_url"))) download=expected;
                        }
                        message = download==null ? tag+" is available. The APK hasn’t been attached yet." : tag+" is available. Download the Android update?";

                    }
                } catch (Exception e) {
                    message = "Couldn’t check for updates. Try again when GitHub is available.";
                } finally {
                    if (connection != null) connection.disconnect();
                }
                final String result = message, url = download, version = releaseTag;
                runOnUiThread(() -> {
                    checkingUpdates = false;
                    if (isFinishing() || isDestroyed()) return;
                    android.app.AlertDialog.Builder dialog = new android.app.AlertDialog.Builder(this)
                        .setTitle("Steady Lanes updates").setMessage(result).setNegativeButton("Close", null);
                    if (url != null) dialog.setPositiveButton("Download", (d,w) -> {
                        apkUpdate.start(url, version);
                    });
                    dialog.show();
                });
            }).start();
        });
    }

    public void openProject() {
        runOnUiThread(() -> {
            try { startActivity(new android.content.Intent(android.content.Intent.ACTION_VIEW,
                android.net.Uri.parse("https://github.com/abhie7/steady-lanes-rust-game"))); }
            catch (android.content.ActivityNotFoundException e) {
                android.widget.Toast.makeText(this,"No browser available",android.widget.Toast.LENGTH_SHORT).show();
            }
        });
    }
