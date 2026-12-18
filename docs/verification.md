# Verification and performance
Run the logic tests and Clippy before packaging. Test both phones with release optimisations and airplane mode. Record device, OS, refresh setting and battery state alongside results. Debug timing or simulator measurements do not establish device performance.

1. Fresh install starts in Midnight, fixed speed 1×, sound off. Verify the first instruction, both tap zones, simultaneous and rapid alternating presses, pause target, system interruption, resume with 1, 2, 3 and guarded retry. Check screen cutouts and home indicators. Swipe to reveal Android system bars and check that they hide again. Tap rapidly across the lower half when losing. Start a press during the 550 ms guard and release it afterwards. Both cases should leave the results visible. Test a fresh Retry. Interrupt the count-in and check that resuming starts again at 1.
2. Play at 0.5×, 1×, 3× and 5×. A circle scores once, two circles score twice. A missed circle or a block ends a standard run. Repeat in practice, then exit and verify records are unchanged. Start Rising at 0.5× and check for 0.51× after roughly 0.36 seconds, 1× after 18 seconds and 2× after 54 seconds. Pause and resume to ensure only active time counts. Start Rising at 5× and verify that it continues past 5×. Check both the crash and miss highlights with reduced motion on and off. Verify smooth offscreen entry and exit and the spacing of consecutive opposite-lane pickups on the same side.
3. Relaunch after changing settings and setting a record. Confirm separate records across speeds and modes, shared across themes. Press a button and release outside it to cancel. Check Paper for car shadows, the slider for snapping and cancellation, rapid mode switches and the settings thumb on both sides. Check all six palettes, low brightness, greyscale, audio off/on, haptic preference and reduced motion.
4. Use Instruments on iPhone and Perfetto / Android Studio on Android for a 20-minute run at the fastest speed. Record frame times, missed frames, memory growth and thermal throttling. Aim for sustained 60 Hz (16.67 ms) and 120 Hz (8.33 ms) where supported. Measure tap-to-change and restart from high-speed video. Target under 100 ms after an accepted Retry, under 1 s cold launch, under 75 MB resident memory and under 15 MB store download. Verify no application traffic. Check background CPU and repeat after resume.
5. Validate signed releases using TestFlight and Play internal testing before the closed test. Keep physical-device results separate from desktop checks.

For Android touch diagnostics, enable the local log tag on a connected test phone.

```sh
adb shell setprop log.tag.SteadyTiming DEBUG
adb logcat -s SteadyTiming:D
```

Focus the app again to log the current and requested display rates. Tap while steering and navigating. The duration covers the Android touch timestamp through game rendering before swap. Use a presentation trace or high-speed video for touch-to-visible latency. Set the tag to INFO after the run.
