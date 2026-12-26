"""combat: 'Closing Velocity'. D minor with a flat second, 116 bpm, 36 bars.

Skin drums and a low bowed ostinato in 3+3+4+2+4 sixteenths. 1-4 pulse,
5-12 motif in cello and horn, 13-20 it climbs in violin and horn to an A7(b9)
peak, 21-24 the floor drops away, 25-32 full statement at double speed,
33-36 dominant pedal that falls back into the pulse.
"""
from studio import Song

HARM = [  # bar, beats, upper voices, ostinato root, neighbour, fifth
    (1, 16, 'A3 D4', 'D3', 'Eb3', 'A3'),
    (5, 8, 'A3 D4 F4', 'D3', 'Eb3', 'A3'), (7, 4, 'Bb3 D4 F4', 'D3', 'F3', 'Bb3'), (8, 4, 'Bb3 D4 G4', 'D3', 'F3', 'Bb3'),
    (9, 8, 'A3 C4 F4', 'D3', 'E3', 'A3'), (11, 4, 'G3 Bb3 Eb4', 'G3', 'F3', 'Bb3'), (12, 4, 'A3 D4 E4', 'A3', 'G3', 'E3'),
    (13, 8, 'Bb3 D4 G4', 'G3', 'A3', 'D4'), (15, 8, 'Bb3 Eb4 G4', 'Eb3', 'F3', 'Bb3'), (17, 8, 'C4 Eb4 G4', 'C3', 'D3', 'G3'),
    (19, 4, 'C#4 E4 G4', 'A3', 'G3', 'E3'), (20, 4, 'C#4 E4 A4', 'A3', 'Bb3', 'E3'),
    (21, 4, 'A3 E4', 'D3', 'Eb3', 'A3'), (22, 4, 'Bb3 E4', 'D3', 'Eb3', 'A3'), (23, 4, 'Bb3 D4', 'D3', 'Eb3', 'Bb3'), (24, 4, 'A3 C#4', 'D3', 'Eb3', 'A3'),
    (25, 4, 'A3 D4 F4', 'D3', 'F3', 'A3'), (26, 4, 'Bb3 D4 F4', 'Bb2', 'D3', 'F3'), (27, 4, 'A3 C4 F4', 'F3', 'G3', 'C4'), (28, 4, 'G3 C4 E4', 'C3', 'E3', 'G3'),
    (29, 4, 'A3 D4 F4', 'D3', 'F3', 'A3'), (30, 4, 'Bb3 D4 F4', 'Bb2', 'D3', 'F3'), (31, 4, 'Bb3 D4 G4', 'G3', 'A3', 'D4'), (32, 2, 'C#4 F4 G4', 'A3', 'G3', 'E3'), (32.5, 2, 'C#4 E4 G4', 'A3', 'G3', 'E3'),
    (33, 4, 'A3 D4 F4', 'A3', 'G3', 'D3'), (34, 4, 'Bb3 D4 F4', 'A3', 'G3', 'D3'), (35, 4, 'Bb3 D4 G4', 'A3', 'G3', 'D3'), (36, 4, 'A3 D4 E4', 'A3', 'G3', 'E3')]

SLOW = 'D4:2! A4:6 | C5:4! Bb4:3.7 r:.3 | F4:2! C5:6 | Eb5:4! D5:3.6 r:.4'
RISE = 'G4:2! D5:6 | F5:4! Eb5:4 | C5:2! G5:6 | Bb5:4! A5:3.5 r:.5'
FAST = ('D4:1! A4:3 | C5:2! Bb4:2 | F4:1! C5:3 | E5:2! D5:1.7 r:.3 | '
        'A4:1! D5:3 | F5:2! D5:2 | Bb4:1! D5:1 G5:2 | F5:2! E5:1 C#5:.8 r:.2')
CELL = [0, 3, 6, 10, 12]                     # accents in sixteenths


