// The screenplay: every shot with its time, and the data for the page. Run by finish.sh
import {writeFileSync,statSync,existsSync,mkdirSync} from 'node:fs'
import {WORK} from './lib.mjs'
mkdirSync('site',{recursive:true})
const A=b=>+(3+b*1.875).toFixed(3),B=b=>+(1.6+b*240/132).toFixed(3)
const C=b=>+(3+b*240/134).toFixed(3),D=b=>+(3.2+b*240/132).toFixed(3)
const bar=(a,b)=>b?`bars ${a} to ${b}`:`bar ${a}`
const s=(t,at,bar,h,p,x)=>({t,at,bar,h,p,x})
const studio=[
 s(0,.95,'Lead-in','Black, one prompt','A cursor blinks. Someone types the name and hits Enter. No sound yet.','$ grooveterm'),
 s(1.4,A(.5),'up to bar 1','Flat, as in the terminal','The panel stands in the dark, seen from the front: silver, night, and the 3. The bassline starts on the one, on its own.'),
 s(A(1),A(1.62),bar(2),'It turns into hardware','One group pops up on every beat: small knobs, big knobs, keys, LEDs. The studio lights come up and you see the case.'),
 s(A(2),A(3.4),bar(3,4),'The first full view','The drums come in and the red tub lights up. The camera drops to the side without a cut.','Acid bassline and drum machine for your terminal'),
 s(A(4),A(5),bar(5,6),'Close on CUTOFF','The knob opens and closes, and you hear the filter follow. Very little is in focus.','↑ ↓  turn a knob'),
 s(A(6),A(7),bar(7,8),'Two hands','CUTOFF and RESO move at the same time. Seen from above, so you can read the numbers.','[ ]  and a second one at the same time'),
 s(A(8),A(8.5),bar(9),'Drum 6','The grid as a field of LEDs, with the playhead passing over it.','8 drum voices, no samples'),
 s(A(9),A(9.4),bar(10),'No bass drum','The cut lands on the missing kick. The M lights up and the red light calms down.','F1  mutes the bass drum'),
 s(A(10),A(10.55),bar(11),'Riding with the steps','The camera moves as fast as the sequencer. The LED stays in view while the print flies past. The kick is back.','i  write mode: turn a knob while it runs'),
 s(A(11),A(11.6),bar(12),'The steps remember','A calm look at the LOCK row and its red marks. The move now plays by itself.','the steps remember it'),
 s(A(12),A(12.5),bar(13),'The pedal','MUFFLER jumps to 3 and the sound tears open.','fuzz pedal after the filter'),
 s(A(13),A(13.6),bar(14),'What it looks like','The output as a trace behind glass, visibly torn.','fuzz pedal after the filter'),
 s(A(14),A(15.2),bar(15,16),'The back','A break without the kick while the filter climbs. A MIDI plug clicks in on the last beat of the first bar.','$ grooveterm --midi-out td-3'),
 s(A(16),A(16.4),bar(17),'Yellow on yellow','The kick is back. New case, new set, and the name lies on the floor in large letters.','T  4 cases, 4 looks'),
 s(A(17),A(17.5),bar(18),'C64 on violet','A whip pan instead of a fade. The move carries through the cut.','T  4 cases, 4 looks'),
 s(A(18),A(18.5),bar(19),'Black on black','Only the print and the LEDs show the shape.','T  4 cases, 4 looks'),
 s(A(19),A(19.35),bar(20),'Four looks, four beats','Back to silver. The drawing of the panel changes on every beat and ends on night.','T  4 cases, 4 looks'),
 s(A(20),A(21),bar(21,22),'All in pieces','Knobs, keys, panel and board fly up on the one and hang in the air. On the last beat it all snaps back together.','written in Rust'),
 s(A(22),A(22.5),bar(23),'Low camera','Just above the edge of the table. The keys play pattern 2.','8 patterns per machine, chain them'),
 s(A(23),A(23.6),bar(24),'Wide','The whole machine. The filter opens one last time.','8 patterns per machine, chain them'),
 s(A(24),A(25.9),'Ending','Stop','RUN/STOP goes down. The sound breaks off and the studio goes dark, only the red light stays. The name and the GitHub address appear above it.','For your terminal, on macOS and Linux')]
