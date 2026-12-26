"""title: 'First Light'. D dorian / D major, 68 bpm, 28 bars.

The Orbix motif: a rising fifth, then a suspension that falls by a second
(D A | C B). It climbs in sequence: D A C-B, F C E-D, G D F-E.
1-4 intro, 5-12 theme (flute), 13-20 theme reharmonised with horn, violin
and choir up to D major, 21-24 afterglow over a D pedal, 25-28 dissolve.
"""
from studio import Song, arp

THEME = ('D4:1 A4:3 | C5:2 B4:2 | F4:1 C5:3 | E5:2 D5:2 | '
         'G4:1 D5:3 | F5:2 E5:2 | D5:1 C5:1 A4:2 | D5:2 C#5:1.7 r:.3')
CLIMB = ('D5:1! A5:3 | C6:2! B5:2 | F5:1 C6:3 | E6:2! D6:2 | '
         'G5:1 D6:3 | F6:2! E6:2 | D6:1 E6:1 F#6:2 | A6:3.5 r:.5')

HARM = [  # bar, beats, pad voicing, bass
    (1, 4, 'F3 A3 C4 E4', 'D3'), (2, 4, 'G3 B3 D4 E4', 'D3'), (3, 4, 'F3 A3 D4 E4', 'D3'),
    (4, 2, 'F3 A3 D4', 'Bb2'), (4.5, 2, 'G3 C4 D4 E4', 'C3'),
    (5, 4, 'A3 D4 F4', 'D3'), (6, 2, 'G3 C4 D4', 'G2'), (6.5, 2, 'G3 B3 D4', 'B2'),
    (7, 4, 'A3 C4 F4', 'F3'), (8, 4, 'F3 A3 D4', 'Bb2'), (9, 4, 'Bb3 D4 F4', 'G2'),
    (10, 2, 'G3 C4 F4', 'C3'), (10.5, 2, 'G3 C4 E4', 'C3'), (11, 2, 'F3 A3 D4', 'F3'), (11.5, 2, 'E3 A3 C4', 'A2'),
    (12, 2, 'E3 A3 D4', 'A2'), (12.5, 2, 'E3 G3 C#4', 'A2'),
    (13, 4, 'F3 A3 D4 F4', 'Bb2'), (14, 2, 'E3 G3 C4 E4', 'C3'), (14.5, 2, 'E3 G3 B3 E4', 'C3'), (15, 4, 'F3 A3 C4 F4', 'D3'),
    (16, 4, 'E3 G3 Bb3 D4', 'Bb2'), (17, 4, 'G3 Bb3 D4 G4', 'Eb3'), (18, 2, 'G3 C#4 F4', 'A2'), (18.5, 2, 'G3 C#4 E4', 'A2'),
    (19, 4, 'F#3 A3 D4 F#4', 'D3'), (20, 4, 'F#3 A3 D4 E4', 'D3'),
    (21, 4, 'F3 Bb3 D4 F4', 'D3'), (22, 4, 'G3 Bb3 D4 E4', 'D3'), (23, 4, 'A3 D4 E4 F#4', 'D3'), (24, 4, 'G3 A3 C4 E4', 'D3'),
    (25, 4, 'F3 A3 C4 D4', 'Bb2'), (26, 4, 'F3 A3 C4', 'A2'), (27, 4, 'G3 Bb3 D4 F4', 'G2'), (28, 4, 'G3 A3 D4 E4', 'A2')]


