"""station: 'Lamplight'. F major with a borrowed minor fourth, 84 bpm, 32 bars.

The motif starts on its second limb (F C | E D). Nylon guitar and soft hand
percussion keep a gentle pulse. 1-4 vamp, 5-12 theme (flute), 13-20 bridge
(cello), 21-28 theme with both, 29-32 turn back.
"""
from studio import Song, arp

HARM = [  # bar, beats, pad / guitar tones, bass
    (1, 4, 'A3 C4 G4', 'F2'), (2, 4, 'A3 C4 F4', 'D3'), (3, 4, 'A3 D4 F4', 'Bb2'), (4, 4, 'Bb3 D4 F4', 'C3'),
    (5, 4, 'A3 C4 G4', 'F2'), (6, 4, 'A3 D4 F4', 'Bb2'), (7, 4, 'G3 C4 E4', 'A2'), (8, 4, 'A3 C4 F4', 'D3'),
    (9, 4, 'Bb3 D4 F4', 'G2'), (10, 2, 'Bb3 D4 F4', 'C3'), (10.5, 2, 'Bb3 D4 E4', 'C3'), (11, 2, 'G3 C4 E4', 'A2'), (11.5, 2, 'A3 C4 F4', 'D3'), (12, 2, 'Bb3 D4 G4', 'G2'), (12.5, 2, 'Bb3 E4 G4', 'C3'),
    (13, 4, 'A3 D4 F4', 'Bb2'), (14, 4, 'G3 C4 E4', 'A2'), (15, 4, 'Bb3 D4 F4', 'G2'), (16, 2, 'A3 C4 F4', 'F3'), (16.5, 2, 'A3 C4 F#4', 'D3'),
    (17, 4, 'Bb3 D4 G4', 'G2'), (18, 4, 'Bb3 Db4 G4', 'Bb2'), (19, 4, 'A3 C4 F4', 'C3'), (20, 2, 'Bb3 D4 F4', 'C3'), (20.5, 2, 'Bb3 C4 E4', 'C3'),
    (21, 4, 'A3 C4 G4', 'F2'), (22, 4, 'A3 D4 F4', 'Bb2'), (23, 4, 'G3 C4 E4', 'A2'), (24, 4, 'A3 C4 F4', 'D3'),
    (25, 4, 'Bb3 D4 F4', 'G2'), (26, 2, 'Bb3 D4 F4', 'C3'), (26.5, 2, 'Bb3 D4 E4', 'C3'), (27, 2, 'A3 D4 F4', 'Bb2'), (27.5, 2, 'Bb3 Db4 G4', 'Bb2'), (28, 4, 'A3 C4 G4', 'F2'),
    (29, 4, 'A3 C4 F4', 'D3'), (30, 4, 'A3 D4 F4', 'Bb2'), (31, 4, 'Bb3 D4 F4', 'G2'), (32, 4, 'Bb3 D4 G4', 'C3')]
THEME = ('F4:1! C5:3 | E5:2! D5:2 | A4:1 E5:3 | G5:2! F5:1.8 r:.2 | '
         'D5:1! A4:1 Bb4:2 | C5:2 Bb4:2 | A4:1 G4:1 F4:2 | G4:2.6 r:1.4')
LAST = ('F4:1! C5:3 | E5:2! D5:2 | A4:1 E5:3 | G5:2! F5:1.8 r:.2 | '
        'D5:1! A5:1 Bb5:2 | A5:2 G5:2 | F5:2! Db5:1 F5:1 | C5:3.4 r:.6')


