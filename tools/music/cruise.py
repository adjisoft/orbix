"""cruise: 'Long Orbit'. D aeolian/dorian over slow pedals, 60 bpm, 32 bars.

The motif in augmentation, passed between a far flute and a solo cello, over
two-bar harmonies. Colour chords: Eb lydian (13-14) and F lydian (23-24).
The middle (17-20) empties to open fifths; the last eight bars gather tension
on E half-diminished and A suspended, which resolves across the loop point.
"""
from studio import Song, arp

HARM = [  # bar, beats, pad, bass
    (1, 8, 'F3 A3 C4 E4', 'D3'), (3, 8, 'G3 C4 E4', 'D3'), (5, 8, 'F3 A3 D4 E4', 'Bb2'), (7, 8, 'G3 C4 E4', 'F2'),
    (9, 8, 'Bb3 D4 F4', 'G2'), (11, 8, 'A3 D4 F4', 'F3'), (13, 8, 'G3 Bb3 D4 G4', 'Eb3'), (15, 4, 'G3 A3 D4 E4', 'A2'), (16, 4, 'G3 C4 E4', 'A2'),
    (17, 8, 'A3 D4', 'D3'), (19, 3, 'G3 D4', 'D3'), (19.75, 5, 'G3 B3 D4', 'D3'), (21, 8, 'G3 C4 E4', 'E3'), (23, 8, 'A3 E4 G4', 'F2'),
    (25, 8, 'F3 A3 D4', 'Bb2'), (27, 8, 'Bb3 D4 F4', 'G2'), (29, 8, 'G3 Bb3 D4', 'E3'), (31, 4, 'G3 A3 D4 E4', 'A2'), (32, 4, 'G3 A3 C4 E4', 'A2')]


