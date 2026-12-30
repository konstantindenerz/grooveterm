# Open points for the next version of the films

Collected first, rendered once at the end, and only when the user says so. The panel is being reworked:
controls get new names (DIRT, GLIDE, SHAPE) and some move. Fit the 3D model to it before recording.

## Decided

1. **Drum 6 is never shown as a machine.** Both films stay on the panel of Bass 3. The drums only appear as
   the small grid on the right. Open the drum panel (`0`) and give it its own shots. The model needs a second
   set of knobs, keys and LEDs for it.
2. **The end goes back to the flat panel,** so nobody takes it for a device they can buy. The panel fills the
   lower third of the picture, the text stands centred above it.
3. **A third film builds a track,** to compare it with film 1: type a bassline, shape it, add the beat, drop.
   `perf.mjs` has it as `track`, `sketch.mjs` makes a flat version with sound.
4. **No MIDI plug.** MIDI hasn't been tried with real hardware yet.
5. Caption for the exploded view: "no samples, every sound is made in Rust".
6. **Sound: rough, not chirping, and the drums in front.** Square wave, RESO about 60, ENVELOPE 40, DRIVE 80,
   DIRT 3, many accents. BD DECAY 50 and BD TUNE 16, not the short default kick. Drums louder than the bass.
   The defaults of the program chirp. `track` has this sound, films 1 and 2 still need it.

## Suggested, not decided

7. Locks in film 1: "the steps remember it" appears while the panel says "STEP 1 no locks". Put the cursor
   on a step with a lock, and show the knob turning before that.
8. Patterns in film 1: the caption talks about chaining, the picture doesn't show it.
9. Fuzz in film 1: one shot instead of two bars. Themes: three bars instead of four.
10. Film 2: Drum 6 at the drop, and a short `$ grooveterm` at the start.
