"""Render, mix, master and measure the Orbix music.

  export ORBIX_MUSIC_CACHE=$(mktemp -d /somewhere/big/XXXX)
  xvfb-run -a <venv>/bin/python tools/music/build.py title [cruise station combat] [--look DIR]
"""
import importlib, os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import measure

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'assets', 'music')

if __name__ == '__main__':
    args = sys.argv[1:]; look = None
    if '--look' in args:
        i = args.index('--look'); look = args[i + 1]; del args[i:i + 2]
    for name in args or ['title', 'cruise', 'station', 'combat']:
        t = time.time(); m = importlib.import_module(name); s = m.build(); x = s.mix(**m.MIX); y = s.master(x, **getattr(m, 'MASTER', {}))
        path = os.path.normpath(f'{OUT}/{name}.ogg'); s.write(y, path, m.Q)
        print(f'== {name}: {s.n / 44100:.2f} s, bus gain reduction {s.gr:.1f} dB, limiter {s.lim:.1f} dB, {time.time() - t:.0f} s work')
        measure.stems(s); measure.clashes(s); measure.report(path, s.n, s.bars)
        if look:
            measure.pictures(s, path, look)
