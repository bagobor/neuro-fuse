"""Rebuild the score and cues with Blender's Python and bundled NumPy.

    blender -b --factory-startup -P art/sound.py
"""
from pathlib import Path
import wave

import numpy as np
from numpy import exp, sin, tanh

OUT = Path(__file__).resolve().parents[1] / "assets" / "audio"
SR = 48000
TAU = 2 * np.pi
rng = np.random.default_rng(804)
STEP = 6400  # Sixteenth note at 112.5 BPM
BAR = 16 * STEP
N = BAR * 16


def clock(sec):
    return np.arange(round(SR * sec)) / SR


def pitch(midi):
    return 440 * 2 ** ((midi - 69) / 12)


def phase(hz):
    return TAU / SR * np.cumsum(hz)


def envelope(t, attack=.001, release=.02):
    return np.minimum(1, t / attack) * np.minimum(1, (t[-1] - t) / release)


def filter_band(x, low, high):
    f = np.fft.rfftfreq(len(x), 1 / SR)
    band = (1 - exp(-(f / low) ** 4)) / np.sqrt(1 + (f / high) ** 8)
    return np.fft.irfft(np.fft.rfft(x) * band, n=len(x))


def noise(t, low, high):
    x = filter_band(rng.normal(size=len(t)), low, high)
    return x / np.std(x)


def delay(x, sec):
    n = round(sec * SR)
    return np.pad(x, (n, 0))[:len(x)]


def space(x, length, wet, high=5000):
    """Diffuse reflections with a dark tail. Wrap the score's decay into bar one."""
    t = clock(length)
    ir = noise(t, 180, high) * exp(-6 * t / length) * np.minimum(1, t / .055)
    ir[:round(.015 * SR)] = 0
    ir /= np.linalg.norm(ir)
    n = N if len(x) == N else len(x) + len(ir)
    return x + wet * np.fft.irfft(np.fft.rfft(x, n) * np.fft.rfft(ir, n), n)[:len(x)]


def write(name, waveform, gain=1, peak=.85):
    x = tanh(waveform * gain)
    x *= peak / np.max(np.abs(x))
    with wave.open(str(OUT / f"{name}.wav"), "wb") as f:
        f.setparams((1 if x.ndim == 1 else 2, 2, SR, 0, "NONE", ""))
        f.writeframes(np.rint(x * 32767).astype("<i2").tobytes())
    print(f"{name:<8} {len(x)/SR:5.2f}s   RMS {10*np.log10(np.mean(x*x)):5.1f} dBFS   peak {20*np.log10(peak):4.1f} dBFS")


def kick():
    t = clock(.43)
    p = phase(47 + 122 * exp(-t * 57) + 347 * exp(-t * 296))
    thump = (sin(p) + .25 * sin(2*p) + .085 * sin(3*p)) * exp(-9*t)
    crack = noise(t, 1400, 6000) * exp(-t * 290)
    return tanh(2.8 * thump + .37 * crack) * envelope(t, .00025)


def snare():
    t = clock(.65)
    clap = sum(delay(noise(t, 940, 7300) * exp(-42*t), d) for d in (0, .012, .017))
    snap = noise(t, 350, 3300) * exp(-11*t)
    body = sin(phase(178 + 188 * exp(-t*87))) * exp(-t*25)
    x = tanh(1.65*body + .59*clap + .55*snap)
    return space(x, .47, .33) * envelope(t)


def bass(note, steps):
    t = clock(steps * STEP / SR)
    f = pitch(note)
    p = TAU * f * t + .4 * (1 - exp(-100*t))
    sub = .85 * sin(p)
    mod = (2.5 + 3.6 * exp(-22*t)) * sin(2*p + .35*sin(21*t))
    grind = sin(3*p + mod) + .48*sin(6.01*p - .3*mod) + .25*sin(11*p)
    grind = filter_band(tanh(2.3 * grind), 94, 1750)
    return (sub + .61 * grind * (.7 + .3*exp(-15*t))) * envelope(t, .002, .027)


