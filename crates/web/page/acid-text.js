const COPY = {
 "page": {
  "title": "Build an acid track",
  "intro": "Learn a bassline machine and a drum machine, the core of an acid track, on the real panel. B4SS plays the bass, B34T plays the drums. Every key and knob works the same in the terminal.",
  "inspiration": "The idea comes from the blood rave in Blade (1998) and the track that plays there, the Pump Panel's remix of New Order's \"Confusion\". We go for its key, its speed, its dirt and its long build-up, but the notes are our own.",
  "start": "Start",
  "sound_hint": "Sound comes on when you press Start. Turn your volume down a little first.",
  "speaker_hint": "Use headphones or real speakers if you can. Laptop speakers hardly play any bass.",
  "more": "Tell me more",
  "next": "Next",
  "back": "Back",
  "glossary_title": "Words you'll run into",
  "end_title": "That's your track",
  "end_text": "You built it from one buzzing note and an empty drum pattern, on the real panel. Everything works the same in your terminal.",
  "link_panel": "Open the full panel",
  "link_guide": "Learn the panel",
  "link_terminal": "Get it for your terminal",
  "start_sound": "Hear how it sounded at the start",
  "mine": "Back to my sound",
  "listen": "Hear the finished track",
  "listen_stop": "Stop the track",
  "notice": "Inspired by the Roland TB-303 and TR-606. grooveterm is an independent project, not affiliated with or endorsed by Roland. Product names belong to their owners and are only used for comparison.",
  "fill": "Fill it in for me",
  "room": "Warehouse",
  "parts": [
   "B4SS, the bassline",
   "B34T, the drums",
   "Both together"
  ],
  "keys": "`Space` runs and stops. `PgDn` and `PgUp` change the chapter. All other keys belong to the panel."
 },
 "chapters": [
  {
   "id": "note",
   "title": "One raw note",
   "lead": "This is the bassline before anything happens to it. It's a plain buzz, and every bass sound you make from here starts with it.",
   "done": "Same note, different buzz.",
   "look": "The ribbon is the wave itself: a saw climbs and drops, a square jumps up and down.",
   "more": [
    {
     "q": "Why does the same note sound so different?",
     "a": "A note is never one single tone. Higher, quieter tones called overtones ring along with it, and your ear hears the mix as one sound. A saw has all of them, so it's bright. A square mostly skips every second one, so it sounds hollow, a bit like a clarinet."
    },
    {
     "q": "Which one should I use?",
     "a": "Both are at home in acid. Saw gives the filter more to work with, so start there. Come back and try square once the filter is moving."
    }
   ],
   "tasks": [
    "Click SQUARE under WAVEFORM on the panel, then SAW again. With the keys: `3`, then the arrows."
   ]
  },
  {
   "id": "cutoff",
   "title": "Take the brightness away",
   "lead": "A filter lets the low tones through and holds back the high ones. CUTOFF sets where it starts holding back.",
   "done": "You've got the filter in your hand.",
   "look": "Low tones are on the left, high ones on the right, and the right side sinks as you turn down.",
   "more": [
    {
     "q": "What does this sound like in real life?",
     "a": "Music through a closed door. You still get the bass, but the bright part stays in the other room. Turning CUTOFF up is opening the door."
    },
    {
     "q": "Does the filter add anything?",
     "a": "Not with RESO down. It only takes away. That's why the raw note had to be so bright: there has to be something to remove."
    },
    {
     "q": "What do people do with it?",
     "a": "They leave it low so the bass sits under the drums, then open it when the track should lift. Try it about a third of the way up. That's a good place to start a track from."
    }
   ],
   "tasks": [
    "Drag CUTOFF all the way down, or hold `↓`.",
    "Bring it back up slowly with `↑`. Shift makes bigger steps."
   ]
  },
  {
   "id": "reso",
   "title": "Make the edge whistle",
   "lead": "RESO makes the filter louder right at its edge. Turn it up and a whistle appears on top of the bass.",
   "done": "There's the whistle.",
   "look": "Watch a peak grow at the edge of the slope, then follow it as CUTOFF moves.",
   "more": [
    {
     "q": "Where does the whistle come from?",
     "a": "The filter feeds part of its own output back into itself. Tones right at the edge get boosted each time round, so they stick out. You know the effect from singing in a tiled bathroom, where one pitch suddenly booms."
    },
    {
     "q": "Why do I have to move CUTOFF?",
     "a": "The whistle sits wherever the edge is. Keep CUTOFF still and it stays on one pitch. Move it and the whistle jumps from overtone to overtone, which is the squelch people mean when they say acid."
    },
    {
     "q": "What should I try?",
     "a": "Leave RESO close to the top and use only the lower half of CUTOFF. Small moves are enough."
    }
   ],
   "tasks": [
    "Press `→` to get to RESO and turn it up to 90 or more.",
    "Press `←` to go back to CUTOFF and move it slowly."
   ]
  },
  {
   "id": "envelope",
   "title": "Let every note move it",
   "lead": "You don't have to turn the filter yourself. Each note throws it open and it falls shut again, and that quick fall is the chirp.",
   "done": "Now it moves by itself.",
   "look": "Each note starts with a burst that reaches far right, then falls back to the left.",
   "more": [
    {
     "q": "What do the two knobs do?",
     "a": "Think of a door with a closer on it. ENVELOPE is how hard you push it open. NORM DEC is how long it takes to fall shut."
    },
    {
     "q": "Short or long?",
     "a": "Short gives you a dry blip at the start of each note. Long gives you a drawn-out \"yow\". Very long and the next note arrives before the filter has closed, so everything stays bright."
    },
    {
     "q": "Why don't some notes react to NORM DEC?",
     "a": "Those are accented notes. They have their own knob, called ACC DEC on the full panel. Accents are up next."
    },
    {
     "q": "What should I try?",
     "a": "Set ENVELOPE high, NORM DEC around the middle and CUTOFF low. The filter now has a long way to fall, and you hear all of it."
    }
   ],
   "tasks": [
    "Go to ENVELOPE with `→` and turn it up past 60.",
    "Press `2` for MODS, go to NORM DEC and try it low and high."
   ]
  },
  {
   "id": "pattern",
   "title": "Accents and slides",
   "lead": "The same notes can plod or groove. An accent hits harder and opens the filter further, and a slide glides into the next note.",
   "done": "Now it has a groove.",
   "look": "Taller blocks are higher notes, glowing ones are accents and ramps are slides.",
   "more": [
    {
     "q": "What's a step?",
     "a": "The pattern is one bar cut into 16 equal pieces. Each piece is a step and holds a note or a rest. When it reaches the end, it starts over."
    },
    {
     "q": "What does a slide really do?",
     "a": "It works like a trombone: the pitch moves, but nobody takes a new breath. The next note doesn't get its own attack or its own chirp. If the next step is a rest, there's nothing to slide into and you won't hear a slide."
    },
    {
     "q": "Can I put accents next to each other?",
     "a": "Yes, and it's worth it. With RESO up, each of the first few accents in a row pushes the filter a little higher than the last."
    },
    {
     "q": "Where should they go?",
     "a": "Try one on step 1 and two between the kicks. Then put a slide right before a high note. If every step is accented, none of them stands out."
    }
   ],
   "tasks": [
    "Click in the ACCENT row below two or three steps. With the keys: `7`, arrows, then `a`.",
    "Click in the SLIDE row below a step. The key is `s`."
   ]
  },
  {
   "id": "drive",
   "title": "Push it too hard",
   "lead": "There are two ways to get dirt. DRIVE pushes the note too hard into the filter, and the pedal tears up what comes out of it, whistle and all.",
   "done": "That's the dirt.",
   "look": "The fine ripples are the whistle. DRIVE squashes them, and the pedal turns them into hard edges.",
   "more": [
    {
     "q": "What happens to the wave?",
     "a": "Shout into a cheap microphone and you get the same thing. It can only go so loud, so everything above that gets flattened. The quieter parts still come up, and the whole sound feels denser."
    },
    {
     "q": "Is more always better?",
     "a": "No. Near the top the growl covers the whistle from RESO. Turn up until you miss the whistle, then go back a little. If you turn DRIVE all the way down, the bassline goes silent, because nothing reaches the filter."
    },
    {
     "q": "Is that how the Blade track got its dirt?",
     "a": "Partly. The producers were Tim Taylor and Dan Zamani, and Taylor told Red Bull Music Academy they used an old guitar pedal they'd found in the studio. They still don't know what it was, so our pedal is a guess at the kind of sound."
    },
    {
     "q": "I have a Behringer TD-3-MO. Where is DRIVE?",
     "a": "It's called OVERDRIVE there."
    },
    {
     "q": "Does a real TB-303 have these knobs?",
     "a": "No. A stock one has no DRIVE, no MUFFLER and only one DECAY. The extra knobs follow a famous modification, the Devil Fish."
    }
   ],
   "tasks": [
    "Press `2` for MODS, go to DRIVE and turn it past 75. The whistle drowns.",
    "Go back below 65, until the whistle returns.",
    "Set MUFFLER to 3. That's the pedal."
   ]
  },
  {
   "id": "kick",
   "title": "Start with the kick",
   "lead": "Now the second machine. It has no notes, only drums and 16 steps to put them on. The kick goes on every beat. The bassline is muted for now, `M` brings it back.",
   "done": "That's the floor.",
   "look": "Each row is one drum, each column one step. A block lights up when it hits.",
   "more": [
    {
     "q": "What is this machine modelled on?",
     "a": "The TR-606, a small Roland drum machine from the early eighties. It was made to stand next to the TB-303. The Blade track used its big brother, the TR-909, which hits harder. The steps work the same way."
    },
    {
     "q": "Why every fourth step?",
     "a": "A bar has four beats and 16 steps, so a beat comes every four steps. Kick on all four is the pulse of techno. People call it four on the floor."
    },
    {
     "q": "Is it a recording?",
     "a": "No, every hit is calculated while you listen. The kick is a low tone that starts a bit higher and drops right away. BD TUNE sets how low, BD DECAY how long it rings."
    },
    {
     "q": "Why does my kick fight the bass?",
     "a": "Both live in the same low corner. Turn BD TUNE until they stop rubbing against each other. We've set it to a note that fits the bassline."
    }
   ],
   "tasks": [
    "Press `0`. The drums come to the front.",
    "Put the BASS DRUM on steps 1, 5, 9 and 13. Click the grid, or use the arrows and `Enter`.",
    "Press `2` for MODS and turn BD DECAY past 25."
   ]
  },
  {
   "id": "hats",
   "title": "Fill the gaps with hats",
   "lead": "The hats sit between the kicks. The open one goes right in the middle and makes the beat bounce, the closed ones keep it running.",
   "done": "Now it bounces.",
   "look": "The open hats land exactly between two kicks.",
   "more": [
    {
     "q": "Open or closed?",
     "a": "On a real drum kit a hat is two cymbals on a stand. Pressed together they go \"tss\", apart they ring. Here a closed hat also cuts off an open one that is still ringing, as it would on a kit."
    },
    {
     "q": "Why does it sound like metal?",
     "a": "It's six buzzing tones that don't fit together, with everything low taken out."
    },
    {
     "q": "What does HAT DEC do?",
     "a": "It sets how long they ring. Short is dry and tight, long is loose and noisy."
    }
   ],
   "tasks": [
    "Put the OPEN HAT on steps 3, 7, 11 and 15.",
    "Add at least four steps of CLOSED HAT around them."
   ]
  },
  {
   "id": "snare",
   "title": "Clap on two and four",
   "lead": "The clap answers the kick on every second beat. The snare is there for the small hits that push into the next bar.",
   "done": "There's your backbeat.",
   "look": "The clap lands together with every second kick.",
   "more": [
    {
     "q": "Where do snares work well?",
     "a": "Try step 8, 10 or 16. Hits off the beat pull you along. One or two are enough."
    },
    {
     "q": "Did the 606 have a clap?",
     "a": "No, that's our addition. It has bass drum, snare, two toms, cymbal and two hats."
    },
    {
     "q": "What does SNAPPY do?",
     "a": "A snare drum has wires under it that rattle. SNAPPY is how loud they are."
    }
   ],
   "tasks": [
    "Put the CLAP on steps 5 and 13.",
    "Add a SNARE wherever you like."
   ]
  },
  {
   "id": "grit",
   "title": "Make it hit",
   "lead": "So far it's a polite little drum machine. Accents make some steps louder, and distortion makes all of it bigger and rougher.",
   "done": "Now it hits.",
   "look": "Glowing blocks are accents.",
   "more": [
    {
     "q": "What does an accent do here?",
     "a": "It makes every drum on that step louder. On the bassline an accent belongs to one note, here it belongs to the whole step."
    },
    {
     "q": "Why distort drums?",
     "a": "A clean kick is mostly deep bass, and small speakers can't play that. Distortion adds tones above it, so you hear the kick everywhere."
    },
    {
     "q": "How much is too much?",
     "a": "When the hats turn into one long hiss, go back a little. And always compare at the same loudness, because louder fools everyone."
    }
   ],
   "tasks": [
    "Switch DISTORTION on. It's under `3`.",
    "Turn DRIVE up past 55. It's under `5`.",
    "Now it's louder too. Turn LEVEL down below 58. Still better?",
    "Put an ACCENT on a step or two, in the top row of the grid."
   ]
  },
  {
   "id": "line",
   "title": "Write your own line",
   "lead": "The bassline is a row of 16 steps, and each can have another note. Both machines are running, so you hear at once what fits.",
   "done": "That one's yours.",
   "look": "The blocks are your notes. Taller is higher.",
   "more": [
    {
     "q": "How do I write a good one?",
     "a": "Stay on the lowest note most of the time and repeat. An octave jump with `o` is an easy way to add movement, but too many sound like an exercise. One sour note, a step above the lowest, goes a long way."
    },
    {
     "q": "Can I play the Blade riff?",
     "a": "You can put in any notes you like. We don't include that riff, because it belongs to the people who wrote it. The key is already set: E flat minor, and E flat is D# on the panel."
    },
    {
     "q": "Why gaps?",
     "a": "A gap lets the kick through and makes the notes around it count. A long note does the same: `t` ties a step to the one before."
    }
   ],
   "tasks": [
    "Press `7` for the steps. `←` `→` pick a step, `↑` `↓` change its note. Move three notes.",
    "Press `x` on two steps to make them rests. The gaps make the groove.",
    "Out of ideas? Press `r` and the program rolls you a new line. `z` takes it back."
   ]
  },
  {
   "id": "ride",
   "title": "Play it",
   "lead": "Everything's running, and now you play it. One slow turn of CUTOFF can carry the whole track. Then you take the kick away, and everyone waits for it.",
   "done": "You played that.",
   "look": "The whole landscape rises on the right as you open up, then sinks again.",
   "more": [
    {
     "q": "How long is eight bars?",
     "a": "About 14 seconds at 136 BPM. Count to four, eight times over, one count per beat. It feels slow the first time, and it should."
    },
    {
     "q": "Why does this work so well?",
     "a": "The notes never change, so your ear follows the only thing that does. The sound gets brighter bit by bit, and people wait for it to arrive."
    },
    {
     "q": "What should I try next?",
     "a": "Turn the bassline down until you feel the kick again. Then mute the hats before a change and let them back in. Muting is half of playing live."
    }
   ],
   "tasks": [
    "Turn CUTOFF from 16 to about 45. Take eight bars.",
    "Press `0` for the drums, then `m` to mute the BASS DRUM.",
    "Wait four bars. Then press `m` again, right on the first beat."
   ]
  }
 ],
 "glossary": [
  {
   "term": "Cutoff",
   "text": "The point where the filter starts to hold back the higher tones."
  },
  {
   "term": "Resonance",
   "text": "A boost right at the cutoff, which you hear as a whistle; the knob is called RESO."
  },
  {
   "term": "Envelope",
   "text": "A movement that starts with every note, here the filter opening and falling shut."
  },
  {
   "term": "Accent",
   "text": "A step that hits harder than the others and opens the filter further."
  },
  {
   "term": "Slide",
   "text": "A glide from one note into the next without a new attack."
  },
  {
   "term": "Overdrive",
   "text": "Making a sound louder than the circuit can take, so its peaks get flattened and it turns rough."
  },
  {
   "term": "Step",
   "text": "One of the 16 equal pieces of a pattern, with a note, a drum hit or nothing on it."
  },
  {
   "term": "Pattern",
   "text": "A short loop of steps, here one bar long."
  },
  {
   "term": "BPM",
   "text": "Beats per minute, the speed of the track."
  },
  {
   "term": "Overtone",
   "text": "A higher, quieter tone that rings along with a note and gives it its character."
  }
 ]
}
