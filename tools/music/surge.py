"""Surge XT (Linux VST3) as an offline instrument through pedalboard.

pedalboard cannot open Surge's .fxp files, but the plugin's VST3 component
state is exactly the chunk that an .fxp carries after its 60-byte header.
So a patch is loaded by swapping that chunk into the plugin state. The patch
is XML, so any parameter (also ones the host cannot automate) can be edited
on the way in.
"""
import hashlib, os, re, struct, time
import numpy as np
import pedalboard as pb
from mido import Message

SR = 44100
VST = '/usr/lib/vst3/Surge XT.vst3'
ROOT = '/usr/share/surge-xt/'
CACHE = os.environ.get('ORBIX_MUSIC_CACHE')
_ABC = b".ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
_plug = _state = None


def _encode(b):
    """JUCE's own base64 flavour: little-endian bit order, size prefix."""
    bits = np.unpackbits(np.frombuffer(b, np.uint8), bitorder='little')
    bits = np.concatenate([bits, np.zeros(-len(bits) % 6, np.uint8)]).reshape(-1, 6)
    idx = (bits.astype(np.int64) << np.arange(6)).sum(1)
    return str(len(b)).encode() + b'.' + np.frombuffer(_ABC, np.uint8)[idx].tobytes()


def plugin():
    global _plug, _state
    if _plug is None:
        _plug = pb.load_plugin(VST)
        _state = type(_plug).raw_state.__get__(_plug)
    return _plug


def find(name):
    for base in ('patches_factory/', 'patches_3rdparty/'):
        p = ROOT + base + name + '.fxp'
        if os.path.exists(p):
            return p
    raise FileNotFoundError(name)


def patch_chunk(name, edits=None):
    """Patch bytes with parameter edits: {'a_filter1_cutoff': -10.0,
    '+a_pitch': -0.45} (a leading + adds to the stored value)."""
    d = open(find(name), 'rb').read()[60:]
    size = struct.unpack('<I', d[4:8])[0]
    head, xml, waves = d[:32], d[32:32 + size].decode('latin1'), d[32 + size:]
    for key, val in (edits or {}).items():
        add = key.startswith('+'); key = key.lstrip('+')
        pat = re.compile(r'(<%s type="(\d)"[^>]*? value=")([^"]*)(")' % re.escape(key))
        m = pat.search(xml)
        if not m:
            raise KeyError(f'{name}: {key}')
        val = val + float(m[3]) if add else val
        txt = str(int(val)) if m[2] == '0' else '%f' % val
        xml = xml[:m.start()] + m[1] + txt + m[4] + xml[m.end():]
    x = xml.encode('latin1')
    return head[:4] + struct.pack('<I', len(x)) + head[8:] + x + waves


def load(name, edits=None):
    s = plugin()
    comp = b'<IComponent>' + _encode(patch_chunk(name, edits)) + b'</IComponent>'
    st = re.sub(rb'<IComponent>.*?</IComponent>', lambda m: comp, _state, flags=re.S)
    # straight to the native property: pedalboard's __setattr__ would first
    # stringify all 775 parameters (20 s)
    type(s).raw_state.__set__(s, st[:4] + struct.pack('<I', len(st) - 9) + st[8:])
    for _ in range(3):                    # Surge swaps patches on the audio thread
        s([], duration=0.25, sample_rate=SR, reset=False)
        time.sleep(0.05)
    return s


def render(name, events, seconds, edits=None):
    """events: list of (time, 'on', note, vel) / (time, 'off', note) /
    (time, 'cc', num, val) / (time, 'bend', -8192..8191) / (time, 'touch', v)."""
    key = hashlib.sha1(repr((name, sorted((edits or {}).items()), events,
                             round(seconds, 4))).encode()).hexdigest()[:20]
    path = f'{CACHE}/{key}.npy' if CACHE else None
    if path and os.path.exists(path):
        return np.load(path)
    s = load(name, edits)
    order = {'cc': 0, 'bend': 0, 'touch': 0, 'off': 1, 'on': 2}
    ms = []
    for e in sorted(events, key=lambda e: (e[0], order[e[1]])):
        t, k = max(0.0, float(e[0])), e[1]
        if k == 'on':
            ms.append(Message('note_on', note=int(e[2]), velocity=int(np.clip(e[3], 1, 127)), time=t))
        elif k == 'off':
            ms.append(Message('note_off', note=int(e[2]), time=t))
        elif k == 'cc':
            ms.append(Message('control_change', control=int(e[2]), value=int(np.clip(e[3], 0, 127)), time=t))
        elif k == 'bend':
            ms.append(Message('pitchwheel', pitch=int(np.clip(e[2], -8192, 8191)), time=t))
        elif k == 'touch':
            ms.append(Message('aftertouch', value=int(np.clip(e[2], 0, 127)), time=t))
    a = s(ms, duration=seconds, sample_rate=SR).astype(np.float32)
    if path:
        np.save(path, a)
    return a
