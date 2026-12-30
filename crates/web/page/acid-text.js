const COPY = {
 "page": {
  "title": "Build an acid track",
  "intro": "Make an acid techno track in about ten minutes, and hear what each knob does along the way.",
  "inspiration": "The idea comes from the blood rave in Blade (1998) and the track that plays there, the Pump Panel's remix of New Order's \"Confusion\". We go for its key, its speed, its dirt and its long build-up, but the notes are our own.",
  "start": "Start",
  "sound_hint": "Sound comes on when you press Start. Turn your volume down a little first.",
  "speaker_hint": "Use headphones or real speakers if you can. Laptop speakers hardly play any bass.",
  "more": "Tell me more",
  "less": "Show less",
  "next": "Next",
  "back": "Back",
  "glossary_title": "Words you'll run into",
  "end_title": "That's your track",
  "end_text": "You built it from one buzzing note and a few drums. The full panel has the same sound with every knob on it, so you can keep going there.",
  "link_panel": "Open the full panel",
  "link_guide": "Learn the panel",
  "link_terminal": "Get it for your terminal",
  "start_sound": "Hear how it sounded at the start",
  "mine": "Back to my sound",
  "listen": "Hear the finished track",
  "listen_stop": "Stop the track",
  "notice": "Inspired by the Roland TB-303 and TR-606. grooveterm is an independent project, not affiliated with or endorsed by Roland. Product names belong to their owners and are only used for comparison."
 },
 "chapters": [
  {
   "id": "note",
   "title": "One raw note",
   "lead": "This is the bassline before anything happens to it. It's a plain buzz, and every bass sound you make from here starts with it.",
   "task": "Switch between saw and square, and listen to how the buzz changes.",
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
   ]
  },
  {
   "id": "cutoff",
   "title": "Take the brightness away",
   "lead": "A filter lets the low tones through and holds back the high ones. CUTOFF sets where it starts holding back.",
   "task": "Turn CUTOFF all the way down, then slowly up again.",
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
   ]
  },
  {
   "id": "reso",
   "title": "Make the edge whistle",
   "lead": "RESO makes the filter louder right at its edge. Turn it up and a whistle appears on top of the bass.",
   "task": "Turn RESO nearly all the way up, then move CUTOFF slowly.",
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
   ]
  },
  {
   "id": "envelope",
   "title": "Let every note move it",
   "lead": "You don't have to turn the filter yourself. Each note throws it open and it falls shut again, and that quick fall is the chirp.",
   "task": "Turn ENVELOPE up, then try NORM DEC low and high.",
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
   ]
  },
  {
   "id": "pattern",
   "title": "Accents and slides",
   "lead": "The same notes can plod or groove. An accent hits harder and opens the filter further, and a slide glides into the next note.",
   "task": "Click a few steps to give them accents and slides.",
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
     "a": "Start with two or three accents, away from the kick. Then put a slide right before a high note. If every step is accented, none of them stands out."
    }
   ]
  },
  {
   "id": "drive",
   "title": "Push it too hard",
   "lead": "There are two ways to get dirt. DRIVE pushes the note too hard into the filter, and the pedal tears up what comes out of it, whistle and all.",
   "task": "Turn DRIVE up slowly until it growls, then switch the pedal on.",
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
     "q": "Where are these on the full panel?",
     "a": "DRIVE is a knob of its own, called OVERDRIVE on a Behringer TD-3-MO. The pedal is the last position of the MUFFLER switch."
    }
   ]
  },
  {
   "id": "drums",
   "title": "Bring in the drums",
   "lead": "The bassline needs something to lean on. The kick gives you the beat, and the other drums fill the gaps around it.",
   "task": "Switch on the kick, then add the hats, the clap and the snare one by one.",
   "done": "The beat is complete.",
   "look": "Each row is one drum, and a block lights up when it hits.",
   "more": [
    {
     "q": "Are these recordings?",
     "a": "No, every hit is calculated while you listen. The kick is a low tone that starts a bit higher and drops right away. The snare is a short tone with a burst of noise. The hats are six buzzing tones that don't fit together, which is why they sound like metal."
    },
    {
     "q": "What are these drums modelled on?",
     "a": "The TR-606, a small Roland drum machine from the early eighties that was made to go with the TB-303. The original has no clap, so that one's our addition."
    },
    {
     "q": "Why add them one by one?",
     "a": "Because that's how many techno tracks build up. Each new sound gets a moment to itself before the next one arrives. Try taking the kick out for a bar and bringing it back."
    }
   ]
  },
  {
   "id": "ride",
   "title": "Ride the filter",
   "lead": "Everything's running, and now you play it. One slow turn of CUTOFF can carry the whole track.",
   "task": "Turn CUTOFF up slowly over eight bars, then bring it back down.",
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
     "a": "Do it again with DRIVE a little higher. Or take the kick out on the way up and bring it back when CUTOFF reaches the top."
    }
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