const blackout=[
 s(0,B(-.25),'Lead-in','An LED flickers','Black. Then the tub comes on, unsteady like an old tube.'),
 s(B(0),B(.5),bar(1),'The bass breathes','The bassline alone with the filter almost shut. The red light follows it.'),
 s(B(1),B(1.45),bar(2),'Running light','Up close along the whole row, together with the step LED.'),
 s(B(2),B(2.5),bar(3),'CUTOFF, bit by bit','The red pointer creeps up. You hear what you see.'),
 s(B(3),B(3.75),bar(4),'The trace','The wave on the display gets a little rougher.'),
 s(B(4),B(4.6),bar(5),'Hats, no kick yet','The drum grid lights up. The missing kick keeps you waiting.'),
 s(B(5),B(5.6),bar(6),'Keys','They go down with every note.'),
 s(B(6),B(6.7),bar(7),'The face','The evil smiley, slowly closer.'),
 s(B(7),B(7.4),bar(8),'Hold your breath','Drums out, filter wide open, and the light dies.'),
 s(B(8),B(8.2),bar(9),'Drop','Kick and fuzz pedal at once. The whole machine, with the light hitting on every beat.'),
 s(B(8.5),B(8.7),bar(9),'Corner','Half a bar of nothing but red.'),
 s(B(9),B(9.2),bar(10),'CUTOFF again','The same knob as in bar 3, now far open.'),
 s(B(9.5),B(9.75),bar(10),'From above','A short overview while the camera keeps turning.'),
 s(B(10),B(10.25),bar(11),'Steps, face, grid','Three shots in one bar, the last two for one beat each.'),
 s(B(11),B(11.7),bar(12),'Front','Symmetrical. The camera pulls back and the filter opens.'),
 s(B(12),B(13.9),'Ending','Silence','It stops on the one. The light goes first, then the LEDs, then the name is there.','For your terminal, on macOS and Linux')]
const track=[
 s(0,.95,'Lead-in','Black, one prompt','A cursor blinks. Someone types the name. No sound yet.','$ grooveterm'),
 s(1.4,C(.6),'up to bar 1','The first notes','The flat panel, as in the terminal. Someone types a bassline while the pattern runs.'),
 s(C(1),C(1.75),bar(2),'It turns into hardware','One group pops up on every beat: small knobs, big knobs, keys, LEDs. More notes fill the gaps.','Acid bassline and drum machine for your terminal'),
 s(C(2),C(2.5),bar(3),'Close on the keys','Every typed note pushes its key down.','Acid bassline and drum machine for your terminal'),
 s(C(3),C(3.5),bar(4),'CUTOFF','The filter opens, and you hear it follow.','↑ ↓  turn a knob'),
 s(C(4),C(4.6),bar(5),'DRIVE','A second knob, and the bass starts to growl.','[ ]  and a second one at the same time'),
 s(C(5),C(5.5),bar(6),'Riding with the steps','The camera moves as fast as the sequencer while the knob move is written into the steps.','i  write mode: turn a knob while it runs'),
 s(C(6),C(6.6),bar(7),'The steps remember','The cursor stands on step 6, and the line below reads its lock.','the steps remember it'),
 s(C(7),C(7.7),bar(8),'Drum 6 comes to the front','The other machine rises out of the panel. Four kicks, each set just before it plays.','0  Drum 6: 8 voices, no samples'),
 s(C(8),C(8.5),bar(9),'Closed hats','Along the 16 keys. One key thins them out or fills them up.','e  a hit every 4, 2 or 1 steps'),
 s(C(9),C(9.6),bar(10),'Open hats','The grid as bars of light, one for every hit.','e  a hit every 4, 2 or 1 steps'),
 s(C(10),C(10.5),bar(11),'Clap','Keys and grid together, seen from further away.'),
 s(C(11),C(11.5),bar(12),'The beat is complete','The whole machine for one full bar.'),
 s(C(12),C(12.6),bar(13),'No bass drum','Back to Bass 3. The kick is gone and the filter closes.','F1  mutes the bass drum'),
 s(C(13),C(13.6),bar(14),'The climb','CUTOFF opens again. The studio is dark now.'),
 s(C(14),C(14.3),bar(15),'Drop','The kick is back, the lights come on.'),
 s(C(15),C(15.5),bar(16),'What it looks like','The output as a trace behind glass.','distortion after the filter'),
 s(C(16),C(16.5),bar(17),'Pattern 2','The next pattern starts on the one.','8 patterns per machine'),
 s(C(17),C(17.5),bar(18),'Yellow on yellow','New case, new set, and the name lies on the floor in large letters.','T  4 cases, 4 looks'),
 s(C(18),C(18.5),bar(19),'C64 on violet','A whip pan instead of a fade.','T  4 cases, 4 looks'),
 s(C(19),C(19.5),bar(20),'Black on black','With the evil smiley.','T  4 cases, 4 looks'),
 s(C(20),C(20.5),bar(21),'Back to silver','One bar to breathe.'),
 s(C(21),C(22.2),bar(22,23),'What it is made of','Drum 6 comes apart. One label for each layer, on the beat.','terminal UI / sound engine in Rust / terminal or browser'),
 s(C(23),C(23.4),bar(24),'Back into the flat','Knobs and keys sink in, the case fades, the camera rises.'),
 s(C(24),C(25.6),'Ending','A terminal again','The flat panel slides into the lower third and plays on. The words stand above it.','For your terminal, on macOS and Linux')]
