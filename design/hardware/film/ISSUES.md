# Plan for films 3 and 4

Films 1 (`studio`) and 2 (`blackout`) stay as they are, so all four can be compared. Everything below goes
into the new ones. Nothing is rendered until the user says so.

The model fits the reworked panel (names and places of the TD-3-MO). Both films are recorded, staged and
checked with stills. What is left is the render.

## Both

1. As polished as films 1 and 2: the 3D machine, cuts on the beat, close-ups, light that follows the music.
2. **Drum 6 as a machine of its own.** Films 1 and 2 only show it as a small grid. The model needs a second
   set of knobs, keys and LEDs for the drum panel (`0`).
3. **Sound: rough, not chirping, and the drums in front.** Square wave, RESO about 60, ENVELOPE 40, DRIVE 80,
   MUFFLER 3, many accents, BD DECAY 50, BD TUNE 16. The defaults of the program chirp.
4. **The end goes back to the flat panel,** so nobody takes it for a device they can buy. The panel fills the
   lower third of the picture, the text stands centred above it.
5. **No MIDI plug.** MIDI hasn't been tried with real hardware yet.

## Film 3, bright

6. Builds a track instead of listing features: type a bassline, shape it, write a knob move into the steps,
   add the beat key by key, drop. `perf.mjs` has it as `track`, `sketch.mjs` makes a flat version with sound.
7. Three bars of themes. The exploded view shows what it is made of, one label per layer, one per beat:
   - knobs and panel: "terminal UI, drawn with Ratatui"
   - board: "sound engine in Rust, no samples"
   - case: "runs in your terminal or browser, as WebAssembly"
8. The cursor stands on a step with a lock when "the steps remember it" appears.

## Film 4, dark

9. The teaser again, with a short `$ grooveterm` at the start and Drum 6 lighting up at the drop.
   `perf.mjs` has it as `dark`.
   Up to the drop the bass is the one of film 2: a deep saw without the pedal. The user liked that start best.