def build():
    s = Song('station', 84, 32, rubato=.05)
    gtr = s.part('guitar', 'John Valentine/Guitars/Nylon Acoustic Guitar', level=-21.5, hall=.16, room=.5, pan=-.22, time=.009, legato=.25, vel=6, ride=1.6,
                 eq=[('hp', 90), ('pk', 220, -2, .9), ('pk', 2600, 4, .7)], gain=[(1, 0), (5, -1), (13, -2), (17, -1), (21, 0), (29, 0)])
    keys = s.part('keys', 'Keys/Soft Suitcase', level=-25, hall=.22, room=.25, pan=.2, time=.012, legato=.1, vel=6, drive=3,
                  eq=[('hp', 130), ('pk', 1800, 5, .6)], gain=[(1, -4), (5, -1), (13, 0), (21, 0), (29, -3)])
    pad = s.part('pad', 'Jacky Ligon/Pads/Now And Then', level=-29, hall=.45, legato=.4, time=.03,
                 eq=[('hp', 170), ('pk', 330, -2, .8), ('hs', 4000, 2)], bright=[(1, 1200), (12, 1800), (18, 3600), (21, 2600), (28, 3200), (32, 1300)],
                 gain=[(1, -4), (5, -3), (13, 0), (20, 1), (28, 0), (32, -4)])
    bass = s.part('bass', 'John Valentine/Guitars/Nylon Acoustic Guitar', level=-24, room=.25, time=.008, legato=.1, vel=4, drive=3, ride=2.5,
                  eq=[('hp', 65), ('pk', 100, 2, .8), ('pk', 800, 4, .7), ('lp', 2200)])
    for bar, d, v, b in HARM:
        tones = [b] + v.split(); tones.append(tones[2][:-1] + str(int(tones[2][-1]) + 1))
        pat = [0, 2, 1, 3, 2, 4, 1, 3] if int(bar) % 2 else [0, 1, 2, 4, 3, 2, 1, 2]
        arp(gtr, bar, d, tones, pat, .5, 66, shape=6, ring=1.6)
        pad.chords([(bar, d, v)], 62)
        bass.add(int(bar), bar % 1 * 4, 1.4 if d == 2 else 1.9, b, 78)
        if d == 4:
            fifth = {'F2': 'C3', 'D3': 'A2', 'Bb2': 'F2', 'C3': 'G2', 'A2': 'E3', 'G2': 'D3', 'F3': 'C3'}[b]
            bass.add(bar, 2.5, .5, fifth, 58); bass.add(bar, 3, .9, b, 66)
        sync = [(0, 1.3, 60), (1.5, .5, 48), (2.5, 1.2, 56)] if d == 4 else [(0, 1.2, 60), (1.5, .4, 46)]
        if bar >= 3:
            for at, l, vel in sync:
                for i, n in enumerate(v.split()):
                    keys.add(int(bar), bar % 1 * 4 + at + .012 * i, l, n, vel)

    flute = s.part('flute', 'Winds/Flute 1', level=-20.5, hall=.3, room=.25, echo=.06, pan=.05, vib=15, vibrate=5.3, scoop=18, swell=3, time=.014, legato=.04, vel=4,
                   eq=[('hp', 200), ('pk', 2500, 2, .8)])
    breath = s.part('breath', 'Dan Maurer/Winds/Andes Pipes', level=-34, hall=.35, pan=0., vib=9, scoop=25, swell=3, time=.014, legato=.04, eq=[('hp', 380)], vel=3)
    for p in (flute, breath):
        p.line(5, THEME, 78); p.line(21, LAST, 84)
        p.line(18, 'r:2 Db5:1 Bb4:1 | C5:2 A4:1.6 r:.4', 60)
        p.line(31, 'r:2 D5:1 F5:1 | G5:2 E5:1.6 r:.4', 58)

    cello = s.part('cello', 'John Valentine/Strings/String Cello', level=-21.5, hall=.35, room=.15, pan=.25, vib=22, vibrate=5., scoop=24, swell=4, time=.015, legato=.06, vel=3, ride=2.5,
                   eq=[('hp', 130), ('pk', 330, -2, 1), ('pk', 1000, 2, .8), ('lp', 6000)],
                   gain=[(1, -3), (12, 0), (20.9, 0), (21, -3), (28, -2), (32, -4)])
    cello.line(13, 'D4:3! C4:1 | C4:3 A3:1 | Bb3:3! G3:1 | A3:2 F#3:2 | G3:1 Bb3:1 D4:2 | Db4:3! Bb3:1 | C4:2 A3:2 | G3:3.5 r:.5', 82, 8)
    cello.line(21, 'A3:4 | F3:2 A3:2 | C4:3 G3:1 | A3:2 C4:2 | Bb3:2 D4:2 | F4:2 E4:1 D4:1 | D4:2 Db4:2 | C4:3.5 r:.5', 72, 6)
    cello.line(1, 'r:2 C4:2 | D4:3 r:1', 56)

    mar = s.part('marimba', 'Altenberg/Percussion/Tuned Wood', level=-29, hall=.35, echo=.18, pan=.42, time=.008, vel=6, edits={'+a_pitch': -.45}, rings=.3,
                 eq=[('hp', 250), ('pk', 900, 2, .8), ('lp', 6000)], gain=[(1, -4), (5, -8), (13, -1), (20, 0), (21, 0), (29, -2)])
    for bar, d, v, b in HARM:
        if bar < 5 or bar >= 13:
            t = [n[:-1] + str(int(n[-1]) + 1) for n in v.split()]
            arp(mar, bar, d, t, [None, 0, None, 1, 2, None, 1, None], .5, 58)

    hand = s.part('hand', 'Slowboat/Percussion/Djembeish 2', unpitched=True, level=-29, room=.5, hall=.08, pan=-.1, time=.007, vel=5, eq=[('hp', 90), ('pk', 400, 3, .8), ('hs', 4000, -5)],
                  gain=[(1, -50), (2.9, -40), (3, -5), (5, -1), (12, 0), (13, -5), (17, -1), (21, 0), (28, 0), (30, -6), (31.9, -14), (32, -40)])
    shaker = s.part('shaker', 'Slowboat/Drums/Shakers', unpitched=True, level=-38, room=.4, pan=.3, time=.008, vel=7, eq=[('hp', 2500), ('pk', 9000, -6, .7), ('lp', 9000)],
                    gain=[(1, -20), (4.9, -14), (5, 0), (13, -4), (21, 0), (28.9, -2), (30, -10), (32, -20)])
    for b in range(32):
        for at, p, v in [(0, 'C3', 62), (1.5, 'F3', 40), (2, 'F3', 56), (3, 'C3', 48), (3.5, 'F3', 44)] + ([(3.75, 'C4', 34)] if b % 4 == 3 else []):
            hand.add(b + 1, at, .3, p, v)
        for i in range(8):
            shaker.add(b + 1, i * .5 + (.03 if i % 2 else 0), .2, 'D3', 62 if i % 4 == 2 else 40 + 8 * (i % 2 == 0))
    bell = s.part('bell', 'Plucks/Magic Music Box', level=-32, transpose=-12, hall=.5, echo=.35, pan=-.4, time=.02, vel=7, eq=[('hp', 400), ('lp', 6500)], rings=1)
    for bar, beat, p in [(1, 2, 'C6'), (2, 3, 'A5'), (4, 1, 'G5'), (4, 2, 'D6'), (13, 2, 'F5'), (14, 3, 'G5'), (16, 1, 'C6'), (19, 3, 'F5'), (20, 2, 'G5'), (28, 1, 'G5'), (28, 2, 'C6'), (29, 1, 'A5'), (30, 2.5, 'F5'), (31, 1, 'D6')]:
        bell.add(bar, beat, 1, p, 60)
    return s


MIX = dict(hall_s=2.6, dark=.5, echo_s=60 / 84 * 1.5, echo_fb=.35, arc=[(1, .5), (5, 0), (12, 0), (13, -1), (20, 0), (21, .5), (28, .5), (30, 0)], master_eq=[('ls', 140, -1), ('pk', 320, -1.5, .7), ('pk', 2600, 1.5, .7), ('hs', 5500, 2.5)])
Q = 3.0
