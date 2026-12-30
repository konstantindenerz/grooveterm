const COPY = {
 "page": {
  "title": "Build an acid track",
  "intro": "This walks you through making an acid track on two machines: B4SS for the bassline and B34T for the drums. It's the same panel you get in the terminal, with the same keys.",
  "inspiration": "We're going for the dark, distorted acid you'd have heard in a warehouse in the nineties. The riff and the beat are our own.",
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
     "a": "Either works for acid. We'll use the square here. It's hollow on its own, but it gets really nasty once it goes through the pedal in chapter 6."
    }
   ],
   "tasks": [
    "Click SAW under WAVEFORM, then go back to SQUARE. On the keyboard that's `3` and the arrows."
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
     "a": "Lower than you'd expect. If it's wide open from the start, you've got nowhere left to go."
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
    },
    {
     "q": "Why turn it back down?",
     "a": "RESO takes away bass as it goes up. At 75 you still get the whistle, but the line keeps some weight."
    }
   ],
   "tasks": [
    "Press `→` to get to RESO and turn it up to 90 or so.",
    "Press `←` to go back to CUTOFF and move it around slowly.",
    "Bring RESO back down to about 75."
   ]
  },
  {
   "id": "envelope",
   "title": "Let the notes open the filter",
   "lead": "ENVELOPE makes every note open the filter for a moment. NORM DEC sets how long it takes to close again.",
   "done": "Now every note has some bite.",
   "look": "Every note pushes the treble up for a moment.",
   "more": [
    {
     "q": "Why turn it back down?",
     "a": "With ENVELOPE all the way up, every note chirps and you stop noticing CUTOFF. Around 40 each note still has some bite, and you can do the rest by hand."
    },
    {
     "q": "Some notes ignore NORM DEC",
     "a": "Those are the accented ones. They have a knob of their own, ACC DEC, right next to it."
    }
   ],
   "tasks": [
    "Press `→` until you're on ENVELOPE and turn it up past 60.",
    "Press `2`, go to NORM DEC and try it below 30, then above 70.",
    "Leave NORM DEC at about 50.",
    "Press `1` and bring ENVELOPE back down to about 40."
   ]
  },
  {
   "id": "pattern",
   "title": "Accents and slides",
   "lead": "An accent makes a note louder and opens the filter more. A slide ties a note to the next one, so there's no gap between them. This line gets its push from the accents.",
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
     "a": "Try steps 1, 5, 9 and 13 first, then move one or two off the beat. If every step has one, none of them stand out."
    },
    {
     "q": "How many slides do I need?",
     "a": "One or two. The gaps give this line its bounce, and slides fill them in."
    }
   ],
   "tasks": [
    "Click in the ACCENT row under at least four steps. On the keyboard: `7`, arrows, then `a`.",
    "Click in the SLIDE row under one step that has a note after it. The key is `s`."
   ]
  },
  {
   "id": "drive",
   "title": "Make it dirty",
   "lead": "There are two places to add distortion. DRIVE sits before the filter, and MUFFLER comes after it. Setting 3 works like a fuzz pedal, and it's the big one here.",
   "done": "That's the dirt we're after.",
   "look": "This is the actual waveform. Watch how jagged it gets when the pedal comes on.",
   "more": [
    {
     "q": "Why does the pedal sound dirtier than DRIVE?",
     "a": "It comes last. DRIVE sits before the filter, so the filter takes most of the fizz right back out. Nothing takes it out after the pedal."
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
    "Press `2`, go to DRIVE and turn it up past 75. It gets thicker, but not really dirty.",
    "Turn it back down to about 50.",
    "Set MUFFLER to 3. There it is."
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
     "a": "A longer kick fills up the low end. The pedal takes most of the bass out of the bassline, so there's room for it."
    },
    {
     "q": "The kick and the bass clash",
     "a": "Turn BD TUNE until they don't. It's down at 16 here, so the kick sits below the bassline."
    },
    {
     "q": "Which drum machine is this?",
     "a": "It's based on the TR-606, the little box Roland made to go with the TB-303."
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
    "Put the CLOSED HAT on all 16 steps. The quick way is to press `e` three times.",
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
     "a": "Try step 8, 11 or 16. One or two are plenty."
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
     "a": "Yes, a few. `x` makes a step silent, and that's what makes a line bounce. If you want it to drone, fill the gaps and add slides."
    },
    {
     "q": "What key is this in?",
     "a": "F minor. The notes that fit are F, G, G#, A#, C, C# and D#. The ones in between can sound great too, just don't stay on them."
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
     "a": "No. The notes never change, so you really notice when the sound does."
    },
    {
     "q": "What else can I do?",
     "a": "Mute the hats for a while and bring them back. Or bring DRIVE up a little towards the end."
    }
   ],
   "tasks": [
    "Turn CUTOFF up from 14 to about 36. Take your time, at least eight bars.",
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
