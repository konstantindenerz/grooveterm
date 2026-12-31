# Hardware model

The panel as a real machine, made for the films.

- `grooveterm.blend`: the full scene with light, floor, board and MIDI plug (Blender 5.2)
- `grooveterm.glb`: only the machine with Bass 3 in front, with simple materials for the web
- `grooveterm-drums.glb`: the same with Drum 6 in front
- `panel.png`, `panel-drums.png`: the picture on the panel, 136x34 cells of 30x62 pixels
- `film/`: the scripts that built the model and the films. `rig.py` is the model

All parts of the panel share one texture, seen from above: plate, knob tops, keys and LEDs. Replace it
with the live canvas of the web page at 136x34 cells and the whole machine shows the running program.

Turn a knob with the `body` under its `knob<control>` object, press a key by moving `key_<name>` down
by 0.075. Ten columns are one unit.

## The films

`sh film/make.sh` makes films 3 and 4 from nothing: it plays the program, renders and adds light, text and
sound. That takes hours on the GPU. If it stops, start it again and it goes on where it was. The results
are in `target/film/site`. Films 1 and 2 show an older panel, their scripts are in commit 5321f4a.

- `perf.mjs`: what is played, as keys on bars. Records picture and sound of the real program
- `film.py`: cameras, cuts and light, also on bars
- `stage.py`: lamps, floor and the colours of the cases
- `post.html`: glow, grading and the words on the picture
- `shots.mjs`: the screenplay, shot by shot
- `sketch.mjs`: a flat version of the track film with sound, done in a minute
- `pics.mjs`: the pictures for the page, `site/index.html`
- `still.py`, `still.html`, `still.mjs`: the poster `docs/demo/grooveterm-poster.jpg` and the loop in the README, `grooveterm-loop.webp` on the branch `media`, so main stays small. The commands are in `still.py`
- `finish.sh` with `COVER=<picture>`: the same film with a cover as its first frame, so it is not black in a list. Film 3 has the poster, film 4 the look `evil` of `still.py`
- `preview.sh`: small stills at chosen bars, to check a change within seconds
- `export.py`: writes the two model files

Needs Blender 5.2, Chrome, Node and ffmpeg on a Mac (Metal and the AAC encoder). `CHROME` sets another
browser, `WORK` another folder for the results.

Long runs of Blender sometimes drew the LEDs black. So `run.sh` starts a fresh one every 80 frames, and
`film.py` checks the LEDs in every frame and throws bad ones away.
