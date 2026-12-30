// The screenplay: every shot with its time, and the data for the page. Run by finish.sh
import {writeFileSync,statSync,existsSync,mkdirSync} from 'node:fs'
import {WORK} from './lib.mjs'
mkdirSync('site',{recursive:true})
const A=b=>+(3+b*1.875).toFixed(3),B=b=>+(1.6+b*240/132).toFixed(3)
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
const mb=f=>existsSync('site/'+f)?(statSync('site/'+f).size/1e6).toFixed(1)+' MB':'?'
const FILMS=[
 {id:'studio',length:'53 seconds',size:`1080p, 30 frames per second. README version ${mb('grooveterm-studio-readme.mp4')}, master ${mb('grooveterm-studio.mp4')}.`,shots:studio,
  arc:[['Terminal',9.2,'#141416'],['Into hardware',7.6,'#b01226'],['Knobs and drums',28.4,'#4a4a4d'],['Pedal',7.1,'#b01226'],['MIDI',7.1,'#4a4a4d'],['Themes',14.2,'#8a6a00'],['In pieces',7.2,'#0b5148'],['Ending',19.2,'#141416']]},
 {id:'blackout',length:'29 seconds',size:`1080p, 30 frames per second. README version ${mb('grooveterm-blackout-readme.mp4')}, master ${mb('grooveterm-blackout.mp4')}.`,shots:blackout,
  arc:[['Power on',6,'#2b2b2e'],['Bass alone',27,'#4d0a14'],['Hats, no kick',20.5,'#7a0f1e'],['Hold',6.8,'#2b2b2e'],['Drop',27,'#c0142a'],['Silence',12.7,'#2b2b2e']]}]
export {FILMS}
writeFileSync('site/shots.js','// Shots of both films: time in seconds, bar, title, picture, words in the film\nconst FILMS = '+JSON.stringify(FILMS.map(f=>({...f,shots:f.shots.map(({at,...r})=>r)})),null,1)+'\n')