def build():
    s = Song('cruise', 60, 32, rubato=.18)
    pad = s.part('pad', 'Jacky Ligon/Atmospheres/New Waves', level=-24.5, hall=.4, legato=.9, time=.05, ride=1.6,
                 eq=[('hp', 150), ('pk', 330, -2.5, .8), ('hs', 3500, 3)],
                 bright=[(1, 1500), (6, 2600), (10, 1400), (14, 4200), (17, 1100), (21, 2400), (24, 5000), (28, 2200), (31, 3600)],
                 gain=[(1, 0), (7, 0), (10, -9), (17, -12), (20, -9), (23, 0), (25, 1), (28, 0), (31, -4), (32.9, -1)])
    warm = s.part('warm', 'Jacky Ligon/Pads/Now And Then', level=-25, hall=.4, legato=.9, time=.05, ride=1.6,
                  eq=[('hp', 150), ('pk', 330, -2.5, .8), ('hs', 3500, 2)], bright=[(1, 1400), (13, 3200), (17, 1000), (21, 1800), (29, 3500), (32, 2200)],
                  gain=[(1, -8), (6, -9), (10, 0), (14, 1), (16, 0), (17, -5), (20, -4), (22, -9), (27, -7), (30, 0), (32.9, -5)])
    air = s.part('air', 'Jacky Ligon/Pads/Closer Still', level=-28, hall=.6, pan=.1, legato=1.2, time=.06, width=.8,
                 eq=[('hp', 320), ('pk', 1200, 2, .7), ('hs', 3000, 3)],
                 gain=[(1, -8), (5, 0), (9, -10), (13, 1), (16, -3), (17, -40), (20, -40), (21, -8), (24, 1), (28, -3), (30, 0), (32, -5)])
    bass = s.part('bass', 'John Valentine/Strings/String Cello', level=-26, hall=.3, swell=5, time=.03, legato=.3, ride=2.5,
                  eq=[('hp', 70), ('pk', 700, 3, .7), ('lp', 2600)], drive=1, vel=4,
                  gain=[(1, -1), (9, 0), (16, 0), (17, -7), (19, -7), (21, -2), (25, 0), (32, 0)])
    for bar, d, v, b in HARM:
        for p in (pad, warm):
            p.chords([(bar, d, v)], 66, strum=.05)
        air.chords([(bar, d, ' '.join(n[:-1] + str(int(n[-1]) + 1) for n in v.split()[-2:]))], 60)  # upper octave
        if bar == 19:
            bass.add(19, 0, 8, b, 72)
        elif bar % 1 == 0:
            bass.add(bar, 0, d, b, 72)

    flute = s.part('flute', 'Winds/Flute 1', level=-22.5, hall=.75, echo=.35, pan=-.18, vib=17, vibrate=4.6, scoop=35, swell=7, time=.03, legato=.06,
                   eq=[('hp', 220), ('pk', 2500, 2, .8)], vel=3)
    breath = s.part('breath', 'Dan Maurer/Winds/Andes Pipes', level=-32, hall=.8, pan=-.28, vib=10, scoop=40, swell=5, time=.03, legato=.06,
                    eq=[('hp', 380), ('hs', 3000, 3)], vel=3)
    for p in (flute, breath):
        p.line(3, 'D4:1.5! A4:6.5 | E5:3 D5:4.5 r:.5', 70)
        p.line(9, 'G4:1.5! D5:6.5 | C5:3 A4:4 r:1', 74)
        p.line(13, 'r:2 D5:2 G5:3 r:1', 66)
        p.line(25, 'F4:1.5! C5:6.5 | Bb4:3 A4:3 G4:1.5 r:.5', 76)
        p.line(31, 'r:1 D4:1 A4:5 r:1', 60)

    cello = s.part('cello', 'John Valentine/Strings/String Cello', level=-22.5, hall=.55, echo=.12, pan=.22, vib=22, vibrate=4.8, scoop=30, swell=7, time=.025,
                   legato=.08, ride=2.5, eq=[('hp', 130), ('pk', 330, -2, 1), ('pk', 1000, 2, .8), ('lp', 6500)], vel=3)
    cello.line(7, 'r:4 C4:2 G3:2', 58)
    cello.line(15, 'E4:3 D4:1 C4:3.5 r:.5', 66)
    cello.line(17, 'D3:1.5! A3:6 r:.5 | C4:3! B3:4.5 r:.5', 80, 10)
    cello.line(21, 'G3:1.5 E4:6.5 | C4:3 B3:4.5 r:.5', 80, 10)
    cello.line(29, 'G4:3 E4:1 D4:4 | E4:4 C4:3.5 r:.5', 74, 10)

    # a slow pulsar: one soft wooden tick and its echo, fading in and out of notice
    pulse = s.part('pulse', 'Altenberg/Percussion/Tuned Wood', level=-33, hall=.6, echo=.6, pan=-.35, time=.004, vel=3, edits={'+a_pitch': -.45},
                   eq=[('hp', 300), ('lp', 4500)], gain=[(1, -3), (8, 0), (13, -8), (17, 1), (20, 1), (25, -10), (32, -4)], rings=.3)
    for b in range(0, 128, 4):
        pulse.add(1, b + 1, .5, 'D5' if b % 32 != 24 else 'A4', 62)

    bell = s.part('bell', 'Jacky Ligon/Mallets/Lithovibes', level=-27, hall=.8, echo=.55, pan=.38, time=.04, vel=8,
                  eq=[('hp', 450), ('pk', 5200, -10, 1.2), ('lp', 4200)], rings=1)
    for bar, beat, p in [(1, 2, 'A5'), (2, 3, 'E5'), (4, 3.5, 'G5'), (6, 1, 'A5'), (7, 2.5, 'E6'), (8, 3, 'C6'), (11, 0, 'A5'), (12, 2.5, 'F5'),
                         (13, 0, 'Bb5'), (14, 1, 'D6'), (14, 3, 'A5'), (16, 2, 'G5'), (18, 3, 'E6'), (18, 3.5, 'A5'), (20, 2, 'D6'), (21, 1, 'E5'), (22, 0, 'B5'), (23, 2.5, 'E6'),
                         (24, 1, 'G5'), (24, 3, 'B5'), (26, 3, 'D6'), (27, 2, 'F5'), (28, 1.5, 'C6'), (30, 0, 'Bb5'), (30, 2, 'D6'), (31, 3, 'E6'), (32, 2, 'G5')]:
        bell.add(bar, beat, 1.5, p, 62)

    harp = s.part('harp', 'John Valentine/Plucks/Harpie', level=-27, hall=.5, echo=.3, pan=-.05, time=.02, legato=.5, vel=6,
                  eq=[('hp', 140), ('pk', 2200, 3, .8)], gain=[(1, -14), (5, -3), (9, 0), (15, 0), (16.9, -16), (20.9, -16), (21, -3), (25, 1), (31, 0), (32.9, -10)])
    for bar, d, v, b in HARM:
        if 5 <= bar < 17 or bar >= 21:
            t = [b] + v.split(); t.append(t[-2][:-1] + str(int(t[-2][-1]) + 1))
            arp(harp, bar, d, t, [0, 2, 1, 3, None, 2, 4, None] if bar % 4 == 1 else [0, None, 1, 2, 4, None, 3, None], 1 if bar < 25 else .5, 56, ring=2.5)

    piano = s.part('piano', 'John Valentine/Keys/Grand Piano', level=-26, hall=.7, echo=.45, pan=.05, time=.03, legato=1.2, vel=6,
                   eq=[('hp', 200), ('hs', 2500, 4)])
    piano.line(1, 'r:3 D5:1 | A5:4', 54)
    piano.line(8, 'r:2 C5:1 D5:1', 50)
    piano.line(12, 'r:1 D5:1 A5:2', 52)
    piano.line(18, 'r:2 E5:1 A5:1', 50)
    piano.line(20, 'r:1 G5:1 D5:2', 52)
    piano.line(28, 'r:2 F5:1 D5:1', 54)
    piano.line(30, 'r:3 G5:1', 50)

    trem = s.part('tremolo', 'Slowboat/Strings/Tremolo Viola Section 1', level=-34, hall=.7, width=.8, transpose=-12, legato=.5,
                  eq=[('hp', 300), ('pk', 3000, -4, .7), ('lp', 5000)],
                  gain=[(1, -14), (1.6, -40), (12.8, -40), (14, -3), (15.5, 0), (17, -30), (28.6, -40), (30, -4), (32, 1), (32.9, -5)])
    trem.chords([(13, 8, 'G4 Bb4'), (15, 8, 'A4 D5'), (29, 8, 'G4 Bb4'), (31, 8, 'A4 D5')], 66)

    sub = s.part('boom', 'John Valentine/Percussion/Orchestral Bass Drum', unpitched=True, level=-36, hall=.9, time=.01, eq=[('pk', 95, -3, .8), ('pk', 240, 3, .8), ('lp', 1400)])
    for bar in (13, 17, 25):
        sub.add(bar, 0, 1, 'D3', 60)
    return s


MIX = dict(hall_s=6.0, dark=.55, echo_s=1.5, echo_fb=.5, arc=[(1, 1.5), (3, 0), (17, 0), (24, 0), (30, 0), (32.9, -1.5)], hall_level=1.1, master_eq=[('ls', 160, -1.5), ('pk', 300, -1.5, .7), ('pk', 2600, 2, .7), ('hs', 5500, 3)])
Q = 3.3
