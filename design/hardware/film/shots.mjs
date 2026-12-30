// The screenplay: every shot with its time, and the data for the page. Run by finish.sh
import {writeFileSync,statSync,existsSync,mkdirSync} from 'node:fs'
import {WORK} from './lib.mjs'
mkdirSync('site',{recursive:true})
const A=b=>+(3+b*1.875).toFixed(3),B=b=>+(1.6+b*240/132).toFixed(3)
const bar=(a,b)=>b?`Takt ${a} bis ${b}`:`Takt ${a}`
const s=(t,at,bar,h,p,x)=>({t,at,bar,h,p,x})
const studio=[
 s(0,.95,'Vorlauf','Schwarz, ein Prompt','Ein Cursor blinkt. Jemand tippt den Namen, Enter. Es gibt noch keinen Ton.','$ grooveterm'),
 s(1.4,A(.5),'bis Takt 1','Flach wie im Terminal','Die Oberfläche steht frontal im Schwarzen, silver, night und die 3. Auf der Eins läuft die Bassline los, allein.'),
 s(A(1),A(1.62),bar(2),'Es wird Hardware','Auf jeden Viertel springt eine Gruppe hoch: obere Knöpfe, große Knöpfe, Tasten, LEDs. Das Studiolicht geht auf, das Gehäuse wird sichtbar.'),
 s(A(2),A(3.4),bar(3,4),'Der erste volle Blick','Die Drums setzen ein, die rote Wanne geht an. Die Kamera sinkt ohne Schnitt in die Dreiviertelansicht.','Acid bassline and drum machine for your terminal'),
 s(A(4),A(5),bar(5,6),'Makro: CUTOFF','Der Knopf dreht auf und wieder zu, der Filter öffnet hörbar mit. Sehr geringe Schärfentiefe.','↑ ↓  turn a knob'),
 s(A(6),A(7),bar(7,8),'Zwei Hände','CUTOFF und RESO bewegen sich gleichzeitig, von oben gesehen, damit man die Zahlen lesen kann.','[ ]  and a second one at the same time'),
 s(A(8),A(8.5),bar(9),'Drum 6','Das Raster als LED-Feld, der Lauf zieht darüber.','8 drum voices, no samples'),
 s(A(9),A(9.4),bar(10),'Bassdrum weg','Schnitt genau auf den fehlenden Schlag. Das M leuchtet, das rote Licht wird ruhig.','F1  mutes the bass drum'),
 s(A(10),A(10.55),bar(11),'Fahrt mit dem Lauflicht','Die Kamera fährt so schnell wie der Sequenzer. Die Step-LED bleibt im Bild, die Schrift zieht vorbei. Der Bass kommt zurück.','i  write mode: turn a knob while it runs'),
 s(A(11),A(11.6),bar(12),'Die Steps haben es gemerkt','Ruhiger Blick auf die Zeile LOCK mit den roten Marken. Die Bewegung spielt jetzt von allein.','the steps remember it'),
 s(A(12),A(12.5),bar(13),'Das Pedal','MUFFLER springt auf 3, der Klang reißt auf.','fuzz pedal after the filter'),
 s(A(13),A(13.6),bar(14),'Die Welle dazu','Der Ausgang als Leuchtspur hinter Glas, sichtbar zerrissen.','fuzz pedal after the filter'),
 s(A(14),A(15.2),bar(15,16),'Die Rückseite','Breakdown ohne Bassdrum, der Filter fährt hoch. Ein MIDI-Stecker rastet auf dem letzten Viertel des ersten Takts ein.','$ grooveterm --midi-out td-3'),
 s(A(16),A(16.4),bar(17),'Gelb auf Gelb','Drop. Neues Gehäuse, neues Set, der Name liegt als Schrift auf dem Boden.','T  4 cases, 4 looks'),
 s(A(17),A(17.5),bar(18),'C64 auf Violett','Reißschwenk statt Blende. Die Bewegung läuft durch den Schnitt.','T  4 cases, 4 looks'),
 s(A(18),A(18.5),bar(19),'Schwarz auf Schwarz','Nur Aufdruck und LEDs zeichnen die Form.','T  4 cases, 4 looks'),
 s(A(19),A(19.35),bar(20),'Vier Looks, vier Beats','Zurück zu Silber. Auf jedem Viertel wechselt die Zeichnung der Oberfläche, die letzte ist wieder night.','T  4 cases, 4 looks'),
 s(A(20),A(21),bar(21,22),'Alles auseinander','Auf die Eins fliegen Knöpfe, Tasten, Panel und Platine hoch und schweben. Auf dem letzten Beat schnappt alles zusammen.','written in Rust'),
 s(A(22),A(22.5),bar(23),'Tiefe Kamera','Dicht über der Tischkante, die Tasten spielen Pattern 2.','8 patterns per machine, chain them'),
 s(A(23),A(23.6),bar(24),'Weit','Das ganze Gerät, der Filter geht ein letztes Mal auf.','8 patterns per machine, chain them'),
 s(A(24),A(25.9),'Ausklang','Stopp','RUN/STOP wird gedrückt. Der Ton reißt ab, das Studio geht aus, nur das rote Licht bleibt. Name und Adresse stehen darüber.','Play it in your browser')]