def pad(note):
    t = clock(2.7)
    x = np.zeros_like(t)
    for detune in (-.009, -.003, .004, .007):
        p = TAU * pitch(note) * (1 + detune) * t + rng.uniform(0, TAU)
        x += sin(p) + .44*sin(2*p) + .35*sin(3*p) + .16*sin(5*p) + .11*sin(9*p)
    return .34 * x * envelope(t, .42, .78)


def glass(note, length=1.4):
    t = clock(length)
    p = TAU * pitch(note) * t
    x = sin(p + 1.45*sin(p * 2.002) * exp(-11*t)) + .4*sin(2.013*p)
    x += .24*sin(3.44*p) * exp(-7*t) + .15*sin(.503*p)
    return x * exp(-5*t / length) * envelope(t, .003)


def score():
    # Separate percussion and instruments so each kick can duck the bass and pads.
    beats, synth = (np.zeros((N, 2)) for _ in range(2))
    duck = np.ones(N)
    foot, clap = kick(), snare()
    tr = clock(1.15)
    crash = noise(tr, 4900, 14500) * exp(-tr*4) * envelope(tr)
    roots = [30, 30, 31, 30, 30, 30, 35, 31, 30, 30, 31, 30, 30, 30, 38, 31]
    riffs = (
        [(0, 3, 0), (3, 1, 0), (5, 2, 0), (7, 1, 12), (8, 3, 0), (11, 2, 0), (14, 2, 1)],
        [(0, 2, 0), (3, 2, 0), (6, 2, 7), (8, 2, 0), (10, 1, 0), (12, 2, 3), (15, 1, 0)],
        [(0, 5, 0), (5, 1, 0), (7, 3, 0), (11, 1, 12), (12, 3, 0)],
        [(0, 2, 0), (2, 1, 12), (4, 2, 0), (7, 1, 0), (8, 4, 0), (12, 2, 0), (14, 2, 6)],
    )
    for bar, root in enumerate(roots):
        def put(bus, step, x, vol, pan=0):
            at = (bar * BAR + round(step * STEP)) % N
            split = min(len(x), N - at)
            y = x[:, None] * vol * np.sqrt([1 - pan, 1 + pan])
            bus[at:at+split] += y[:split]
            if split < len(x):
                bus[:len(x)-split] += y[split:]

        stop = 12 if bar in (7, 15) else 16
        kicks = [0, 4, 8, 12] if bar < 8 else [0, 3, 6, 8, 12, 14]
        if bar % 4 == 3:
            kicks = [0, 6, 8, 11, 14]
        for k in kicks:
            if k >= stop:
                continue
            put(beats, k, foot, .77)
            # A 3 ms lookahead keeps the downbeat from clicking at the loop point.
            offsets = np.arange(-144, 14500)
            idx = (bar*BAR + k*STEP + offsets) % N
            duck[idx] *= 1 - .71 * exp(-abs(offsets) / 5100) * envelope(offsets + 144, 144, 2900)
        for k in [4, 12]:
            put(beats, k, clap, .43 if k < stop else .29)
        if bar % 4 == 0:
            put(beats, 0, crash, .076, .2)
        for k in range(stop):
            if k % 2 and bar < 8 and k not in (7, 15):
                continue
            offbeat = k % 4 == 2
            t = clock(.32 if offbeat else .10)
            hat = noise(t, 6200, 13500) * exp(-t * (22 if offbeat else 73))
            put(beats, k + .07*(k%2), hat * envelope(t), .095 if offbeat else .043,
                rng.uniform(-.52, .52))
        for k, width, delta in riffs[bar % 4]:
            if k < stop:
                put(synth, k, bass(root + delta, width), .61)
        for side in (-1, 1):
            for interval in (12, 19, 27 if bar % 4 != 2 else 28):
                put(synth, -.9, pad(root + interval), .058, .94*side)
        # A descending, detuned signal crosses the stereo field.
        if bar >= 4 and bar not in (7, 15):
            motif = [42, 54, 61, 55, 54, 49, 48, 43]
            for j, k in enumerate([0, 3, 6, 7, 10, 11, 13, 15]):
                if bar < 8 and j % 2:
                    continue
                tone = glass(motif[j] + (root - 30) + 12)
                pan = .47 * (-1)**j
                put(synth, k, tone, .148, pan)
                put(synth, k+3, tone, .047, -pan)
                put(synth, k+6, tone, .023, pan)
        if bar % 4 == 3:
            t = clock(1.2)
            rise = noise(t, 680, 4600) * (t / 1.2)**3 + .37*sin(phase(135+245*t**2))*t
            put(synth, 7, rise*envelope(t), .081)
            for k in range(4):
                put(beats, 14 + k*.50, clap[:4000]*envelope(clock(4000/SR), .001, .015),
                    .08 + k*.039, .29*(-1)**k)
        if bar in (0, 7, 15):
            for m in (78, 79):
                put(synth, 12, glass(m, 3.15), .087, .7*(-1)**m)
        if bar in (2, 6, 10, 14):
            # Inharmonic upward bends drift a semitone apart.
            t = clock(3.8)
            for side in (-1, 1):
                p = phase(363 + 11*side + 33*t + 4*sin(21*t))
                howl = (sin(p + 1.1*sin(2.012*p)) + .26*noise(t, 1200, 2900))
                put(synth, 1, howl * envelope(t, 2.72, 1.08), .069, .74*side)
    for c in (0, 1):
        x = synth[:, c]
        synth[:, c] = .75 * x + .25 * space(x, 1.22, .55, 3900)
    mix = beats + duck[:, None] * synth
    write("loop", mix, 1.18, .73)