def build():
    s = Song('combat', 116, 36)
    ost = s.part('ostinato', 'John Valentine/Strings/String Cello', level=-21.5, room=.45, hall=.06, pan=-.12, time=.006, legato=0, vel=5, ride=1.7, drive=2,
                 edits={'a_env1_attack': -7.5, 'a_env1_release': -5, 'fx_bypass': 1}, bite=.14,
                 eq=[('hp', 100), ('pk', 260, -2, .9), ('pk', 1100, 3, .7), ('lp', 7500)],
                 gain=[(1, -3), (4, -1), (5, -1), (13, 0), (20, 1), (20.95, 1), (21.05, -40), (23, -14), (24.5, -5), (25, 0), (32, 1), (33, -1), (36, -3)])
    pluck = s.part('pluck', 'LinnStrument MPE/Plucks/Guzhengish', level=-24.5, bite=.21, room=.3, hall=.08, echo=.05, pan=.3, time=.006, legato=0, vel=6, drive=2,
                   eq=[('hp', 130), ('pk', 1800, 3, .7), ('lp', 7000)],
                   gain=[(1, -5), (5, -5), (12, -2), (13, 0), (20.9, 1), (21, -9), (24, -5), (25, 0), (33, -2), (36.9, -5)])
    for bar, d, v, root, nb, fifth in HARM:
        for b in range(int(bar), int(bar) + max(1, d // 4)):
            if bar % 1:
                continue
            pat = {0: root, 3: root, 6: fifth, 8: root, 10: nb, 12: root, 14: fifth if b % 2 else nb}
            for i, p in pat.items():
                acc = i in CELL
                if not 21 <= b < 23:
                    ost.add(b, i / 4, .42 if acc else .22, p, 92 if acc else 64)
            up = v.split(); hi = [n[:-1] + str(int(n[-1]) + 1) for n in up]
            for i in range(16):
                if 21 <= b < 25 and i not in CELL:
                    continue
                if 1 <= b < 5 and i % 2:
                    continue
                n = (up + hi)[[0, 1, 2, 1, 3, 1, 2, 1, 0, 1, 3, 2, 4, 2, 1, 2][i] % (len(up) + len(hi))]
                pluck.add(b, i / 4, .3, n, 80 if i in CELL else 52)

    bass = s.part('bass', 'John Valentine/Plucks/Harpie', level=-25, room=.2, time=.006, vel=4, drive=6, ride=2.5,
                  eq=[('hp', 80), ('pk', 180, 2, .8), ('pk', 700, 5, .7), ('lp', 2800)], gain=[(1, -4), (5, -1), (13, 0), (20.95, 0), (21, -5), (25, 1), (33, -1), (36.9, -4)])
    for bar, d, v, root, nb, fifth in HARM:
        low = {'D3': 'D2', 'G3': 'G2', 'Eb3': 'Eb2', 'C3': 'C2', 'A3': 'A2', 'Bb2': 'Bb1', 'F3': 'F2'}[root]
        for b in range(int(bar), int(bar) + max(1, d // 4)):
            if bar % 1:
                continue
            for i, l, ve in ([(0, 1.4, 88), (6, .9, 74), (10, .45, 66), (12, .9, 78)] if not 21 <= b < 25 else [(0, 3, 84)]):
                bass.add(b, i / 4, l, low if not (i == 10 and b % 4 == 3) else low[:-1] + str(int(low[-1]) + 1), ve)

    pad = s.part('strings', 'Rozzer/Pads/Symphonic Strings', level=-27.5, hall=.35, legato=.08, time=.015, width=.9,
                 eq=[('hp', 190), ('pk', 420, -3, .8), ('hs', 3200, 2)], bright=[(1, 1500), (5, 2200), (12, 3500), (20, 8000), (21, 1800), (24, 3000), (25, 7000), (32, 8000), (36, 2000)],
                 gain=[(1, -9), (5, -4), (12, -1), (13, 0), (20, 2), (21, -4), (24, 0), (25, 0), (32, 1), (33, -2), (36, -7)])
    for bar, d, v, *_ in HARM:
        pad.chords([(bar, d, v)], 78)
    trem = s.part('tremolo', 'Slowboat/Strings/Tremolo Viola Section 1', level=-30.5, hall=.3, pan=.2, transpose=-12, legato=.1,
                  eq=[('hp', 300), ('pk', 3000, -3, .7), ('lp', 6500)],
                  gain=[(1, -8), (4, -14), (5, -40), (11, -40), (12.9, -6), (13, -3), (20, 1), (21, -4), (24.9, 1), (25, -10), (31, -8), (33, -1), (35, 1), (36.9, -4)])
    trem.chords([(1, 16, 'D5 A5'), (12, 4, 'D5 E5'), (13, 8, 'D5 G5'), (15, 8, 'Eb5 G5'), (17, 8, 'Eb5 G5'), (19, 8, 'E5 G5'), (21, 8, 'D5 A5'), (23, 4, 'D5 Bb5'), (24, 4, 'C#5 A5'),
                 (25, 4, 'D5 A5'), (26, 4, 'D5 F5'), (27, 4, 'C5 F5'), (28, 4, 'C5 G5'), (29, 4, 'D5 F5'), (30, 4, 'D5 F5'), (31, 4, 'D5 G5'), (32, 4, 'C#5 G5'),
                 (33, 4, 'D5 F5'), (34, 4, 'D5 F5'), (35, 4, 'D5 G5'), (36, 4, 'D5 E5')], 74)

    horn = s.part('horn', 'John Valentine/Brass/French Horn', level=-20.5, hall=.3, room=.15, pan=-.25, transpose=-12, vib=4, swell=3, time=.01, legato=.04, vel=3, drive=3,
                  edits={'+a_pitch': -.04}, eq=[('hp', 130), ('pk', 1500, 5, .7)])
    cello = s.part('cello', 'John Valentine/Strings/String Cello', level=-21.3, hall=.25, room=.2, pan=.15, vib=24, vibrate=5.6, scoop=20, swell=3, time=.01, legato=.05, vel=3, ride=2.5,
                   eq=[('hp', 130), ('pk', 330, -2, 1), ('pk', 1200, 2, .8), ('lp', 7000)])
    violin = s.part('violin', 'John Valentine/Strings/Solo Violin', level=-20.5, hall=.32, room=.15, pan=.2, vib=28, vibrate=5.8, scoop=20, swell=3, time=.01, legato=.05, vel=3, ride=2.5,
                    eq=[('hp', 380), ('pk', 1300, -2, 1), ('pk', 3200, -3, .8), ('lp', 8000)])
    cello.line(5, SLOW, 86); horn.line(9, SLOW[SLOW.index('F4'):], 84)
    violin.line(13, RISE, 90, 10); horn.line(13, RISE.replace('C5:2! G5:6 | Bb5:4! A5:3.5', 'C5:2! G4:6 | Bb4:4! A4:3.5'), 88, 10)
    cello.line(21, 'r:2 A3:2 | Bb3:3 A3:1 | D4:2 F4:2 | E4:2 C#4:1.7 r:.3', 70)
    violin.line(25, FAST.replace('4:', '5:', 1).replace('A4:3', 'A5:3', 1), 92, 8)
    horn.line(25, FAST, 92, 8)
    cello.line(33, 'D4:1! A4:3 | Bb4:2 A4:1.8 r:.2 | G4:2 F4:2 | E4:3.5 r:.5', 80, 6)

    # percussion, all struck models
    low = s.part('low', 'John Valentine/Percussion/Taiko Drum', unpitched=True, bite=.23, level=-23.5, room=.45, hall=.15, time=.005, vel=4, drive=3,
                 eq=[('hp', 80), ('pk', 180, 2, .8), ('pk', 600, 4, .8), ('lp', 5000)],
                 gain=[(1, -3), (5, -1), (13, 0), (21, 1), (25, 1), (33, -1), (36.9, -3)])
    skin = s.part('skin', 'Slowboat/Percussion/Djembeish 1', unpitched=True, level=-22, room=.5, hall=.05, pan=-.3, time=.005, vel=6, drive=3,
                  eq=[('hp', 100), ('pk', 380, 3, .8), ('pk', 2500, 5, .8), ('hs', 7000, -4)],
                  gain=[(1, -6), (4, -2), (5, -1), (13, 0), (20.95, 1), (21, -30), (23, -14), (24.9, 0), (25, 0), (33, -2), (36.9, -6)])
    memb = s.part('membrane', 'Jacky Ligon/Percussion/Membranophone 1', unpitched=True, level=-25, room=.5, hall=.1, pan=.35, time=.006, vel=6, drive=3,
                  eq=[('hp', 80), ('pk', 700, 3, .8)], gain=[(1, -9), (5, -3), (12, 0), (13, 0), (21, -6), (25, 0), (32, 1), (36.9, -9)])
    wood = s.part('wood', 'Altenberg/Percussion/Tuned Wood', unpitched=True, level=-29, room=.5, hall=.12, echo=.15, pan=.5, time=.004, vel=7, edits={'+a_pitch': -.45},
                  eq=[('hp', 350), ('lp', 6500)], gain=[(1, 0), (5, -4), (13, 0), (21, 1), (25, -1), (36.9, 0)])
    shaker = s.part('shaker', 'Slowboat/Drums/Shakers', unpitched=True, level=-35, room=.35, pan=-.45, time=.005, vel=7,
                    eq=[('hp', 2200), ('pk', 9000, -7, .7), ('lp', 9000)], gain=[(1, -30), (4.9, -12), (5, -3), (13, 0), (20.9, 0), (21, -40), (24.9, -20), (25, 0), (33, -4), (36.9, -25)])
    metal = s.part('metal', 'Jacky Ligon/Percussion/Metal Things', unpitched=True, level=-31, hall=.6, time=.008, vel=5, eq=[('hp', 180), ('pk', 3500, -4, .7), ('lp', 6000)])
    boom = s.part('boom', 'John Valentine/Percussion/Orchestral Bass Drum', unpitched=True, level=-26, room=.3, hall=.45, time=.004, vel=3, drive=2,
                  eq=[('hp', 60), ('pk', 95, -3, .8), ('pk', 240, 4, .8), ('lp', 2500)])
    cym = s.part('cymbal', 'John Valentine/Percussion/Cymbal Tap', unpitched=True, level=-33, hall=.4, eq=[('hp', 600), ('pk', 3500, -4, .7), ('lp', 7500)],
                 gain=[(1, -45), (3.6, -45), (4.95, -6), (5.1, -14), (6.5, -45), (11.6, -45), (12.97, 0), (13.15, -10), (15, -45), (18.6, -45), (20.9, 1), (21.05, -14), (22.5, -45), (23.6, -45), (24.97, 2), (25.15, -8), (27.5, -45), (31.5, -45), (32.95, -3), (33.2, -14), (35, -45)])
    for b in range(1, 37):
        drop, full = 21 <= b < 25, 25 <= b < 33
        for i, v in ([(0, 100), (3, 58), (6, 84), (10, 66), (12, 88)] if not drop else [(0, 92), (1, 60)] if b < 24 else [(0, 80), (4, 84), (8, 90), (10, 80), (12, 98), (13, 84), (14, 92), (15, 100)]):
            low.add(b, i / 4, .4, 'G2' if i in (3, 10) else 'C2', v)
        if full or b in (12, 20, 32):
            low.add(b, 3.5, .3, 'C3', 80); low.add(b, 3.75, .3, 'G2', 88)
        for i in range(16):
            v = {0: 78, 3: 82, 6: 76, 10: 86, 12: 80}.get(i, 34 + 10 * (i % 2 == 0))
            if b < 5 and i % 2 and i not in CELL:
                continue
            skin.add(b, i / 4, .2, 'D3' if i in (0, 6, 12) else 'A3' if i in (3, 10) else 'F3', v)
        for i, p, v in [(2, 'D4', 60), (5, 'A3', 54), (8, 'D4', 78), (11, 'A3', 58), (14, 'F4', 66), (15, 'D4', 60)]:
            if not (b < 5 and i in (5, 11, 15)) and not (drop and i != 8):
                memb.add(b, i / 4, .3, p, v)
        for i, p in ([(0, 'D5'), (6, 'A4'), (12, 'D5')] if b % 2 else [(3, 'A4'), (10, 'D5'), (14, 'F5')]):
            wood.add(b, i / 4, .2, p, 66)
        for i in range(0, 16, 2 if b < 13 or b > 32 else 1):
            shaker.add(b, i / 4, .1, 'D3', 72 if i % 4 == 0 else 58 if i % 2 == 0 else 40)
    for b, p, v in [(1, 'D3', 70), (5, 'D3', 84), (13, 'G2', 88), (21, 'D3', 90), (23, 'Bb2', 70), (25, 'D3', 92), (29, 'D3', 78), (33, 'A2', 76)]:
        metal.add(b, 0, 2, p, v)
    for b in (5, 9, 13, 17, 21, 25, 27, 29, 31, 33):
        boom.add(b, 0, 1, 'C3', 86 if b in (13, 21, 25) else 72)
    for b in list(range(3, 6)) + [11, 12, 13, 14, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 31, 32, 33, 34]:
        for k in (0, 1, 2, 3):
            cym.add(b, k, 1, 'D3', 80)
    return s


MIX = dict(hall_s=2.4, dark=.5, echo_s=60 / 116 * .75, echo_fb=.35, hall_level=.9, arc=[(1, .5), (5, -.5), (13, -.5), (20, 1), (21, 0), (25, 1.5), (32.8, 1.5), (34, 0)], master_eq=[('ls', 130, -2.5), ('pk', 320, -1.5, .7), ('pk', 1800, 1, .7), ('hs', 5500, 1)])
MASTER = dict(thresh=-18, ratio=2.2)
Q = 3.0
