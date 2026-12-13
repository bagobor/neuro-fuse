"""Generate the ability and encounter cues with Blender's Python.

    blender -b --factory-startup -P art/extra_audio.py
"""
from pathlib import Path
import wave

import numpy as np
from numpy import exp, sin, tanh

DEST = Path(__file__).resolve().parents[1] / "assets" / "audio"
RATE = 48000
RNG = np.random.default_rng(2901)


def clock(seconds):
    return np.arange(round(seconds * RATE)) / RATE


def phase(hz):
    return np.cumsum(hz) * (2 * np.pi / RATE)


def bell(t, center, width):
    return exp(-((t - center) / width)**2)


def noise(t, low, high):
    """Shape one independent noise band with soft edges."""
    f = np.fft.rfftfreq(len(t), 1/RATE)
    spectrum = np.fft.rfft(RNG.normal(size=len(t)))
    band = (1 - exp(-(f / low)**6)) / np.sqrt(1 + (f / high)**10)
    x = np.fft.irfft(spectrum * band, n=len(t))
    return x / x.std()


def delay(x, seconds):
    return np.pad(x, (round(seconds*RATE), 0))[:len(x)]


def tail(x, wet, length=.46):
    t = clock(length)
    ir = noise(t, 240, 5700) * exp(-6*t/length) * np.minimum(1, t/.05)
    ir[:480] = 0
    ir /= np.linalg.norm(ir)
    n = len(x) + len(ir)
    reflected = np.fft.irfft(np.fft.rfft(x, n)*np.fft.rfft(ir, n), n)
    return x + wet*reflected[:len(x)]


def save(name, x, drive=1, attack=.001, release=.055):
    t = np.arange(len(x)) / RATE
    fade = np.minimum(1, t/attack) * np.minimum(1, (t[-1]-t)/release)
    y = tanh(x*drive)
    y *= fade if x.ndim == 1 else fade[:, None]
    y *= .84 / np.max(np.abs(y))
    with wave.open(str(DEST / (name + ".wav")), "wb") as wav:
        wav.setparams((x.ndim, 2, RATE, 0, "NONE", ""))
        wav.writeframes(np.rint(y*32767).astype("<i2").tobytes())
    print(f"{name:<9} {len(t)/RATE:.2f}s   RMS {10*np.log10(np.mean(y*y)):5.1f} dBFS")


def abilities():
    t = clock(.40)
    # Successive arcs jump at irregular intervals as the charge falls.
    p = phase(138 + 1280*exp(-29*t) + 62*noise(t, 40, 160))
    sparks = noise(t, 1300, 9700)
    flash = sum(bell(t, s, .002+i*.00057) for i, s in
                enumerate([.003, .014, .024, .048, .077, .104, .131, .17]))
    buzz = sin(p + 3.1*sin(1.88*p)) + .4*sin(3.5*p)
    hum = sin(phase(84 + 377*exp(-79*t)))
    zap = (buzz*(.32+.81*flash) + sparks*(.11+.75*flash) + .89*hum)*exp(-13*t)
    fizz = sin(phase(590+271*noise(t, 40, 380)+1520*exp(-9*t)))
    zap += (.54*fizz+.22*sparks)*bell(t, .135, .077)*(.62+.38*sin(284*t))
    save("volt", tail(zap, .21), 1.28, .0004)

    t = clock(.80)
    # Collapse a rising vortex into a sub impact with audible upper harmonics.
    suck = sin(phase(175+8300*t)) + .63*noise(t, 350, 1700)
    suck *= bell(t, .069, .045)*np.clip((.105-t)*150, 0, 1)
    p = phase(43 + 117*exp(-19*t) + 345*exp(-108*t))
    thump = (sin(p) + .44*sin(2*p) + .23*sin(3*p))*exp(-5.2*t)
    grit = noise(t, 95, 1660)*exp(-21*t)
    ring = sin(phase(96 + 374*exp(-9*t)))*exp(-6.2*t)
    collapse = thump + .63*grit + .33*ring
    x = .46*suck + delay(collapse, .095) + .55*noise(t, 720, 7400)*exp(-60*t)
    save("null", tail(x, .34, .81), 1.43)


