"""Spectrogram sheets (log frequency) and loudness curves, drawn with pycairo.

  python look.py out.png file.ogg [file2.ogg ...]
"""
import subprocess, sys
import cairo
import numpy as np

SR = 44100


def decode(path):
    raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', path, '-f', 'f32le', '-ac', '2', '-ar', str(SR), '-'],
                         capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, 2).T


def spectrogram(a, w, h, fmin=40.0, fmax=16000.0, floor=-90.0, nfft=8192):
    m = a.mean(0) if a.ndim == 2 else a
    m = np.concatenate([np.zeros(nfft // 2), m, np.zeros(nfft)])
    pos = np.linspace(0, len(m) - nfft - 1, w).astype(int)
    win = np.hanning(nfft)
    edges = np.geomspace(fmin, fmax, h + 1) * nfft / SR
    out = np.empty((h, w))
    for x, p in enumerate(pos):
        s = np.abs(np.fft.rfft(m[p:p + nfft] * win)) / (nfft / 4)
        lo = np.floor(edges[:-1]).astype(int)
        hi = np.maximum(lo + 1, np.ceil(edges[1:]).astype(int))
        out[::-1, x][:] = [s[a_:b_].max() for a_, b_ in zip(lo, hi)]
    return np.clip((20 * np.log10(out + 1e-9) - floor) / -floor, 0, 1)


def _rgb(v):
    stops = np.array([[0, 0, 0], [30, 20, 80], [150, 40, 110], [240, 120, 50], [255, 245, 190]], float)
    x = v * (len(stops) - 1)
    i = np.minimum(x.astype(int), len(stops) - 2)
    f = (x - i)[..., None]
    return stops[i] * (1 - f) + stops[i + 1] * f


def sheet(path, items, w=900, h=220, cols=1, marks=None, **kw):
    """items: [(label, audio)]; marks: seconds of vertical guide lines."""
    rows = -(-len(items) // cols)
    W, H = cols * (w + 60), rows * (h + 24)
    s = cairo.ImageSurface(cairo.FORMAT_RGB24, W, H)
    c = cairo.Context(s)
    c.set_source_rgb(.08, .08, .1); c.paint()
    c.set_font_size(12)
    for n, (label, a) in enumerate(items):
        x0, y0 = (n % cols) * (w + 60) + 45, (n // cols) * (h + 24) + 18
        rgb = _rgb(spectrogram(a, w, h, **kw)).astype(np.uint32)
        buf = (rgb[..., 0] << 16 | rgb[..., 1] << 8 | rgb[..., 2]).astype(np.uint32)
        im = cairo.ImageSurface.create_for_data(bytearray(buf.tobytes()), cairo.FORMAT_RGB24, w, h, w * 4)
        c.set_source_surface(im, x0, y0); c.paint()
        c.set_source_rgb(.9, .9, .9); c.move_to(x0, y0 - 5); c.show_text(label)
        for f in (60, 120, 250, 500, 1000, 2000, 4000, 8000):
            y = y0 + h * (1 - np.log(f / 40) / np.log(400))
            c.set_source_rgba(1, 1, 1, .6); c.move_to(x0 - 36, y + 4); c.show_text(str(f))
            c.set_source_rgba(1, 1, 1, .12); c.rectangle(x0, y, w, 1); c.fill()
        dur = a.shape[-1] / SR
        for t in (marks if marks is not None else np.arange(0, dur, 10 if dur > 20 else 1)):
            c.set_source_rgba(1, 1, 1, .25); c.rectangle(x0 + w * t / dur, y0, 1, h); c.fill()
    s.write_to_png(path)


if __name__ == '__main__':
    sheet(sys.argv[1], [(p, decode(p)) for p in sys.argv[2:]], w=1400, h=300)