const blackout=[
 s(0,B(-.25),'Vorlauf','Eine LED flackert','Schwarz. Dann zündet die Bodenwanne, unruhig wie eine alte Röhre.'),
 s(B(0),B(.5),bar(1),'Der Bass atmet','Die Bassline allein, Filter fast zu. Das rote Licht folgt ihr.'),
 s(B(1),B(1.45),bar(2),'Lauflicht','Makrofahrt mit der Step-LED über die ganze Reihe.'),
 s(B(2),B(2.5),bar(3),'CUTOFF, Millimeter für Millimeter','Der rote Zeiger wandert. Man hört, was man sieht.'),
 s(B(3),B(3.75),bar(4),'Die Spur','Die Wellenform im Display wird mit jedem Schlag rauer.'),
 s(B(4),B(4.6),bar(5),'Hats, noch keine Kick','Das Drum-Raster leuchtet auf. Der fehlende Bass hält die Spannung.'),
 s(B(5),B(5.6),bar(6),'Tasten','Sie senken sich mit jeder Note.'),
 s(B(6),B(6.7),bar(7),'Das Gesicht','Der böse Smiley, langsam näher.'),
 s(B(7),B(7.4),bar(8),'Luft anhalten','Drums raus, Filter ganz auf, das Licht stirbt bis zur letzten Viertel.'),
 s(B(8),B(8.2),bar(9),'Drop','Kick und Fuzz-Pedal gleichzeitig. Das ganze Gerät, das Licht schlägt auf jeden Beat.'),
 s(B(8.5),B(8.7),bar(9),'Ecke','Halber Takt, nur Rot.'),
 s(B(9),B(9.2),bar(10),'CUTOFF, jetzt schnell','Derselbe Knopf wie in Takt 3, jetzt weit offen.'),
 s(B(9.5),B(9.75),bar(10),'Aufsicht','Kurzer Überblick, die Kamera dreht weiter.'),
 s(B(10),B(10.25),bar(11),'Steps, Gesicht, Raster','Drei Schnitte in einem Takt, die letzten zwei je einen Beat lang.'),
 s(B(11),B(11.7),bar(12),'Frontal','Symmetrisch, die Kamera zieht zurück, der Filter geht auf.'),
 s(B(12),B(13.9),'Ausklang','Stille','Stopp auf die Eins. Erst geht das Licht, dann die LEDs, dann steht der Name da.','Play it in your browser')]
const mb=f=>existsSync('site/'+f)?(statSync('site/'+f).size/1e6).toFixed(1).replace('.',',')+' MB':'?'
const FILMS=[
 {id:'studio',length:'53 Sekunden',size:`1080p, 30 Bilder pro Sekunde. README-Fassung ${mb('grooveterm-studio-readme.mp4')}, Master ${mb('grooveterm-studio.mp4')}.`,shots:studio,
  arc:[['Terminal',9.2,'#141416'],['Verwandlung',7.6,'#b01226'],['Regler und Drums',28.4,'#4a4a4d'],['Pedal',7.1,'#b01226'],['MIDI',7.1,'#4a4a4d'],['Themes',14.2,'#8a6a00'],['Innenleben',7.2,'#0b5148'],['Finale',19.2,'#141416']]},
 {id:'blackout',length:'29 Sekunden',size:`1080p, 30 Bilder pro Sekunde. README-Fassung ${mb('grooveterm-blackout-readme.mp4')}, Master ${mb('grooveterm-blackout.mp4')}.`,shots:blackout,
  arc:[['Zündung',6,'#2b2b2e'],['Bass allein',27,'#4d0a14'],['Hats, Spannung',20.5,'#7a0f1e'],['Luft anhalten',6.8,'#2b2b2e'],['Drop',27,'#c0142a'],['Stille',12.7,'#2b2b2e']]}]
export {FILMS}
writeFileSync('site/shots.js','// Einstellungen beider Filme: Zeit in Sekunden, Takt, Titel, Bild, Text im Film\nconst FILMS = '+JSON.stringify(FILMS.map(f=>({...f,shots:f.shots.map(({at,...r})=>r)})),null,1)+'\n')