def pulses():
    for name, length, base, n in (("fire", .33, 78, 1), ("burst", .81, 51, 4)):
        t = clock(length)
        x = np.zeros_like(t)
        for i in range(n):
            p = phase(base + (1350 - 185*i) * exp(-t*162) + 203 * exp(-t*34))
            core = (sin(p) + .41*sin(2*p) + .2*sin(3.04*p)) * exp(-t*5.8/length)
            zap = sin(phase(400+2470*exp(-t*62)) + 2*sin(2*p))*exp(-60*t)
            snap = .71*noise(t, 510, 11000)*exp(-t*66)
            grit = .36*noise(t, 190, 1750)*exp(-t*8.2/length)
            x += delay(tanh(1.6*core + .5*zap + snap + grit), .011*i)
        click = noise(t, 2000, 5400)*exp(-72*t)
        x += .28*delay(click, .066) + .22*delay(click, .085)
        chirp = phase(455 + 1520*exp(-29*t))
        x += .56*sin(chirp + .72*sin(3.2*chirp))*exp(-29*t)
        x += .35*noise(t, 1800, 9000)*exp(-42*t)
        x = space(x, .38, .21 if n == 1 else .4)
        write(name, x * envelope(t, .00035), .98 if n == 1 else .62)


def cues():
    t = clock(.15)
    x = noise(t, 3400, 8100) + .68*sin(phase(1630 + 2700*exp(-t*150)))
    x = x * exp(-67*t)
    write("hit", (x+.73*delay(x, .014))*envelope(t, .0003), 1.03, .72)

    t = clock(.85)
    p = phase(82 + 226*exp(-((t-.14)/.124)**2) + 21*sin(70*t) + 13*sin(121*t))
    throat = sin(p + 5.4*sin(1.47*p)) + .33*sin(4.03*p) + .37*noise(t, 680, 3200)
    scream = .68*filter_band(throat, 390, 1120) + filter_band(throat, 1470, 3200)
    stutter = np.where(sin(phase(16+42*t)) < -.42, .21, 1)
    x = tanh(1.6*scream) * stutter * exp(-3.55*t) + .64*sin(p*.5) * exp(-8*t)
    write("kill", space(x, .5, .38)*envelope(t), 1.18)

    t = clock(.51)
    p = phase(49+222*exp(-t*16))
    x = sin(p + 1.6*sin(1.52*p)) + .38*noise(t, 190, 1300)
    x += .33*sin(2.2*p) + .21*noise(t, 900, 6600)*exp(-t*30)
    write("hurt", tanh(x*2)*exp(-7*t)*envelope(t), 1.6)

    t = clock(.43)
    swell = exp(-((t-.09)/.095)**2)
    x = (.68*noise(t, 110, 720) + .31*noise(t, 1100, 5600))*swell
    x += .61*sin(phase(63+640*exp(-t*22))) * exp(-t*9)
    write("dash", space(x, .23, .23)*envelope(t, .025), .88)

    t = clock(.59)
    x = sum(delay(glass(m, .59), i*.047) for i, m in enumerate([78, 85, 90]))
    write("pickup", space(x, .32, .22)*envelope(t, .001, .075), .71, .78)

    t = clock(1.02)
    p = phase(54 + 51*exp(-((t-.34)/.15)**2))
    x = .64*sin(p + 2.3*sin(3.05*p)) + .32*noise(t, 290, 1600)
    x += .27*sin(6.02*p + .69*sin(151*t))
    x = tanh(x*1.4) * exp(-((t-.34)/.22)**2)
    write("spawn", space(x, .88, .60)*envelope(t, .01), 1.03)

    t = clock(.62)
    p = phase(280 + 1460*t*t)
    x = sin(p + 1.1*sin(2*p)) + .34*sin(1.06*p) + .3*noise(t, 750, 3300)
    x *= (.69+.31*sin(89*t))*exp(-((t-.31)/.22)**2)
    write("warning", space(x, .46, .29)*envelope(t), .87)

    t = clock(3.4)
    x = np.zeros_like(t)
    for i, m in enumerate([54, 61, 66, 69, 73, 78]):
        x += delay(glass(m, 3.4), .116*i)
    x += 1.75 * sin(TAU*pitch(30)*t)*exp(-t*1.45)
    write("win", space(x, 1.86, .59)*envelope(t, .02, .51), .54)

    t = clock(3.1)
    p = phase(27+98*exp(-2*t) + 3.2*sin(17*t))
    x = .7*sin(p) + .31*sin(2.1*p) + .23*sin(3*p+4*sin(2*p))
    x += .15*noise(t, 250, 1100)*exp(-t*1.3)
    x += .22*sin(TAU*493*t)*envelope(t, .7, 1.1)
    write("lose", space(x*exp(-t*.93), 1.35, .53)*envelope(t, .017, .43), 1.16)


