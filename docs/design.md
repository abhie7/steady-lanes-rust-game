# Steady Lanes

## Product requirements
A free portrait arcade game for short, quiet concentration challenges. Both thumbs can act independently. A first-time player should understand the task from the two cars, two shape silhouettes and a single instruction. All content works offline. No accounts, telemetry, advertising, purchases, network service or health claims. Scope covers iPhone, Android phones and a Mac development build.

## Game design
One tap toggles the car on that side. Two taps can change both cars in the same frame. A held finger never repeats. Each pickup is worth one, including simultaneous pickups. A square contact or a passed, uncollected circle stops competitive play. Practice counts collections through mistakes but cannot set a record. Retry uses the same settings with a fresh course. Pausing or losing focus freezes time until an explicit resume.

The nine starting speeds are 0.5×, 1.5× and the whole-number multiples from 1× through 7×. Fixed defaults to 1×. Active play in Rising adds 1× per 36 seconds throughout the run. Each multiple moves the road another 144 units per second. At 3×, an object takes about 1.10 seconds to travel from the first visible edge to the car. At 5×, that takes 0.66 seconds. Records are separate by start speed and mode.

## Brand
Steady Lanes — Two cars. One focus. Use Space Grotesk, large stable score numerals and uncluttered solid planes. The icon shows the same two original coupes as the game, parallel at the tilt of the two-bar mark on Midnight. Midnight, Paper, Mint, Monochrome, Sunset and Ocean are available immediately. Theme values live in the renderer. Circles are 32 units across. Squares are 30 units across. Both match the car on that side. Shape remains meaningful without colour. Avoid flashes, trails and camera shake. Sound starts off. Haptics and reduced motion can be changed independently.

## High-level design
Native host → Macroquad event stream → shared Rust state machine → fixed-step game → themed rendering and optional feedback. The host supplies storage location and tactile feedback. No remote API or database. One library supplies the Mac executable, Android shared library and iOS static library. Keep the platform boundary outside the simulation.

A fresh install opens a scripted driving lesson using regular steering, collision checks, and object motion. The first two encounters wait for the player to line up. The last encounter asks for two pickups together at normal speed. A mistake repeats the current encounter. The lesson can be skipped and replayed from Settings. A scored run freezes on the triggering item with a glass results overlay, followed by Retry or Home. Home → Settings → Home. Run → Pause → Resume → 1, 2, 3 → Run. Pause also offers Home. Freeze the simulation and interpolation through the count-in. Interrupting the count returns to Pause. Practice has the same pause path. Results ignores input for 550 ms and requires a new press. Consume menu events so a start, pause or retry cannot double as steering.

## Low-level design
- Store time in 120 Hz ticks. Bound work after a stall and discard suspended time. Interpolate continuous positions between ticks. Reversals start at the current position and scale travel time by distance.
- Track each side’s next encounter in virtual road units with one shared seeded generator. Separate encounters on the same side by enough distance for the maximum object and car extents plus a full lane change at top speed. Cross-side overlaps are intentional. Resolve hits in the simulation, never from animation callbacks. Retire processed objects.
- Keep small vectors with reserved space, preloaded graphics and short local samples. Use native touch starts and disable synthesized mouse taps. Do not count frame time while paused or backgrounded.
- Store versioned preferences and 20 best scores in an app-private file. Use a sibling temporary file and rename, fall back to defaults on invalid data and continue in memory on write failure.
- Save version 5 also records tour completion. Older saves retain settings and records for matching speed labels. The first write preserves the old file alongside the new one.

## How the road is generated

Each side has its own upcoming road position. Both draw from the same seeded xorshift64 generator. Each placement chooses a square about 52% of the time and chooses either lane with equal probability. The base spacing on each side is a mixture of clusters (94–148 units), ordinary gaps (145–199), and occasional longer gaps (200–254). A lane change requires at least 96 units plus 160 ms of road travel from the previous encounter. Two consecutive squares that require a turn receive 280 ms more, budgeted at the anticipated encounter speed in Rising. Consecutive squares in the same lane have a 112-unit minimum separation. Nearby objects on opposite sides can align by delaying the earlier one up to 40 units. This preserves a viable lane for each car. The first objects are queued above the visible road and subsequent ones are queued around 120 units ahead.

The simulation scans active items once per tick. A circle uses squared distance to the car's rectangular hitbox. A square uses axis-aligned overlap. Collection removes an item immediately and adds exactly one point. A miss or crash produces a brief practice cue or ends a scored run. The vector is compacted in place. Generation consults the most recent active item on each side. Update and rendering work scale with visible items, independent of run length.

## Presentation and performance

Cached gradients soften the menus. The active road uses a solid background. Cars and objects share a sprite sheet of lane tint masks and glass highlights. Changing score and speed digits are cached before play. The control shader uses a rounded distance field to shade transparent bevels and highlights. The switch thumb samples the underlying track geometry with a curved offset. A solid control fallback is used when the graphics driver rejects the shader. There is no live backdrop capture, blur pass or platform UI dependency. Menu buttons depress and activate on release inside their bounds. Steering responds on touch-down. The speed slider previews the selected multiplier and corresponding record while dragging. Release inside to save once. The nine stops are equally spaced. Selection, button pressure, the mode selector and switches ease using elapsed time and can reverse mid-transition. Reduced motion snaps these transitions and suppresses decorative movement. The score and personal best text are reformatted only when their values change.


### Android frame timing

The Android host hides the system bars on focus and requests the highest available refresh rate at the active resolution up to 120 Hz. A foreground Choreographer callback keeps the latest timestamp, coalesces outstanding wake-ups for Miniquad’s blocking render loop and passes the display timestamp to Rust. Rendering and animation use elapsed display time. The simulation remains fixed at 120 ticks per second. The Android EGL config no longer requires multisampling. Verify delivered frames and thermals on real devices.
