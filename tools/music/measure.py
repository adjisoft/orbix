"""Checks for the finished loops: levels, balance, seam, gaps, phone playback."""
import os, re, subprocess, sys
import numpy as np
from look import decode, sheet

SR = 44100
BANDS = [(60 * 2 ** i, 120 * 2 ** i) for i in range(8)]


def bands(x):
    X = (np.abs(np.fft.rfft(x)) ** 2).sum(0) if x.ndim == 2 else np.abs(np.fft.rfft(x)) ** 2
    f = np.fft.rfftfreq(x.shape[-1], 1 / SR); t = X.sum() + 1e-20
    return [10 * np.log10(X[(f >= a) & (f < b)].sum() / t + 1e-9) for a, b in BANDS]


def rms(x):
    return 10 * np.log10((np.asarray(x) ** 2).mean() + 1e-12)


def stems(s):
    from studio import eq
    pres = lambda x: eq(x, [('hp', 400), ('lp', 5000)])            # what a phone speaker conveys
    lv = lambda y: 10 * np.log10((y[:, :s.n // 200 * 200] ** 2).reshape(2, 200, -1).mean(2).sum(0) + 1e-12)
    band = {n: pres(x) for n, x in s.stems.items()}; full = sum(band.values())
    for n, x in s.stems.items():
        e = 10 * np.log10((x[:, :s.n // 200 * 200] ** 2).reshape(2, 200, -1).mean(2).sum(0) + 1e-12)
        a, b = lv(band[n]), lv(full - band[n]); on = e > e.max() - 15
        print(f'   {n:10s} vs rest {np.median((a - b)[on]):5.1f} dB  rms {rms(x):6.1f}  active {100 * (e > e.max() - 30).mean():3.0f}%  peak {20 * np.log10(np.abs(x).max()):6.1f}  bands ' +
              ' '.join(f'{b:4.0f}' for b in bands(x)))
    print(f'   wet/dry {rms(s.wet) - rms(s.dry):.1f} dB')


def ebur(path):
    t = subprocess.run(['ffmpeg', '-hide_banner', '-nostats', '-i', path, '-af', 'ebur128=peak=true', '-f', 'null', '-'], capture_output=True, text=True).stderr
    t = t[t.rfind('Summary'):]
    g = lambda k: float(re.search(k + r':\s+(-?[\d.]+)', t)[1])
    return g('I'), g('LRA'), g('Peak')


def report(path, n=None, bars=30):
    a = decode(path).astype(np.float64); I, lra, tp = ebur(path); L = a.shape[1]
    m = a.mean(0); sd = (a[0] - a[1]) / 2
    print(f'   {os.path.basename(path)}: {L / SR:.3f} s ({L} samples{"" if n is None else ", exact" if n == L else f", EXPECTED {n}"}), {os.path.getsize(path) / 1024:.0f} KB, '
          f'{os.path.getsize(path) * 8 / (L / SR) / 1000:.0f} kbps')
    print(f'   I {I:.1f} LUFS  LRA {lra:.1f}  true peak {tp:.1f} dBTP  crest {20 * np.log10(np.abs(a).max()) - rms(a):.1f} dB  DC {np.abs(a.mean(1)).max():.5f}')
    c = np.corrcoef(a)[0, 1]; w = SR * 2; cs = [np.corrcoef(a[:, i:i + w])[0, 1] for i in range(0, L - w, w)]
    print(f'   L/R corr {c:.2f} (min 2 s window {min(cs):.2f})  mono loss {rms(m) - rms(a):.1f} dB  L-R balance {rms(a[0]) - rms(a[1]):+.1f} dB')
    print('   octaves 60..15k: ' + ' '.join(f'{b:.0f}' for b in bands(a)))
    F = np.fft.rfft(m); f = np.fft.rfftfreq(L, 1 / SR); F[f < 350] *= (f[f < 350] / 350) ** 2; ph = np.fft.irfft(F, L)
    st = lambda z, d=3.: np.array([rms(z[i:i + int(d * SR)]) for i in range(0, L - int(d * SR), SR)])
    print(f'   phone speaker (2nd order hp 350): {rms(ph) - rms(m):.1f} dB vs full mono; 3 s level range {np.ptp(st(ph)):.1f} dB')
    e = np.array([rms(m[i:i + 2205]) for i in range(0, L - 2205, 2205)])
    print(f'   quietest 50 ms {e.min():.0f} dB at {e.argmin() * .05:.1f} s; short-term range {np.ptp(st(m)):.1f} dB')
    # seam: jump, level step and spectral change compared with ordinary places in the piece
    j = np.concatenate([a[:, -4:], a[:, :4]], 1); d2 = np.abs(np.diff(j, 2)).max(); ref = np.percentile(np.abs(np.diff(m, 2)), [50, 99.9])
    def step(i, k):
        r = np.roll(m, -i); A, B = r[-k:], r[:k]; h = np.hanning(k)
        fa = [np.log10(np.abs(np.fft.rfft(z * h))[max(1, int(f1 * k / SR)):int(f1 * 2 * k / SR) + 1].mean() + 1e-6) * 20 for z in (A, B) for f1 in (125, 250, 500, 1000, 2000, 4000)]
        return abs(rms(A) - rms(B)), np.abs(np.subtract(fa[:6], fa[6:])).mean()
    for k in (2205, 13230):
        here = step(0, k); other = np.array([step(int(i), k) for i in np.arange(1, bars) * L / bars])
        print(f'   seam {k * 1000 // SR} ms: level step {here[0]:.1f} dB (other bar lines {np.median(other[:, 0]):.1f}, 90% {np.percentile(other[:, 0], 90):.1f}), '
              f'spectral step {here[1]:.1f} dB (other bar lines {np.median(other[:, 1]):.1f}, 90% {np.percentile(other[:, 1], 90):.1f})')
    print(f'   seam curvature {d2:.5f} (piece: median {ref[0]:.5f}, 99.9% {ref[1]:.5f})')
    tuning(a)
    o = onsets(m); print(f'   onsets {len(o) / (L / SR):.2f}/s, longest without {np.diff(np.concatenate([[0], o, [L / SR]])).max():.1f} s')


def onsets(m):
    h, k = 512, 2048; n = (len(m) - k) // h; w = np.hanning(k)
    S = np.stack([np.abs(np.fft.rfft(m[i * h:i * h + k] * w))[2:700] for i in range(n)]); S = np.log1p(200 * S)
    fl = np.clip(S[2:] - S[:-2], 0, None).mean(1); md = np.array([np.median(fl[max(0, i - 40):i + 40]) for i in range(len(fl))])
    return [i * h / SR for i in range(2, len(fl) - 2) if fl[i] > md[i] * 1.5 + .012 and fl[i] == fl[max(0, i - 4):i + 5].max()]


def clashes(s, low=.45):
    """Minor seconds / ninths (and low close intervals) that sound together for long."""
    N = 'C C# D Eb E F F# G Ab A Bb B'.split(); ns = []
    for p in s.parts:
        if p.o.get('unpitched'):
            continue
        for b, d, q, v in p.notes:
            ns.append((b, b + min(d, p.o.get('rings') or d), q, p.name))
    hit = {}
    for i, (a0, a1, q, n) in enumerate(ns):
        for b0, b1, r, k in ns[i + 1:]:
            o = min(a1, b1) - max(a0, b0); iv = abs(q - r)
            if o * 60 / s.bpm > low and (iv in (1, 13) or (iv == 2 and max(q, r) < 50)):
                lo, hi = sorted((q, r)); b = max(a0, b0)
                hit.setdefault(round(b * 2) / 2, set()).add(f'{N[lo % 12]}{lo // 12 - 1}-{N[hi % 12]}{hi // 12 - 1} {o:.1f}b {n}/{k}')
    for b in sorted(hit):
        print(f'   clash bar {int(b // s.beats) + 1}.{b % s.beats + 1:g}: ' + '; '.join(sorted(hit[b])))


def tuning(a):
    """Spread of the strong partials 200-1600 Hz around equal temperament."""
    m = a.mean(0); k = 32768; c, w = [], []
    for i in range(0, len(m) - k, k):
        S = np.abs(np.fft.rfft(m[i:i + k] * np.hanning(k))); lo, hi = int(200 * k / SR), int(1600 * k / SR); th = S[lo:hi].max() * .12
        for j in range(lo, hi):
            if S[j] > th and S[j] >= S[j - 1] and S[j] > S[j + 1]:
                l = np.log(S[j - 1:j + 2]); f = (j + (l[0] - l[2]) / (2 * (l[0] - 2 * l[1] + l[2]))) * SR / k
                x = 12 * np.log2(f / 440); c.append(100 * (x - round(x))); w.append(S[j])
    c, w = np.array(c), np.array(w); mu = (c * w).sum() / w.sum()
    print(f'   tuning: mean {mu:+.1f} cents, |dev| > 25 cents: {100 * w[np.abs(c - mu) > 25].sum() / w.sum():.0f}% of partial energy')


def pictures(s, path, d):
    a = decode(path); bars = [b * a.shape[1] / SR / s.bars for b in range(0, s.bars, 4)]
    sheet(f'{d}/{s.name}.png', [(f'{s.name} final', a), ('seam: last 8 s + first 8 s', np.concatenate([a[:, -8 * SR:], a[:, :8 * SR]], 1))], w=1400, h=380, marks=None)
    items = [(k, v / np.abs(v).max() * .6) for k, v in s.stems.items()]
    sheet(f'{d}/{s.name}_stems.png', items, w=560, h=120, cols=3, marks=bars)


if __name__ == '__main__':
    for p in sys.argv[1:]:
        report(p)