def cinematic(name, duration):
    """Score one camera move, with the reveal at 70% of the shot."""
    t = clock(duration)
    reveal = duration * .70
    mix = np.zeros((len(t), 2))

    def add(start, x, level, pan=0):
        offset = round(start * SR)
        dest = mix[offset:offset+len(x)]
        dest += x[:len(dest), None] * level * np.sqrt([1-pan, 1+pan])

    def boom(start, note, level):
        s = clock(2.8)
        p = phase(pitch(note) + 83*exp(-s*27) + 19*exp(-s*3))
        x = tanh(1.5*sin(p) + .6*sin(2*p) + .3*sin(3*p))*exp(-s*1.85)
        x += (.47*noise(s, 100, 640) + .31*noise(s, 1500, 5900))*exp(-s*17)
        add(start, x*envelope(s, .003), level)

    # A rising air pressure sound breaks just before the reveal.
    pre = clock(reveal - .14)
    ramp = (pre/pre[-1])**3 * envelope(pre, .06, .075)
    for side in (-1, 1):
        air = noise(t, 65, 260)*.75 + noise(t, 360, 1940)*.25
        add(0, air*(.53 + .22*sin(3*t + side)), .115, side)
        sweep = noise(pre, 280, 2750) + .32*noise(pre, 4800, 10400)
        add(0, sweep*ramp, .17, side)
        add(reveal, noise(pre, 80, 580)*exp(-pre*1.8)*envelope(pre), .26, side)
    boom(reveal, 30, .89)

    if name == "intro":
        # Two pulses per heartbeat, then a gate opening across the stereo field.
        for i, start in enumerate([.16, 1.81, 3.20, 4.32, 5.18, 5.89, 6.38]):
            boom(start, 34, .41 - .029*i)
            boom(start+.193, 39, .18)
        for i in range(12):
            start = .58 + i*.479
            add(start, glass([78, 73, 79, 66][i%4], 2.1), .14, .54*(-1)**i)
            add(start+.228, glass(90+i%2, .24), .047, -.77*(-1)**i)
        for side in (-1, 1):
            p = phase(89 + 2*side + .86*pre**2 + 1.8*sin(pre*8))
            chord = sin(p + 3*ramp*sin(2.01*p)) + .54*sin(3*p + 1.2*sin(4*p))
            add(0, chord*ramp**.5, .26, .77*side)
            add(reveal+.086, glass(54 + 7*(side+1), 3.7), .25, .42*side)
    elif name == "descent":
        # Several dropping tones and high echoes imply successive shafts.
        for i, rate in enumerate([97, 144, 193, 285, 387, 589]):
            p = phase(rate*2**(-pre/4.25) + .9*sin(pre*4))
            fall = sin(p + .43*sin(1.5*p)) * envelope(pre, .55+i*.4, .52)
            add(0, fall, .114, .71*(-1)**i)
        for i, start in enumerate([.12, .97, 2.51, 4.07, 5.62]):
            s = clock(2.8)
            p = phase([938, 698, 476, 338, 467][i] + 17*exp(-s*42))
            ping = (sin(p) + .34*sin(2.014*p))*exp(-s*4.9)*envelope(s, .009)
            for j in range(5):
                add(start + j*.286, ping, .24*.63**j, .6*(-1)**(i+j))
        for i in range(40):
            s = clock(.32)
            p = phase(rng.uniform(400, 1700)*(1-.55*exp(-s*90)))
            drop = sin(p)*exp(-22*s)*envelope(s, .003)
            add(rng.uniform(.23, 7), drop, rng.uniform(.03, .09), rng.uniform(-1, 1))
        add(reveal, pad(37), .26)
    else:
        # Rough vowel resonances open into a low, detuned chord.
        for side in (-1, 1):
            p = phase(74 + 3*side + 9*sin(3*t) + 2.2*t)
            growl = tanh(2*sin(p + 3.9*sin(p*1.49))) + .31*noise(t, 300, 4700)
            voice = 1.6*filter_band(growl, 510, 860) + filter_band(growl, 1410, 2170)
            chops = .58 + .42*tanh(5*sin(phase(3 + t**2)))
            dread = .28*exp(-((t-1.5)/.8)**2) + .5*exp(-((t-4)/1.28)**2)
            add(0, voice*chops*dread, .83, .76*side)
            add(reveal, voice*exp(-t*1.22)*envelope(t, .028), .88, .76*side)
        for i, start in enumerate([.10, .61, 1.68, 2.36, 2.88, 3.34, 3.73, 4.12, 4.49, 4.77, 5.03]):
            boom(start, 30 if i%2 else 36, .41)
            add(start, glass(65+i%2, .85), .19, .51*(-1)**i)
        for m in (30, 36, 42, 49):
            add(reveal, pad(m), .22)

    for c in (0, 1):
        mix[:, c] = space(mix[:, c], 2.45, .53, 4400)
    write(name, mix*envelope(t, .072, .94)[:, None], 1.28, .84)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    score()
    pulses()
    cues()
    # Keep the stereo cinematics under 3.4 MB together.
    SR = 32000
    cinematic("intro", 10)
    cinematic("descent", 8)
    cinematic("core", 8)
