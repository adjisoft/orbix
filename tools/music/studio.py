"""Sequencer, circular mixer and mastering for the Orbix loops.

Every part is rendered by Surge XT with a tail, and the tail is wrapped onto
the start of the loop. From there on all linear processing (EQ, reverb, echo)
happens in the frequency domain over exactly one loop length, i.e. it is
circular: the loop has no beginning or end, so there is no seam to hide.
"""
import hashlib, os, re, subprocess
import numpy as np
from surge import SR, render

NAMES = {n: i for i, n in enumerate(['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'])}
NAMES.update({'Db': 1, 'Eb': 3, 'Gb': 6, 'Ab': 8, 'Bb': 10})
PRE, TAIL = 0.25, 11.0
BEND = {f'{x}_pbrange_{d}': 2 for x in 'ab' for d in ('up', 'dn')}   # patches differ (2, 4, 12)
VERSION = 2      # bump when _process changes


def pitch(s):
    m = re.fullmatch(r'([A-G][#b]?)(-?\d)', s)
    return NAMES[m[1]] + 12 * (int(m[2]) + 1)


def db(x):
    return 10 ** (np.asarray(x, float) / 20)


def smooth_size(n):
    """A nearby length with only small prime factors, so that FFTs over the
    whole loop are fast. The tempo absorbs the difference (< 0.13 %)."""
    def rough(k):
        for p in (2, 3, 5, 7, 11, 13):
            while k % p == 0:
                k //= p
        return k
    return min((k for k in range(n - n // 800, n + n // 800) if k % 4 == 0),
               key=lambda k: (rough(k) > 1, abs(k - n)))


# ---------------------------------------------------------------- EQ
_z = {}


def unit(w):
    if len(w) not in _z:
        _z.clear(); _z[len(w)] = np.exp(-1j * w)
    return _z[len(w)]


def biquad(w, kind, f, g=0.0, q=0.707):
    """Complex response of an RBJ biquad at angular frequencies w."""
    A = 10 ** (g / 40); w0 = 2 * np.pi * f / SR; c = np.cos(w0); al = np.sin(w0) / (2 * q)
    if kind == 'hp':
        b = [(1 + c) / 2, -(1 + c), (1 + c) / 2]; a = [1 + al, -2 * c, 1 - al]
    elif kind == 'lp':
        b = [(1 - c) / 2, 1 - c, (1 - c) / 2]; a = [1 + al, -2 * c, 1 - al]
    elif kind == 'pk':
        b = [1 + al * A, -2 * c, 1 - al * A]; a = [1 + al / A, -2 * c, 1 - al / A]
    else:
        s = 2 * np.sqrt(A) * al; k = 1 if kind == 'ls' else -1
        b = [A * ((A + 1) - k * (A - 1) * c + s), k * 2 * A * ((A - 1) - k * (A + 1) * c), A * ((A + 1) - k * (A - 1) * c - s)]
        a = [(A + 1) + k * (A - 1) * c + s, -k * 2 * ((A - 1) + k * (A + 1) * c), (A + 1) + k * (A - 1) * c - s]
    z = unit(w)
    return (b[0] + z * (b[1] + z * b[2])) / (a[0] + z * (a[1] + z * a[2]))


def eq(x, bands):
    n = x.shape[1]; w = 2 * np.pi * np.fft.rfftfreq(n)
    h = np.ones(len(w), complex)
    for b in bands:
        h *= biquad(w, *b)
    h = h.astype(np.complex64)
    return np.stack([np.fft.irfft(np.fft.rfft(c.astype(np.float32)) * h, n) for c in x]).astype(np.float64)


def loudness(x, gate=-20):
    """K-weighted loudness (LUFS) of the parts of x that are actually playing."""
    k = eq(x, [('hs', 1500, 4.0), ('hp', 38, 0, 0.5)])
    b = int(.4 * SR); n = x.shape[1] // b
    p = (k[:, :n * b] ** 2).reshape(2, n, b).mean(2).sum(0) + 1e-12
    p = p[p > p.max() * 10 ** (gate / 10)]
    return -0.691 + 10 * np.log10(p.mean())


# ---------------------------------------------------------------- space
def hall(n, seconds, dark=0.5, predelay=0.02, seed=1, lowcut=220):
    """Diffuse stereo hall: noise with frequency-dependent decay + early taps."""
    r = np.random.default_rng(seed); L = int(seconds * 1.15 * SR); t = np.arange(L) / SR
    f = np.fft.rfftfreq(L, 1 / SR); out = []
    for ch in range(2):
        spec = np.fft.rfft(r.standard_normal(L)); y = np.zeros(L)
        for fc in 88 * 2.0 ** np.arange(8):
            band = np.exp(-0.5 * (np.log2(np.maximum(f, 1) / fc) / 0.42) ** 2)
            rt = seconds * (0.75 if fc < 150 else 1.0) / (1 + (fc / (5200 - 3200 * dark)) ** 1.1)
            y += np.fft.irfft(spec * band, L) * 10 ** (-3 * t / rt)
        y *= np.minimum(1, (t / .045)) ** .7                       # diffusion builds up
        y /= np.sqrt((y ** 2).sum())
        for k in range(9):                                          # early reflections
            y[int((.006 + .062 * (k + r.random()) / 9) * SR)] += .11 * r.choice([-1, 1]) * .86 ** k
        out.append(np.concatenate([np.zeros(int(predelay * SR)), y]))
    ir = np.zeros((2, n)); out = np.stack(out)[:, :n]; ir[:, :out.shape[1]] = out
    return eq(ir, [('hp', lowcut), ('lp', 11000 - 5000 * dark)])


def convolve(x, ir):
    n = x.shape[1]
    X = [np.fft.rfft(c) for c in x]; H = [np.fft.rfft(c) for c in ir]
    m = .72 * X[0] + .28 * X[1], .28 * X[0] + .72 * X[1]
    return np.stack([np.fft.irfft(m[i] * H[i], n) for i in (0, 1)])


def echo(x, sec, fb=.45, lp=2600, hp=300):
    """Ping-pong tape echo as a closed-form circular filter."""
    n = x.shape[1]; w = 2 * np.pi * np.fft.rfftfreq(n)
    tone = biquad(w, 'lp', lp) * biquad(w, 'hp', hp)
    d = np.exp(-1j * w * sec * SR) * tone; g = 1 / (1 - (fb * d) ** 2)
    M = np.fft.rfft(x.mean(0))
    return np.stack([np.fft.irfft(M * d * g, n), np.fft.irfft(M * d * d * fb ** .5 * g, n)])


# ---------------------------------------------------------------- parts
class Part:
    def __init__(self, song, name, patch, **kw):
        self.song, self.name, self.patch = song, name, patch
        self.notes, self.bends, self.ccs = [], [], []
        self.o = dict(edits={}, transpose=0, level=-26., pan=0., width=1., eq=[], hall=0., room=0., echo=0.,
                      drive=0., time=.008, vel=5., late=0., legato=.02, vib=0., vibrate=5.1, scoop=0.,
                      gain=None, bright=None, swell=0., ride=2., unpitched=False, rings=None, bite=0.)
        self.o.update(kw)
        self.rng = np.random.default_rng(abs(hash_(song.name + name)))

    def add(self, bar, beat, dur, p, vel=80):
        for q in (p if isinstance(p, (list, tuple)) else [p]):
            q = pitch(q) if isinstance(q, str) else q
            self.notes.append([(bar - 1) * self.song.beats + beat, dur, q, vel])

    def line(self, bar, text, vel=80, arc=6):
        """'D4:1! A4:3 | r:2 C5:2': note:beats, ! = accent, with a phrase arc."""
        toks = [t.split(':') for t in text.replace('|', ' ').split()]; pos = 0
        for i, (p, d) in enumerate(toks):
            acc = d.endswith('!'); d = float(d.rstrip('!'))
            if p != 'r':
                self.add(bar, pos, d, p.split('+'), vel + arc * np.sin(np.pi * (i + .7) / (len(toks) + .4)) + 9 * acc)
            pos += d

    def chords(self, seq, vel=70, strum=0., overlap=0.):
        """[(bar, beats, 'D3 A3 E4')]; '=' before a note keeps it tied over."""
        for bar, dur, names in seq:
            beat = (bar - int(bar)) * self.song.beats
            for i, p in enumerate(names.split()):
                self.add(int(bar), beat + i * strum, dur + overlap - i * strum, p, vel)

    def events(self):
        s, o, r = self.song, self.o, self.rng
        ns = []
        for b, d, p, v in sorted(self.notes):
            j = np.clip(r.normal(0, o['time']), -2.2 * o['time'], 2.2 * o['time']) + o['late']
            t0, t1 = s.sec(b) + j, s.sec(b + d) + j * .5 + o['legato']
            ns.append([t0, max(t1, t0 + .04), p + o['transpose'], v + r.normal(0, o['vel'])])
        last = {}
        for n in ns:                                   # re-struck pitch: release first
            if n[2] in last and last[n[2]][1] > n[0] - .012:
                last[n[2]][1] = max(last[n[2]][0] + .02, n[0] - .012)
            last[n[2]] = n
        ev = []
        for t0, t1, p, v in ns:
            ev += [(round(t0 + PRE, 4), 'on', p, int(np.clip(v, 8, 124))), (round(t1 + PRE, 4), 'off', p)]
            if o['vib'] or o['scoop']:                 # solo lines: drifting vibrato and scoops
                rate = o['vibrate'] * r.uniform(.92, 1.08); dep = o['vib'] * r.uniform(.75, 1.2); ph = 0.
                sc = o['scoop'] * r.uniform(.4, 1.); off = r.normal(0, 2.0)
                for t in np.arange(t0, t1, .014):
                    u = t - t0; rate_u = rate * (1 + .07 * np.sin(1.7 * u + p)); ph += 2 * np.pi * rate_u * .014
                    c = off - sc * np.exp(-u / .055) + dep * np.clip((u - .28) / .9, 0, 1) * np.sin(ph)
                    ev.append((round(t + PRE, 4), 'bend', int(c / 200 * 8191)))
        return ev

    def render(self):
        """The finished stem; cached on everything that shapes it."""
        if not self.notes:
            return None
        s = self.song; ev = self.events(); cache = os.environ.get('ORBIX_MUSIC_CACHE')
        key = hashlib.sha1(repr((VERSION, self.patch, ev, s.n, s.bpm, sorted(self.o.items(), key=str))).encode()).hexdigest()[:20]
        path = f'{cache}/stem-{key}.npy'
        if cache and os.path.exists(path):
            return np.load(path).astype(np.float64)
        x = self._process(ev)
        if cache:
            np.save(path, x.astype(np.float32))
        return x

    def _process(self, ev):
        s, o = self.song, self.o
        a = render(self.patch, ev, PRE + s.n / SR + TAIL, {**BEND, **o['edits']}).astype(np.float64)
        a -= a.mean(1, keepdims=True)
        fade = int(1.5 * SR); a[:, -fade:] *= np.linspace(1, 0, fade)
        out = np.zeros((2, s.n)); p = int(PRE * SR)
        for i in range(0, a.shape[1], s.n):            # wrap everything past the end
            c = a[:, i:i + s.n]; out[:, :c.shape[1]] += c
        out = np.roll(out, -p, 1)
        if o['swell']:                                 # hairpin on every note (bowed/blown)
            g = np.ones(s.n)
            for b, d, *_ in self.notes:
                i0, i1 = int(s.sec(b) * SR), int(s.sec(b + d) * SR)
                u = np.linspace(0, 1, i1 - i0); h = db(o['swell'] * (np.sin(np.pi * u ** .8) - 1) * min(1, (i1 - i0) / SR / 1.5))
                g[i0:i1] = h[:len(g[i0:i1])]
            g = g[::64]; k = np.hanning(43); g = np.convolve(np.concatenate([g[-50:], g, g[:50]]), k / k.sum(), 'same')[50:-50]
            out *= np.interp(np.arange(s.n), np.arange(len(g)) * 64, g)
        out = eq(out, [('hp', 60)] + list(o['eq']))
        if o['bright']:
            out = self._sweep(out, o['bright'])
        if o['bite']:                                  # spiccato: each stroke decays to -16 dB
            lo, P = db(-16.), 64; u = (np.arange(s.n // 64 + 2 + P) - P) * 64 / SR; g = np.full(len(u), lo)
            for b, d, p_, v in sorted(self.notes):
                t0 = s.sec(b) + o['late']; i = int((t0 - .006) * SR / 64) + P; w = u[i:] - t0
                g[i:] = np.clip(w / .008 + .75, 0, 1) * np.maximum(lo, np.exp(-np.maximum(w, 0) / (o['bite'] * (1.5 if v > 75 else .8))))
            x = np.interp(np.arange(-P * 64, s.n) / SR, u, g); y = x[P * 64:]
            y[-P * 64:] = np.maximum(y[-P * 64:], x[:P * 64])   # the first stroke begins before the loop point
            out *= y
        if o['ride']:                                  # even out resonant notes of the string models
            out = out * db(-24 - loudness(out)); out = compress(out, -24, o['ride'], .012, .35, 8)[0]
        if o['gain'] is not None:
            out = out * db(s.curve(o['gain']))
        out *= db(o['level'] - loudness(out))
        if o['drive']:                                 # tape-like soft saturation, bus level kept
            k = db(o['drive']) * 2.2; out = np.tanh(out * k + .06) - np.tanh(.06); out *= db(o['level'] - loudness(out))
        m, d = (out[0] + out[1]) / 2, (out[0] - out[1]) / 2 * o['width']
        th = (o['pan'] + 1) * np.pi / 4
        return np.stack([(m + d) * np.cos(th), (m - d) * np.sin(th)]) * np.sqrt(2)

    def _sweep(self, x, points):
        """Slow low-pass automation: crossfade through a ladder of fixed filters."""
        c = np.log2(self.song.curve(points)); lo, hi = c.min(), c.max(); k = max(2, int(np.ceil((hi - lo) / .8)) + 1)
        fs = np.linspace(lo, hi + 1e-6, k); pos = (c - lo) / (hi + 1e-6 - lo) * (k - 1); y = np.zeros_like(x)
        for i, f in enumerate(fs):
            y += eq(x, [('lp', 2 ** f, 0, .6)]) * np.clip(1 - np.abs(pos - i), 0, 1)
        return y


def arp(part, bar, beats, tones, pat, step, vel, shape=8, ring=1.4):
    """Plucked figure: pat indexes chord tones (None = rest). Swells over the
    chord, leans on the beat, and stops ringing when the harmony moves."""
    b = (bar - int(bar)) * part.song.beats
    for i in range(int(round(beats / step))):
        j = pat[i % len(pat)]
        if j is None or j >= len(tones):
            continue
        at = i * step; v = vel + shape * np.sin(np.pi * at / beats) + (7 if at % 1 == 0 else -4)
        part.add(int(bar), b + at, min(ring * (1.6 if j == 0 else 1), beats - at), tones[j], v)


def hash_(s):
    h = 2166136261
    for c in s.encode():
        h = (h ^ c) * 16777619 & 0xffffffff
    return h


class Song:
    def __init__(self, name, bpm, bars, beats=4, rubato=0., out=None):
        self.name, self.bpm, self.bars, self.beats = name, bpm, bars, beats
        self.total = bars * beats
        self.n = smooth_size(int(round(self.total * 60 / bpm * SR)))
        self.rub, self.parts = rubato, []

    def sec(self, b):
        """Beat -> seconds, with a slow periodic breathing of the tempo."""
        u = 2 * np.pi * b / self.total
        w = self.rub * (np.sin(3 * u + .6) - np.sin(.6) + .6 * (np.sin(7 * u + 2) - np.sin(2)))
        return (b + w) * self.n / SR / self.total

    def curve(self, pts):
        """[(bar, value)] -> smooth periodic automation at audio rate."""
        b = np.array([(p[0] - 1) * self.beats for p in pts], float); v = np.array([p[1] for p in pts], float)
        b = np.concatenate([b - self.total, b, b + self.total]); v = np.tile(v, 3)
        x = np.linspace(0, self.total, 4096, endpoint=False); y = np.interp(x, b, v)
        k = np.hanning(41); k /= k.sum(); y = np.convolve(np.concatenate([y[-60:], y, y[:60]]), k, 'same')[60:-60]
        return np.interp(np.arange(self.n), np.arange(4097) * self.n / 4096, np.append(y, y[0]))

    def part(self, name, patch, **kw):
        p = Part(self, name, patch, **kw); self.parts.append(p); return p

    def mix(self, hall_s=4.2, dark=.5, echo_s=.66, echo_fb=.45, hall_level=1., solo=None, master_eq=(), arc=None):
        dry = np.zeros((2, self.n)); hs, rs, es = dry.copy(), dry.copy(), dry.copy(); self.stems = {}
        for p in self.parts:
            if solo and p.name not in solo:
                continue
            x = p.render()
            if x is None:
                continue
            self.stems[p.name] = x
            dry += x; hs += x * p.o['hall']; rs += x * p.o['room']; es += x * p.o['echo']
        ec = echo(es, echo_s, echo_fb); hs += ec * .35
        wet = convolve(hs, hall(self.n, hall_s, dark, .028, 11)) * hall_level
        wet += convolve(rs, hall(self.n, .9, .45, .008, 23))
        m, d = wet.mean(0), (wet[0] - wet[1]) / 2 * .8; wet = np.stack([m + d, m - d])
        self.dry, self.wet = dry, wet + ec
        x = eq(dry + wet + ec, [('hp', 48)] + list(master_eq))
        if arc:
            x = x * db(self.curve(arc))
        side = eq(np.stack([(x[0] - x[1]) / 2] * 2), [('hp', 170)])[0]; mid = x.mean(0)
        return np.stack([mid + side, mid - side])

    def master(self, x, lufs=-18., ceiling=-3.2, ratio=1.8, thresh=-17., knee=6.):
        x = x * db(lufs - loudness(x))
        x, self.gr = compress(x, thresh, ratio, .025, .28, knee)
        for _ in range(3):
            x = x * db(lufs - loudness_gated(x)); x, self.lim = limit(x, ceiling)
        return x - x.mean(1, keepdims=True)

    def write(self, x, path, q=2.6):
        wav = os.path.join(os.environ.get('ORBIX_MUSIC_CACHE', '/tmp'), self.name + '.wav')
        import soundfile as sf
        r = np.random.default_rng(5); d = (r.random(x.shape) - r.random(x.shape)) / 32768
        sf.write(wav, (x + d).T, SR, subtype='PCM_16')
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', wav, '-map_metadata', '-1', '-fflags', '+bitexact',
                        '-flags:a', '+bitexact', '-c:a', 'libvorbis', '-q:a', str(q), path], check=True)


def compress(x, thresh, ratio, attack, release, knee=6.):
    """RMS compressor whose envelope is also circular (runs twice round)."""
    n = x.shape[1]; hop = 256; k = eq(x, [('hp', 110)]); m = n // hop
    lv = (k[:, :m * hop] ** 2).reshape(2, m, hop).mean(2).sum(0) + 1e-12
    lv = 10 * np.log10(np.convolve(np.tile(lv, 3), np.ones(9) / 9, 'same')[m:2 * m])
    over = np.clip(lv - thresh + knee / 2, 0, None)
    gr = np.where(over < knee, over ** 2 / (2 * knee), over - knee / 2) * (1 - 1 / ratio)
    g = np.empty(2 * m); s = 0.; at, rl = np.exp(-hop / SR / attack), np.exp(-hop / SR / release)
    for i, v in enumerate(np.tile(gr, 2)):
        c = at if v > s else rl; s = c * s + (1 - c) * v; g[i] = s
    g = g[m:]
    return x * db(-np.interp(np.arange(n), np.arange(m + 1) * hop + hop / 2, np.append(g, g[0]))), g.max()


def loudness_gated(x):
    """Integrated loudness after BS.1770 (absolute and relative gate)."""
    k = eq(x, [('hs', 1500, 4.0), ('hp', 38, 0, 0.5)]); b, h = int(.4 * SR), int(.1 * SR)
    c = np.concatenate([[0], np.cumsum((k ** 2).sum(0))]); i = np.arange(0, x.shape[1] - b, h)
    p = (c[i + b] - c[i]) / b; p = p[p > 10 ** (-6.93)]; p = p[p > p.mean() / 10]
    return -0.691 + 10 * np.log10(p.mean())


def limit(x, ceiling):
    """Look-ahead peak limiter, circular."""
    hop = 64; n = x.shape[1]; m = -(-n // hop); c = db(ceiling)
    pk = np.abs(np.pad(x, ((0, 0), (0, m * hop - n)))).max(0).reshape(m, hop).max(1)
    g = np.minimum(1, c / np.maximum(pk, 1e-9)); w = 9
    g = np.min([np.roll(g, s) for s in range(-w, w + 1)], 0)
    k = np.hanning(2 * w + 1); k /= k.sum(); g = np.convolve(np.concatenate([g[-20:], g, g[:20]]), k, 'same')[20:-20]
    return x * np.interp(np.arange(n), np.arange(m + 2) * hop - hop / 2, np.concatenate([[g[-1]], g, [g[0]]])), -20 * np.log10(g.min())
