const COPY = {
 "page": {
  "title": "Build an acid track",
  "intro": "This walks you through making an acid track on two machines: B4SS for the bassline and B34T for the drums. It's the same panel you get in the terminal, with the same keys.",
  "inspiration": "We're after the sound of the blood rave in Blade: the Pump Panel remix of New Order's \"Confusion\". We measured the record and set the machines to match as closely as we could. The notes are ours.",
  "start": "Start",
  "sound_hint": "Sound starts when you hit Start, so check your volume first.",
  "speaker_hint": "Use headphones or decent speakers. You won't hear much of this on a laptop.",
  "more": "More about this",
  "next": "Next",
  "back": "Back",
  "glossary_title": "Glossary",
  "end_title": "That's it, you've made one",
  "end_text": "Everything you heard came out of these two machines. You can carry on in the full panel or get it for your terminal.",
  "link_panel": "Open the full panel",
  "link_guide": "Learn the panel",
  "link_terminal": "Get it for your terminal",
  "start_sound": "Play it the way it was",
  "mine": "Back to mine",
  "listen": "Play the finished track",
  "listen_stop": "Stop",
  "notice": "Inspired by the Roland TB-303 and TR-606. grooveterm is an independent project, not affiliated with or endorsed by Roland. Product names belong to their owners and are only used for comparison.",
  "fill": "Do it for me",
  "room": "Warehouse",
  "parts": [
   "B4SS, the bassline",
   "B34T, the drums",
   "Both together"
  ],
  "keys": "`Space` starts and stops. `PgUp` and `PgDn` switch chapters. Every other key goes to the panel.",
  "live": "This isn't a recording. The two machines are playing it right now, and you can watch the knobs move."
 },
 "chapters": [
  {
   "id": "note",
   "title": "Start with one note",
   "lead": "This is the raw sound of the bassline with everything turned off. It's just a buzz for now.",
   "done": "Those are your two waveforms.",
   "look": "This is the actual waveform. The saw looks like a ramp, the square like a block.",
   "more": [
    {
     "q": "What's the difference?",
     "a": "A saw is bright and buzzy. A square sounds hollow, a bit like a clarinet, because about half of the overtones are missing."
    },
    {
     "q": "Which one should I use?",
     "a": "Either works for acid. We'll use the saw here because it's brighter, which gives the filter more to work on."
    }
   ],
   "tasks": [
    "Click SQUARE under WAVEFORM, then go back to SAW. On the keyboard that's `3` and the arrows."
   ]
  },
  {
   "id": "cutoff",
   "title": "Turn down the filter",
   "lead": "CUTOFF decides how much of the top end gets through. All the way up you hear everything, all the way down only the bass is left.",
   "done": "That one knob does most of the work in acid.",
   "look": "Bass is on the left, treble on the right. Watch the right side drop as you turn it down.",
   "more": [
    {
     "q": "What does it actually do?",
     "a": "It's a low-pass filter. Anything above the cutoff gets quieter, and the further above it is, the quieter it gets. Think of music coming through a wall from next door."
    },
    {
     "q": "Where should I leave it?",
     "a": "Lower than you'd expect. On the record it stays pretty dark for the whole ten minutes."
    }
   ],
   "tasks": [
    "Drag CUTOFF all the way down, or hold `↓`.",
    "Now bring it back up slowly with `↑`. Hold Shift for bigger steps."
   ]
  },
  {
   "id": "reso",
   "title": "Add resonance",
   "lead": "RESO boosts the sound right at the cutoff. Turn it up and you'll hear a whistle on top of the bass.",
   "done": "There's your acid sound.",
   "look": "See the peak where the filter cuts off? That's the whistle.",
   "more": [
    {
     "q": "Where does the whistle come from?",
     "a": "The filter feeds some of its output back into its input, so whatever sits at the cutoff keeps getting louder. It's a bit like feedback from a microphone, just under control."
    },
    {
     "q": "Why does it only squelch when I move CUTOFF?",
     "a": "The whistle sits wherever the cutoff is. When you move the cutoff, it sweeps through the overtones of the note, and that's the squelch."
    }
   ],
   "tasks": [
    "Press `→` to get to RESO and turn it up to 90 or so.",
    "Press `←` to go back to CUTOFF and move it around slowly."
   ]
  },
  {
   "id": "envelope",
   "title": "Let the notes open the filter",
   "lead": "ENVELOPE makes every note open the filter for a moment. NORM DEC sets how long it takes to close again.",
   "done": "Now the notes run into each other.",
   "look": "Every note pushes the treble up for a moment.",
   "more": [
    {
     "q": "Why turn it back down?",
     "a": "High ENVELOPE and short NORM DEC gives you the classic chirpy 303 sound. It's great, but this track doesn't do that. It drones, so you want a small envelope and a long decay."
    },
    {
     "q": "Some notes ignore NORM DEC",
     "a": "Those are the accented ones. They have a knob of their own, ACC DEC, right next to it."
    }
   ],
   "tasks": [
    "Press `→` until you're on ENVELOPE and turn it up past 60.",
    "Press `2`, go to NORM DEC and try it low, then high.",
    "Leave NORM DEC high and turn ENVELOPE back down below 35."
   ]
  },
  {
   "id": "pattern",
   "title": "Accents and slides",
   "lead": "A slide ties a note to the next one, so there's no gap between them. An accent makes a note louder and opens the filter more. This track is full of slides.",
   "done": "Much better already.",
   "look": "Taller blocks are higher notes. The bright ones have an accent, the ramps are slides.",
   "more": [
    {
     "q": "What are the 16 steps?",
     "a": "One bar, cut into sixteenth notes. When it gets to the end, it starts over."
    },
    {
     "q": "What does a slide do exactly?",
     "a": "The note keeps ringing and the pitch glides to the next one. The next note doesn't get a new attack. If there's a rest after it, there's nothing to slide to."
    },
    {
     "q": "Where do I put the accents?",
     "a": "Try one on step 1 and one or two in between the kicks. Leave most steps without one, otherwise you won't notice them."
    }
   ],
   "tasks": [
    "Click in the SLIDE row under at least four steps. On the keyboard: `7`, arrows, then `s`.",
    "Click in the ACCENT row under two or three steps. The key is `a`."
   ]
  },
  {
   "id": "drive",
   "title": "Make it dirty",
   "lead": "There are two places to add distortion. DRIVE sits before the filter, and MUFFLER comes after it. Setting 3 works like a fuzz pedal.",
   "done": "That's the dirt we're after.",
   "look": "The small ripples are the whistle. Watch what DRIVE and the pedal do to them.",
   "more": [
    {
     "q": "Is that how they did it?",
     "a": "Partly. Tim Taylor and Dan Zamani made the remix, and Taylor told Red Bull Music Academy they ran it through an old guitar pedal they found in the studio. Nobody remembers which one, so ours is a guess."
    },
    {
     "q": "Does a real TB-303 have these knobs?",
     "a": "No. It has no DRIVE and no MUFFLER, and just one DECAY knob. The extra knobs are based on the Devil Fish, a well-known modification."
    },
    {
     "q": "I have a Behringer TD-3-MO. Where's DRIVE?",
     "a": "It's labelled OVERDRIVE there."
    },
    {
     "q": "The bass went silent",
     "a": "DRIVE is probably at zero. Then nothing gets into the filter."
    }
   ],
   "tasks": [
    "Press `2`, go to DRIVE and turn it up past 75. The whistle gets buried.",
    "Turn it back down below 65, until you can hear the whistle again.",
    "Set MUFFLER to 3."
   ]
  },
  {
   "id": "kick",
   "title": "Put a kick under it",
   "lead": "Over to the drum machine. The bassline is muted for now. Press `M` if you want it back.",
   "done": "There's your kick.",
   "look": "One row per drum, one column per step.",
   "more": [
    {
     "q": "Why so long?",
     "a": "The kick on the record is deep and rings for almost half a beat. It fills up the low end, so the bassline doesn't have to."
    },
    {
     "q": "The kick and the bass clash",
     "a": "Turn BD TUNE until they don't. Ours is already set to about 49 Hz, the same as the record."
    },
    {
     "q": "Which drum machine is this?",
     "a": "It's based on the TR-606, the little box Roland made to go with the TB-303. The remix is said to use a TR-909, which hits harder. You program them the same way."
    }
   ],
   "tasks": [
    "Press `0` to bring the drums to the front.",
    "Put the BASS DRUM on steps 1, 5, 9 and 13. Click the grid, or use the arrows and `Enter`.",
    "Press `2` and turn BD DECAY up past 50."
   ]
  },
  {
   "id": "hats",
   "title": "Add the hats",
   "lead": "The closed hat plays on every step, quietly, and keeps things moving. The open hat goes between the kicks.",
   "done": "Now it's rolling.",
   "look": "Closed hats on every step, open hats between the kicks.",
   "more": [
    {
     "q": "How loud should they be?",
     "a": "Quieter than you'd think. If you notice the hats before the bassline, turn HI HAT down."
    },
    {
     "q": "Why does the open hat get cut off?",
     "a": "A closed hat always stops an open one, same as on a real drum kit."
    },
    {
     "q": "What's HAT DEC for?",
     "a": "It sets how long the hats ring. Keep it short here, or the hats turn into one long hiss."
    }
   ],
   "tasks": [
    "Put the CLOSED HAT on all 16 steps. Pressing `e` fills in the row for you.",
    "Put the OPEN HAT on steps 3, 7, 11 and 15."
   ]
  },
  {
   "id": "snare",
   "title": "Clap and snare",
   "lead": "The clap goes on beats two and four. The snare fills in a few steps around it.",
   "done": "Good.",
   "look": "The clap lands on every second kick.",
   "more": [
    {
     "q": "Where does the snare work best?",
     "a": "Try step 8, 10 or 16. One or two are plenty."
    },
    {
     "q": "Did the 606 have a clap?",
     "a": "No, we added that. The original has a kick, a snare, two toms, a cymbal and two hats."
    },
    {
     "q": "What's SNAPPY?",
     "a": "The rattle of the wires under the snare. Turn it up for more noise."
    }
   ],
   "tasks": [
    "Put the CLAP on steps 5 and 13.",
    "Add a SNARE or two wherever you like."
   ]
  },
  {
   "id": "grit",
   "title": "Distort the drums",
   "lead": "The drums sound a bit too clean next to that bassline, so let's distort them as well.",
   "done": "Now the two fit together.",
   "look": "The bright ones have an accent.",
   "more": [
    {
     "q": "What's LEVEL for?",
     "a": "Distortion makes the drums louder, and louder always sounds better at first. Turn LEVEL down until the volume matches, then decide if you like it."
    },
    {
     "q": "How much is too much?",
     "a": "When you can't tell the hats apart anymore, back it off."
    },
    {
     "q": "What does the accent do here?",
     "a": "It makes every drum on that step louder."
    }
   ],
   "tasks": [
    "Press `3` and switch DISTORTION on.",
    "Press `5` and turn DRIVE up to about 20. You don't need much.",
    "Put an ACCENT on one or two steps, in the top row of the grid."
   ]
  },
  {
   "id": "line",
   "title": "Write your own bassline",
   "lead": "Both machines are running now, so you'll hear right away what works.",
   "done": "Nice, that's yours.",
   "look": "Your notes. Taller is higher.",
   "more": [
    {
     "q": "Any tips?",
     "a": "Stay on the lowest note most of the time and don't use too many different ones. `o` jumps an octave. It should be a bit boring on its own, because the filter does the rest."
    },
    {
     "q": "Should I leave gaps?",
     "a": "You can, with `x`. The record hardly has any, though. If you want it to drone, use slides instead."
    },
    {
     "q": "Can I play the riff from Blade?",
     "a": "Sure, put it in yourself. We leave it out because it isn't ours to give away. The track is in E flat minor, and the panel shows E flat as D#."
    }
   ],
   "tasks": [
    "Press `7`, pick a step with `←` `→` and change its note with `↑` `↓`. Change three of them.",
    "Press `r` if you want a random line instead. `z` undoes it."
   ]
  },
  {
   "id": "ride",
   "title": "Play it live",
   "lead": "Everything's running. All that's left is to open the filter, slowly, and drop the kick out before the end.",
   "done": "And that's how you play it.",
   "look": "The right side comes up as you open the filter.",
   "more": [
    {
     "q": "How long is eight bars?",
     "a": "About 14 seconds. Count to four, eight times."
    },
    {
     "q": "Isn't that too slow?",
     "a": "No. On the record this takes minutes. The notes never change, so you really notice when the sound does."
    },
    {
     "q": "What else can I do?",
     "a": "Mute the hats for a while and bring them back. Or bring DRIVE up a little towards the end."
    }
   ],
   "tasks": [
    "Turn CUTOFF up from 12 to about 32. Take your time, at least eight bars.",
    "Press `0` for the drums, then `m` to mute the BASS DRUM.",
    "Wait four bars and press `m` again, right on the one."
   ]
  }
 ],
 "glossary": [
  {
   "term": "Cutoff",
   "text": "The point where the filter starts turning things down."
  },
  {
   "term": "Resonance",
   "text": "A boost right at the cutoff. It's the RESO knob, and it makes the whistle."
  },
  {
   "term": "Envelope",
   "text": "What happens to the filter during a single note: it opens, then closes again."
  },
  {
   "term": "Accent",
   "text": "A step that's louder and opens the filter more."
  },
  {
   "term": "Slide",
   "text": "A note that runs into the next one without a gap."
  },
  {
   "term": "Overtones",
   "text": "The higher, quieter tones in every note. They're why a saw sounds brighter than a square."
  },
  {
   "term": "Step",
   "text": "A sixteenth note. There are 16 of them in a bar."
  },
  {
   "term": "Pattern",
   "text": "One bar of steps that loops."
  },
  {
   "term": "BPM",
   "text": "Beats per minute. This track runs at 136."
  }
 ]
}
