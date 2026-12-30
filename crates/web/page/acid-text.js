const COPY = {
 "page": {
  "title": "Build an acid track",
  "intro": "Remember the club scene in Blade? That's \"Confusion\" by New Order. We'll build it from scratch here, with a bassline machine and a drum machine.",
  "hint": "Use headphones if you can. Laptop speakers don't really do bass.",
  "start": "Start",
  "listen": "Play the finished track",
  "listen_stop": "Stop",
  "live": "You can switch either one off to hear the other on its own.",
  "parts": [
   "Bass 3",
   "Drum 6",
   "Both"
  ],
  "fill": "Do it for me",
  "next": "Next",
  "back": "Back",
  "more": "More",
  "glossary_title": "Glossary",
  "start_sound": "Play it the way it was",
  "mine": "Back to mine",
  "end_title": "That's it",
  "end_text": "You can keep playing in the full panel, or install it and use it in your terminal.",
  "link_panel": "Open the full panel",
  "link_guide": "Learn the panel",
  "link_terminal": "Get it for your terminal",
  "keys": "`Space` starts and stops, `PgUp` and `PgDn` switch chapters. All other keys go to the panel."
 },
 "chapters": [
  {
   "id": "note",
   "title": "Start with one note",
   "lead": "This is the bassline machine with everything turned off, so for now it's just a buzz.",
   "done": "OK, that's the sound we're starting from.",
   "look": "This is the waveform. A saw looks like a ramp and a square looks like a block.",
   "more": [
    {
     "q": "Which one is better for acid?",
     "a": "People use both. Saw is brighter, square is more hollow. I went with square because I like what the pedal does to it later."
    }
   ],
   "tasks": [
    "Switch WAVEFORM to SAW and back to SQUARE. You can click it, or press `3` and use the arrows."
   ]
  },
  {
   "id": "cutoff",
   "title": "Turn down the filter",
   "lead": "CUTOFF is how much of the high end you let through.",
   "done": "You'll be using that knob a lot.",
   "look": "Bass is on the left, treble on the right, and higher means louder. The right side drops when you turn it down.",
   "more": [
    {
     "q": "Where should I leave it?",
     "a": "A bit lower than feels right. You'll want some room to open it up later."
    }
   ],
   "tasks": [
    "Turn CUTOFF all the way down. Drag it with the mouse or hold `↓`.",
    "Now bring it back up slowly with `↑`. Shift makes the steps bigger."
   ]
  },
  {
   "id": "reso",
   "title": "Add resonance",
   "lead": "RESO makes the sound louder right where the filter cuts off. If you turn it up far enough, it starts to whistle.",
   "done": "That squelchy sound is what people mean by acid.",
   "look": "You can see the whistle as a peak where the filter cuts off.",
   "more": [
    {
     "q": "Why not leave it at 90?",
     "a": "You lose bass when RESO is that high. At 67 it still whistles, but the line sounds fuller."
    }
   ],
   "tasks": [
    "Go to RESO with `→` and turn it up to about 90.",
    "Go back to CUTOFF with `←` and move it around slowly.",
    "Then bring RESO back down to about 67."
   ]
  },
  {
   "id": "envelope",
   "title": "Let the notes open the filter",
   "lead": "With ENVELOPE up, every note opens the filter for a moment. NORM DEC is how long it takes to close again.",
   "done": "Hear how each note has its own little attack now?",
   "look": "The treble jumps up every time a note plays.",
   "more": [
    {
     "q": "NORM DEC does nothing on some notes",
     "a": "Those notes have an accent. They listen to ACC DEC, the knob right next to it."
    }
   ],
   "tasks": [
    "Go to ENVELOPE with `→` and turn it up past 60.",
    "Press `2`, go to NORM DEC and try it below 30, then above 70.",
    "Leave it at about 50.",
    "Press `1` and turn ENVELOPE back down to about 40."
   ]
  },
  {
   "id": "pattern",
   "title": "Accents and slides",
   "lead": "An accent makes a note louder and opens the filter a bit more. A slide makes it glide into the next one.",
   "done": "It already sounds a lot less stiff.",
   "look": "Taller blocks are higher notes, wide ones are held, and gaps are rests. The bright ones have an accent. A ramp is a slide.",
   "more": [
    {
     "q": "What does the finished track use?",
     "a": "Pretty much every note has an accent, except step 7. There are no slides in it."
    }
   ],
   "tasks": [
    "Click under at least four notes in the ACCENT row. The dots are rests, so skip those. With the keyboard, press `7`, move with the arrows and hit `a`.",
    "Now add a slide to a note that has another one right after it. The key is `s`."
   ]
  },
  {
   "id": "drive",
   "title": "Make it dirty",
   "lead": "You can distort the sound before the filter with DRIVE, or after it with MUFFLER. Setting 3 on MUFFLER works like a fuzz pedal.",
   "done": "That's more like it.",
   "look": "This is the waveform again. It gets pretty ragged once the pedal is on.",
   "more": [
    {
     "q": "Why does the pedal sound so much dirtier?",
     "a": "It comes after the filter. With DRIVE, the filter takes most of the fizz back out."
    },
    {
     "q": "Does a real 303 have these knobs?",
     "a": "No, DRIVE and MUFFLER come from the Devil Fish mod, and we added the pedal. If you have a TD-3-MO, look for OVERDRIVE."
    },
    {
     "q": "I can't hear anything",
     "a": "Check DRIVE. At zero, nothing gets into the filter."
    }
   ],
   "tasks": [
    "Press `2`, go to DRIVE and turn it up past 75. It gets thicker, but not really dirty.",
    "Turn it back down to about 50.",
    "Now set MUFFLER to 3."
   ]
  },
  {
   "id": "kick",
   "title": "Put a kick under it",
   "lead": "Let's do the drums. I muted the bassline for now, but you can press `M` to bring it back.",
   "done": "That's your kick.",
   "look": "Each row is a drum and each column is a step.",
   "more": [
    {
     "q": "The kick and the bass get in each other's way",
     "a": "Try moving BD TUNE. I have it at 16, so the kick sits below the bassline."
    }
   ],
   "tasks": [
    "Press `0` to get the drums to the front.",
    "Put the BASS DRUM on 1, 5, 9 and 13. Click the steps, or use the arrows and `Enter`.",
    "Press `2` and turn BD DECAY up to about 50."
   ]
  },
  {
   "id": "hats",
   "title": "Add the hats",
   "lead": "The closed hat keeps things moving. The open one goes in between the kicks.",
   "done": "It's starting to sound like a track.",
   "look": "The open hats are between the kicks, with the closed ones around them.",
   "more": [
    {
     "q": "Why does the open hat stop so suddenly?",
     "a": "The closed hat cuts it off. A real hi-hat does the same when you close it."
    },
    {
     "q": "The hats are too loud",
     "a": "Turn HI HAT down until you can hear the bassline properly again."
    }
   ],
   "tasks": [
    "Press `e` three times to put the CLOSED HAT on all 16 steps.",
    "Take it off again on 2, 6, 10, 14 and 15.",
    "Put the OPEN HAT on 3, 7, 11, 14 and 15."
   ]
  },
  {
   "id": "clap",
   "title": "Add the clap",
   "lead": "The clap goes on two and four, together with the kick.",
   "done": "That's all the drums we need.",
   "look": "There is a clap on every second kick.",
   "more": [
    {
     "q": "Did the 606 have a clap?",
     "a": "No, we added that one."
    }
   ],
   "tasks": [
    "Put the CLAP on 5 and 13."
   ]
  },
  {
   "id": "line",
   "title": "Write your own bassline",
   "lead": "Both machines are playing now, so go ahead and change the riff.",
   "done": "Nice, that one's yours.",
   "look": "These are your notes. The taller the block, the higher the note.",
   "more": [
    {
     "q": "Any tips?",
     "a": "Stay on the low note most of the time and throw in an octave with `o` now and then. Leave some gaps with `x`. It's fine if it's a bit boring, the filter makes it interesting."
    },
    {
     "q": "What key is this in?",
     "a": "G sharp minor, so G#, A#, B, C#, D#, E and F# all fit. The original riff only uses G# and B."
    }
   ],
   "tasks": [
    "Press `7`, pick a step with `←` `→` and change the note with `↑` `↓`. Do that for three notes.",
    "Or press `r` to get a random line. If you hate it, `z` takes you back."
   ]
  },
  {
   "id": "ride",
   "title": "Play it live",
   "lead": "Now play it. Open the filter slowly, and take the kick out for a bit before the end.",
   "done": "And that's the track.",
   "look": "The right side fills up while you open the filter.",
   "more": [
    {
     "q": "What else can I try?",
     "a": "Mute the hats for a while and bring them back, or turn DRIVE up a little towards the end."
    }
   ],
   "tasks": [
    "Turn CUTOFF up from 18 to 38. Take about eight bars for it.",
    "Press `0` for the drums, then `m` to mute the BASS DRUM.",
    "Wait four bars and press `m` again, right on the one."
   ]
  }
 ],
 "glossary": [
  {
   "term": "Cutoff",
   "text": "The point where the filter starts taking things away."
  },
  {
   "term": "Resonance",
   "text": "Makes the sound louder right at the cutoff. The knob is called RESO."
  },
  {
   "term": "Envelope",
   "text": "How the filter opens and closes while a note plays."
  },
  {
   "term": "Accent",
   "text": "A note that is played harder."
  },
  {
   "term": "Slide",
   "text": "A note that glides into the next one."
  },
  {
   "term": "Step",
   "text": "A sixteenth note. There are 16 in a bar."
  },
  {
   "term": "Pattern",
   "text": "One bar that keeps looping."
  }
 ]
}