def build():
    s = Song('title', 68, 28, rubato=.12)
    pad = s.part('pad', 'Jacky Ligon/Pads/Now And Then', level=-25, hall=.35, width=1.1, legato=.35, time=.02,
                 eq=[('hp', 150), ('pk', 330, -2.5, .8), ('hs', 5000, 3)],
                 bright=[(1, 1500), (5, 1300), (12, 2600), (19, 7000), (21, 4000), (25, 1700)],
                 gain=[(1, 0), (4, 0), (5, -3), (12, -1), (13, 0), (20, 0), (22, -1), (26, -1)])
    strings = s.part('strings', 'Rozzer/Pads/Symphonic Strings', level=-25.5, hall=.4, width=1., legato=.25, time=.03,
                     eq=[('hp', 170), ('pk', 420, -3, .8), ('hs', 3200, 2)],
                     gain=[(8.9, -30), (9, -14), (12.8, -5), (13.2, -1), (17, 0), (19, 1.5), (20.8, 0), (22, -9), (24, -20), (25, -30)])
    bass = s.part('bass', 'John Valentine/Strings/String Cello', level=-25, hall=.22, swell=3, time=.02, legato=.12,
                  eq=[('hp', 70), ('pk', 180, -2, .8), ('pk', 700, 3, .7), ('lp', 3200)], drive=1, vel=4,
                  gain=[(1, -5), (4, -4), (5, -2), (12, 0), (19, 1), (21, -2), (25, -3)])
    for bar, d, v, b in HARM:
        pad.chords([(bar, d, v)], 66)
        if 9 <= bar < 25:
            strings.chords([(bar, d, ' '.join(v.split()[-3:]))], 78)
    # bass notes held through repeated roots
    prev = None; runs = []
    for bar, d, v, b in HARM:
        if b == prev and bar not in (5, 13, 21):
            runs[-1][1] += d
        else:
            runs.append([bar, d, b])
        prev = b
    for bar, d, b in runs:
        while d > 8.5:
            bass.add(int(bar), (bar % 1) * 4, 8, b, 74); bar += 2; d -= 8
        bass.add(int(bar), (bar % 1) * 4, d, b, 74)

    choir = s.part('choir', 'John Valentine/Voices/Voice Soprano 2', level=-26.5, hall=.6, width=1., legato=.25, time=.03, swell=4,
                   eq=[('hp', 220), ('pk', 1100, 4, .8), ('hs', 2400, 6)],
                   gain=[(1, -8), (4, -9), (11, -7), (13, -1), (19, 1), (22, -1), (25, -5), (28, -7)])
    for bar, d, v in [(1, 8, 'A4'), (3, 4, 'A4'), (4, 4, 'D5'), (12, 2, 'D5'), (12.5, 2, 'C#5 E4'),
                      (13, 4, 'F4 D5'), (14, 4, 'G4 E5'), (15, 4, 'A4 F5'), (16, 4, 'Bb4 D5'), (17, 4, 'Bb4 G5'), (18, 2, 'A4 F5'), (18.5, 2, 'A4 E5'),
                      (19, 4, 'A4 F#5'), (20, 4, 'D5 A5'), (21, 4, 'D5 F5'), (22, 2, 'D5 A5'), (22.5, 2, 'D5 G5'), (23, 4, 'A4 E5'), (24, 4, 'G4 E5'),
                      (25, 4, 'A4 D5'), (26, 4, 'A4 C5'), (27, 4, 'D5 F5'), (28, 4, 'A4 D5')]:
        choir.chords([(bar, d, v)], 74)

    flute = s.part('flute', 'Winds/Flute 1', level=-20.5, hall=.42, echo=.12, pan=-.12, vib=16, scoop=22, swell=4, time=.014, legato=.05,
                   eq=[('hp', 200), ('pk', 2500, 2.5, .8)], vel=3)
    breath = s.part('breath', 'Dan Maurer/Winds/Andes Pipes', level=-32, hall=.5, pan=-.2, vib=9, scoop=30, swell=3, time=.014, legato=.05,
                    eq=[('hp', 350), ('hs', 3000, 3)], vel=3)
    for p in (flute, breath):
        p.line(5, THEME, 78)
        p.line(27, 'r:1 D4:1 A4:2 | G4:2 E4:1.6 r:.4', 60)

    violin = s.part('violin', 'John Valentine/Strings/Solo Violin', level=-21, hall=.5, echo=.08, pan=.16, vib=26, scoop=25, swell=4, time=.014,
                    legato=.07, eq=[('hp', 420), ('pk', 1300, -2, 1), ('pk', 3200, -3, .8), ('lp', 8500)], vel=3)
    violin.line(13, CLIMB, 84, 12)
    violin.line(21, 'r:4 | A5:2 G5:2 | F#5:3.4 r:.6', 62)
    horn = s.part('horn', 'John Valentine/Brass/French Horn', level=-22.5, hall=.5, pan=-.25, transpose=-12, swell=5, time=.016, legato=.05, vib=4,
                  edits={'+a_pitch': -.04}, eq=[('hp', 130), ('pk', 1600, 4, .7)], drive=1, vel=3)
    horn.line(13, 'D4:1! A4:3 | C5:2! B4:2 | F4:1 C5:3 | E5:2! D5:2 | G4:1 D5:3 | F5:2! E5:2 | D5:1 E5:1 F#5:2 | A4:3.5 r:.5', 88, 14)

    cello = s.part('cello', 'John Valentine/Strings/String Cello', level=-22.5, hall=.4, pan=.28, vib=22, scoop=28, swell=5, time=.016, legato=.06,
                   eq=[('hp', 150), ('pk', 900, 2, .8), ('lp', 6500)], vel=3)
    cello.line(3, 'r:2 F3:2 | F3:1 A3:1 G3:1.7 r:.3', 62)
    cello.line(9, 'r:1 Bb3:1 D4:2 | G3:4 | F3:1 A3:1 C4:2 | D4:2 E4:1.7 r:.3', 70)
    cello.line(25, 'D4:3 C4:1 | A3:3 C4:1 | Bb3:2 G3:1 F3:1 | E3:3.5 r:.5', 74)

    piano = s.part('piano', 'John Valentine/Keys/Grand Piano', level=-25, hall=.5, echo=.22, pan=.1, time=.016,
                   eq=[('hp', 180), ('hs', 2500, 4)], vel=5, legato=.6)
    piano.line(1, 'D4:1 A4:3 | r:4 | r:2 E5:1 F5:1 | A5:3 r:1', 58)
    piano.line(20, 'r:2 F#5:1 E5:1', 56)
    piano.line(21, 'Bb4:1 F5:3 | A5:2 G5:2 | D5:1 A5:3 | C6:2 B5:2 | F5:1 D5:3 | E5:2 C5:2 | r:4 | r:2 D5:1 E5:1', 66)
    for bar, v in [(21, 'D3 Bb3'), (22, 'D3 G3'), (23, 'D3 A3'), (24, 'D3 G3'), (25, 'Bb2 F3'), (26, 'A2 F3')]:
        piano.chords([(bar, 3.5, v)], 50, strum=.06)

    harp = s.part('harp', 'John Valentine/Plucks/Harpie', level=-25.5, hall=.34, echo=.1, pan=.32, time=.011, legato=.3,
                  eq=[('hp', 140), ('pk', 2200, 3, .8)], gain=[(1, -3), (5, -2), (12, 0), (19, 1), (21, -2), (26, -3)])
    up = [0, 1, 2, 3, 4, 3, 2, 1]
    for bar, d, v, b in HARM:
        top = v.split()[-3:]; tones = [b] + top + [top[0][:-1] + str(int(top[0][-1]) + 1)]
        if bar < 5 or bar >= 21:
            if bar >= 25 or bar < 3:
                arp(harp, bar, d, tones, [0, None, 2, None, 3, None, 1, None], .5, 50)
            else:
                arp(harp, bar, d, tones, [0, 1, 2, 3, None, 2, 4, None], .5, 54)
        elif bar < 13:
            arp(harp, bar, d, tones, up, .5, 60)
        else:
            hi = [b] + top + [t[:-1] + str(int(t[-1]) + 1) for t in top]
            arp(harp, bar, d, hi, [0, 1, 2, 3, 4, 5, 6, 5, 4, 5, 3, 4, 2, 3, 1, 2], .25, 60)

    bell = s.part('bell', 'Jacky Ligon/Mallets/Lithovibes', level=-31, hall=.7, echo=.4, pan=-.4, time=.02, vel=7,
                  eq=[('hp', 500), ('pk', 5200, -9, 1.2), ('lp', 6500)], rings=1)
    for bar, beat, p in [(2, 2, 'E5'), (4, 1, 'A5'), (6, 3, 'D6'), (8, 3, 'A5'), (10, 3.5, 'G5'), (13, 0, 'D6'), (15, 0, 'C6'), (17, 0, 'D6'),
                         (19, 0, 'F#6'), (19, 2, 'A5'), (20, 2, 'D6'), (22, 3, 'E6'), (24, 0, 'A5'), (25, 3, 'F5'), (27, 1.5, 'D6'), (28, 2, 'A5')]:
        bell.add(bar, beat, 1.5, p, 64)

    drum = s.part('drum', 'John Valentine/Percussion/Orchestral Bass Drum', unpitched=True, level=-29, hall=.6, room=.3, time=.012, vel=4,
                  eq=[('hp', 60), ('pk', 95, -3, .8), ('pk', 260, 3, .8), ('lp', 2500)])
    for bar, beat, v in [(13, 0, 84), (15, 0, 74), (16, 3, 50), (17, 0, 82), (18, 2, 58), (18, 3, 66), (18, 3.5, 74), (19, 0, 98), (21, 0, 54)]:
        drum.add(bar, beat, 1, 'D3', v)
    cym = s.part('cymbal', 'John Valentine/Percussion/Cymbal Tap', unpitched=True, level=-35, hall=.5, width=1.2,
                 eq=[('hp', 500), ('pk', 3500, -4, .7), ('lp', 7500)],
                 gain=[(11.8, -50), (12, -34), (13, 0), (13.15, -9), (14.5, -40), (17.4, -36), (18.95, 2), (19.2, -6), (21, -40), (21.2, -50)])
    for bar in (12, 12.5, 13, 13.5, 17.5, 18, 18.5, 19, 19.5, 20, 20.5):
        cym.add(int(bar), bar % 1 * 4, 2, 'D3', 80)
    return s


MIX = dict(hall_s=4.6, dark=.45, echo_s=60 / 68 * .75, echo_fb=.42, arc=[(1, 2), (4, 1.5), (6, 0), (13, 0), (19, 1), (21, 0), (24, .5), (25, 0), (27, -1.5), (28.9, -2)], master_eq=[('ls', 160, -1.5), ('pk', 300, -1.5, .7), ('pk', 2600, 1.5, .7), ('hs', 5500, 3)])
Q = 3.3
