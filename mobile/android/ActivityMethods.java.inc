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