def traversal():
    t = clock(.72)
    bend = bell(t, .192, .125)
    p = phase(125 + 1690*bend)
    x = (.36*sin(p + 2.1*sin(2.02*p)) + .25*noise(t, 430, 3400))*bend
    x += .36*sin(phase(67 + 453*exp(-15*t)))*exp(-5*t)
    x += delay(.72*sin(phase(78+340*exp(-36*t)))*exp(-9*t), .223)
    save("warp", tail(x, .50, .74), 1.12)

    t = clock(.54)
    spring = phase(78 + 640*(1-exp(-6.5*t)) + 32*sin(82*t)*exp(-12*t))
    x = (.73*sin(spring+.71*sin(2.01*spring)) + .35*noise(t, 420, 4200))*exp(-8*t)
    x += .64*sin(phase(79+290*exp(-56*t)))*exp(-17*t)
    save("launch", tail(x, .29), 1.22)

    t = clock(.56)
    x = .64*noise(t, 800, 6500)*exp(-92*t)
    for i, hz in enumerate([369.99, 554.37, 739.99, 1108.73]):
        p = 2*np.pi*hz*t
        tone = sin(p + .52*sin(2*p)*exp(-26*t)) + .33*sin(2.012*p)
        x += .52*delay(tone*exp(-12*t), i*.067)
    save("switch", tail(x, .26), 1.06)


def encounters():
    t = clock(1.05)
    p = phase(72 + 236*t*t + 12*sin(44*t))
    gate = .57 + .43*tanh(6*sin(phase(6+44*t*t)))
    drill = tanh(1.8*sin(p + 4.8*sin(2.51*p)))
    drill += .34*noise(t, 660, 2940)
    x = .77*drill*gate*bell(t, .59, .37)*np.clip((.75-t)*15, 0, 1)
    x += .92*noise(t, 1190, 8100)*bell(t, .823, .126)
    x += .73*sin(phase(141-86*t))*bell(t, .81, .088)
    save("manifest", tail(x, .19), .97, .046, .105)

    t = clock(1.08)
    p = phase(121 + 245*bell(t, .175, .17) + 15*sin(73*t) + 7*noise(t, 20, 85))
    throat = tanh(1.36*sin(p + 3.85*sin(1.46*p))) + .24*noise(t, 630, 2200)
    ring = sin(3.04*p + 1.03*sin(2.48*p)) + .44*sin(6.77*p)
    cry = (.91*throat + .34*ring)*bell(t, .183, .231)
    x = cry + .46*delay(cry, .054) + .63*noise(t, 350, 7400)*exp(-43*t)
    for i in range(23):
        hz = RNG.uniform(1080, 6120)
        shard = sin(2*np.pi*hz*t)*exp(-RNG.uniform(24, 62)*t)
        x += .34*delay(shard, .29 + i*.027)
    save("erase", tail(x, .41, .75), 1.04, .002, .128)

    # Noise through moving vowel resonances, with a second breath crossing behind it.
    t = clock(2.20)
    lips = noise(t, 2950, 7900)
    wind = noise(t, 160, 670)
    low = noise(t, 580, 780) + .66*noise(t, 980, 1250)
    high = noise(t, 270, 360) + .78*noise(t, 2050, 2490)
    whisper = .43*lips*bell(t, .24, .144) + .27*wind*bell(t, .48, .34)
    whisper += .37*low*bell(t, .52, .176) + .29*high*bell(t, .73, .28)
    whisper += (.26*lips + .19*wind)*bell(t, 1.10, .087)
    whisper += (.33*low + .23*wind)*bell(t, 1.45, .223) + .19*high*bell(t, 1.64, .26)
    under = phase(83+17*sin(6*t) + 7*noise(t, 20, 120))
    whisper += .13*sin(under+2.45*sin(2.05*under))*bell(t, 1.42, .41)
    whisper *= .78 + .12*sin(32*t) + .1*sin(68*t)
    echo = .41*delay(whisper, .235)*(.74+.26*sin(23*t))
    pan = .65*sin(3.29*t)
    stereo = np.stack([tail(whisper*(1+s*pan)+echo*(1-s*pan), .39, 1.03)
                       for s in (-1, 1)], axis=1)
    save("ghost", stereo, 1.03, .118, .32)


if __name__ == "__main__":
    DEST.mkdir(parents=True, exist_ok=True)
    abilities()
    traversal()
    encounters()