const dark=[
 s(0,.7,'Lead-in','Black, one prompt','So you know from the start that this runs in a terminal.','$ grooveterm'),
 s(1.4,D(.5),'up to bar 1','The bass breathes','An LED flickers on. The deep bassline of film 2, alone, and the red light follows it.'),
 s(D(1),D(1.5),bar(2),'Running light','Up close along the row of steps.'),
 s(D(2),D(2.5),bar(3),'CUTOFF, bit by bit','The red pointer creeps up.'),
 s(D(3),D(3.6),bar(4),'The trace','The wave on the display gets rougher.'),
 s(D(4),D(4.5),bar(5),'Hats, no kick yet','The small drum grid lights up.'),
 s(D(5),D(5.6),bar(6),'Keys','They go down with every note.'),
 s(D(6),D(6.6),bar(7),'The face','The evil smiley, slowly closer.'),
 s(D(7),D(7.4),bar(8),'Hold your breath','Drums out, filter open, and the light dies.'),
 s(D(8),D(8.3),bar(9),'Drop: Drum 6','The other machine rises on the one, with the kick and the pedal.'),
 s(D(8.5),D(8.75),bar(9),'16 keys','Along the row, half a bar.'),
 s(D(9),D(9.25),bar(10),'Bars of light','The grid, and the playhead passing over it.'),
 s(D(9.5),D(9.75),bar(10),'From above','A short overview.'),
 s(D(10),D(10.25),bar(11),'CUTOFF again','The same knob as in bar 3, opening further.'),
 s(D(10.5),D(10.75),bar(11),'Corner','Half a bar of nothing but red.'),
 s(D(11),D(11.3),bar(12),'Front, then flat','The camera pulls back and rises, knobs and keys sink in.'),
 s(D(12),D(13.7),'Ending','A terminal again','The flat panel slides into the lower third and plays on.','For your terminal, on macOS and Linux')]
const mb=f=>existsSync('site/'+f)?(statSync('site/'+f).size/1e6).toFixed(1)+' MB':'?'
const FILMS=[
 {id:'studio',length:'53 seconds',size:`1080p, 30 frames per second. README version ${mb('grooveterm-studio-readme.mp4')}, master ${mb('grooveterm-studio.mp4')}.`,shots:studio,
  arc:[['Terminal',9.2,'#141416'],['Into hardware',7.6,'#b01226'],['Knobs and drums',28.4,'#4a4a4d'],['Pedal',7.1,'#b01226'],['MIDI',7.1,'#4a4a4d'],['Themes',14.2,'#8a6a00'],['In pieces',7.2,'#0b5148'],['Ending',19.2,'#141416']]},
 {id:'blackout',length:'29 seconds',size:`1080p, 30 frames per second. README version ${mb('grooveterm-blackout-readme.mp4')}, master ${mb('grooveterm-blackout.mp4')}.`,shots:blackout,
  arc:[['Power on',6,'#2b2b2e'],['Bass alone',27,'#4d0a14'],['Hats, no kick',20.5,'#7a0f1e'],['Hold',6.8,'#2b2b2e'],['Drop',27,'#c0142a'],['Silence',12.7,'#2b2b2e']]},
 {id:'track',length:'51 seconds',size:`1080p, 30 frames per second. README version ${mb('grooveterm-track-readme.mp4')}, master ${mb('grooveterm-track.mp4')}.`,shots:track,
  arc:[['Terminal',9.4,'#141416'],['Bassline',7,'#b01226'],['Knobs and locks',14,'#4a4a4d'],['Drum 6',17.5,'#b01226'],['Break',7,'#141416'],['Drop',10.5,'#c0142a'],['Themes',14,'#8a6a00'],['Layers',7,'#0b5148'],['Flat again',13.6,'#141416']]},
 {id:'dark',length:'30 seconds',size:`1080p, 30 frames per second. README version ${mb('grooveterm-dark-readme.mp4')}, master ${mb('grooveterm-dark.mp4')}.`,shots:dark,
  arc:[['Terminal',10.6,'#2b2b2e'],['Bass alone',24,'#4d0a14'],['Hats, no kick',18,'#7a0f1e'],['Hold',6,'#2b2b2e'],['Drop: Drum 6',24,'#c0142a'],['Flat again',17.4,'#2b2b2e']]}]
export {FILMS}
writeFileSync('site/shots.js','// Shots of all films: time in seconds, bar, title, picture, words in the film\nconst FILMS = '+JSON.stringify(FILMS.map(f=>({...f,shots:f.shots.map(({at,...r})=>r)})),null,1)+'\n')
