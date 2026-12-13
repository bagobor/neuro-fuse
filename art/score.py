"""Render the chapter scores and encounter signals.

    blender -b --factory-startup -P art/score.py
"""
from pathlib import Path
import wave

import numpy as np
from numpy import exp, sin, tanh

RATE = 32000
TAU = 2*np.pi
OUT = Path(__file__).resolve().parents[1] / "assets" / "audio"
rng = np.random.default_rng(31721)


def time(seconds):
    return np.arange(round(RATE * seconds)) / RATE


def pitch(note):
    return 440 * 2**((note-69)/12)


def phase(freq):
    return np.cumsum(freq) * (TAU / RATE)


def fade(t, attack=.001, release=.018):
    return np.minimum(1, t/attack)*np.minimum(1, (t[-1]-t)/release)


def band(x, lo, hi):
    f = np.fft.rfftfreq(len(x), 1/RATE)
    h = (1-exp(-(f/lo)**5)) / np.sqrt(1+(f/hi)**10)
    return np.fft.irfft(np.fft.rfft(x)*h, len(x))


def air(t, lo, hi):
    x = band(rng.normal(size=len(t)), lo, hi)
    return x / x.std()


def room(x, seconds, wet, loop=False):
    t = time(seconds)
    ir = air(t, 240, 4250)*exp(-6*t/seconds)*fade(t, .056)
    ir[:380] = 0
    ir /= np.linalg.norm(ir)
    # Circular convolution carries the last chord back into the first bar.
    n = len(x) if loop else len(x)+len(ir)
    tail = np.fft.irfft(np.fft.rfft(x, n)*np.fft.rfft(ir, n), n)
    return x + wet*tail[:len(x)]


def write(name, mix):
    if mix.ndim == 2:
        # Match loop.wav's -9.6 dBFS RMS and -2.7 dBFS peak.
        mix -= mix.mean(axis=0)
        lo, hi = 0., 15.
        for _ in range(14):
            gain = (lo+hi)/2
            if np.mean(tanh(gain*mix[::7])**2)*.73**2 < 10**(-.96):
                lo = gain
            else:
                hi = gain
        y = .73*tanh(mix*gain)
    else:
        y = tanh(mix)
        y *= .84/np.max(np.abs(y))
    with wave.open(str(OUT / f"{name}.wav"), "wb") as f:
        f.setparams((y.ndim, 2, RATE, 0, "NONE", ""))
        f.writeframes(np.rint(y * 32767).astype("<i2").tobytes())
    print(f"{name:<8} {len(y)/RATE:5.2f} s   RMS {10*np.log10(np.mean(y*y)):5.1f} dBFS")


class Track:
    def __init__(self, seconds):
        self.data = np.zeros((round(seconds*RATE), 2))

    def put(self, start, x, gain, pan=0):
        i = round(start*RATE) % len(self.data)
        n = min(len(x), len(self.data)-i)
        values = x[:, None] * gain * np.sqrt([1-pan, 1+pan])
        self.data[i:i+n] += values[:n]
        self.data[:len(x)-n] += values[n:]

    def reverb(self, length, wet):
        for c in (0, 1):
            self.data[:, c] = room(self.data[:, c], length, wet, True)


def metal(note, length, ratios=(1, 2.032, 2.74, 4.19, 5.093)):
    t = time(length)
    p = TAU*pitch(note)*t
    x = sum(sin(p*r)*exp(-(4+i)*t/length)/(1+.52*i) for i, r in enumerate(ratios))
    return (x+.48*air(t, 1750, 9500)*exp(-t*95))*fade(t, .00045)


def dread():
    score = Track(32)
    # Overlapping pressure waves and bowed harmonics drift out of tune.
    for i, note in enumerate([30, 30, 31, 30, 24, 30, 29, 30]):
        t = time(9.4)
        p = phase(pitch(note)+.37*sin(1.82*t+i))
        sub = sin(p)+.27*sin(2.012*p)+.19*sin(3.01*p+.66*sin(3*t))
        score.put(i*4-1.6, sub*fade(t, 3.85, 4.1), .32)
        for side in (-1, 1):
            whisper = .42*air(t, 175, 490) + .12*air(t, 1290, 5800)
            s = phase(pitch(54+i%3)+side*1.27+3.1*sin(1.1*t+i))
            haze = sin(s+.56*sin(3.01*s)) + .39*sin(2.96*s)
            x = (whisper+.35*haze)*(.61+.23*sin(1.68*t+side))
            score.put(i*4-.85, x*fade(t, 3.6, 4.2), .15, .85*side)
    for start, note, strength in [(1.62, 78, .11), (3.7, 72, .095), (8.15, 49, .14),
                                  (14.3, 79, .086), (14.98, 78, .1), (21.55, 66, .094),
                                  (23.73, 54, .12), (27.4, 43, .13), (30.75, 73, .078)]:
        ping = metal(note, 4.4)
        score.put(start, ping, strength, .54*(-1)**note)
        score.put(start+.68, ping, strength*.48, -.72*(-1)**note)
        score.put(start-4.4, ping[::-1], strength*.33)
    for start in (5.6, 11.33, 18.89, 26.8):
        t = time(3.1)
        p = phase(139+31*t+4.7*sin(21*t)+1.8*air(t, 16, 44))
        cry = sin(p+1.97*sin(2.17*p))+.74*air(t, 690, 2100)
        score.put(start, cry*fade(t, 2.4, .7), .065, rng.uniform(-.83, .83))
        for j in range(2):
            p = phase(63+78*exp(-25*t))
            score.put(start+2.5+.225*j, sin(p)*exp(-8*t)*fade(t), .35-.11*j)
    score.reverb(3.85, .81)
    write("dread", score.data)


def drum(base, decay, noise_amount):
    t = time(.42)
    p = phase(base + 154*exp(-56*t) + 481*exp(-290*t))
    x = (sin(p)+.24*sin(2*p))*exp(-decay*t)
    x += noise_amount*air(t, 1060, 9600)*exp(-3.6*decay*t)
    return tanh(2.2*x)*fade(t, .0004)


def foundry():
    beat, machinery = Track(30), Track(30)
    step = 60/128/4
    kick = drum(51, 10.8, .19)
    iron = metal(54, .32, (1, 1.59, 2.21, 3.89, 6.24, 9.2))
    t = time(.54)
    blow = (air(t, 1330, 6900)*.48+air(t, 230, 1100)*.39)*exp(-t*10)*fade(t)
    # Each cell holds a timing offset, note length and pitch interval.
    cells = (
        [(0, 2, 0), (3, 2, 0), (6, 1, 12), (7, 2, 7), (10, 3, 0), (14, 2, 3)],
        [(0, 3, 0), (4, 1, 12), (6, 2, 0), (9, 2, 0), (11, 2, 6), (14, 1, 7)],
        [(0, 2, 0), (3, 2, 7), (6, 2, 0), (8, 1, 12), (10, 2, 0), (13, 3, 0)],
        [(0, 2, 0), (2, 1, 0), (5, 3, 5), (9, 3, 0), (12, 1, 6), (15, 1, 6)],
    )
    for b, root in enumerate([26, 26, 29, 26, 26, 26, 24, 25, 26, 26, 29, 31, 26, 26, 33, 27]):
        bar = 16*b*step
        thin = b in (8, 9)
        kicks = (0, 4, 8, 12) if b%2 == 0 else (0, 4, 7, 10, 12, 15)
        for k in ((0, 10) if thin else kicks):
            beat.put(bar+k*step, kick, .68 if k%4 == 0 else .51)
        for k in [3, 6, 7, 11, 14]:
            beat.put(bar+step*(k+.09*(k%2)), iron, .17 if k%2 else .09, .46*(-1)**k)
        # The pump's inlet and exhaust trade places every second bar.
        for i, k in enumerate((2, 6, 10, 14)):
            hiss = blow[::-1] if i%2 == 0 else blow
            machinery.put(bar+(k-3.9*(i%2 == 0))*step, hiss, .32 if thin else .19,
                          .94*(-1)**(i+b))
        for k in (4, 12):
            beat.put(bar+k*step, blow, .34)
            beat.put(bar+k*step, metal(47, .52), .32)
        for k in range(16):
            if thin and k%4 != 2:
                continue
            t = time(.22)
            accent = k%4 == 2
            hat = air(t, 5450, 12600)*exp(-t*(24 if accent else 94))*fade(t)
            beat.put(bar+(k+.09*(k%2))*step, hat, .102 if accent else .046, .57*(-1)**k)
        if not thin:
            for k, size, delta in cells[b%4]:
                t = time(size*step)
                p = phase(pitch(root+delta)*(1+.18*exp(-t*66)))
                bite = 1.6+3.1*exp(-21*t)
                pulse = tanh(1.9*sin(2*p+bite*sin(3*p)))
                body = .89*sin(p)+.31*sin(2*p)+.44*band(pulse, 93, 1180)
                machinery.put(bar+k*step, body*fade(t, .005, .029), .49)
        if b >= 4:
            for i, k in enumerate((2, 5, 7, 10, 13)):
                keys = [0, 7, 3, 12, 13] if b%2 == 0 else [12, 7, 6, 3, 0]
                ping = metal(root+24+keys[i], .91, (1, 2.01, 3.17, 4.99))
                machinery.put(bar+k*step, ping, .13, .53*(-1)**i)
                machinery.put(bar+(k+3)*step, ping, .058, -.53*(-1)**i)
        if b%4 == 3:
            t = time(8*step)
            vent = air(t, 540, 4580)*fade(t, t[-1], .087)
            machinery.put(bar+8*step, vent, .13)
            for i in range(6):
                beat.put(bar+(13+i*.5)*step, iron, .065+.022*i, -.65+.23*i)
    machinery.reverb(1.22, .24)
    write("foundry", beat.data+machinery.data)


def choir(note, length, side):
    # Stack detuned partials around the formants of a sustained open vowel.
    t = time(length)
    f = pitch(note)
    p = phase(f*(1+.004*side+.007*sin(t*33+side)+.004*sin(t*7)))
    x = np.zeros_like(t)
    for i in range(1, 19):
        weight = .48/i + .46*exp(-((i*f-725)/143)**2)
        weight += .22*exp(-((i*f-1170)/170)**2) + .067*exp(-((i*f-2440)/310)**2)
        x += weight*sin(i*p+side*i*.23)
    return x*fade(t, .24, .42)


def chug(note, length, detune):
    t = time(length)
    p = phase(pitch(note)*(1+detune+.12*exp(-t*96)))
    pluck = sin(2*p)+.82*sin(3*p)+.35*sin(4.02*p)+.24*sin(7*p)
    string = tanh(pluck*3.6+1.02*sin(13*p)*exp(-37*t))
    grit = band(string, 104, 2970) + .13*air(t, 440, 4700)*exp(-t*25)
    return (grit+.76*sin(p))*(.76+.24*exp(-t*7))*fade(t, .0015, .022)


def throne():
    drums, riffs, voices = Track(36), Track(36), Track(36)
    step = 60/160/4
    kick = drum(57, 16, .52)
    t = time(.56)
    snare = drum(188, 21, .5)
    snap = air(t, 700, 7900)*exp(-t*13)*fade(t)
    t = time(1.45)
    crash = (air(t, 4750, 11400)+.32*air(t, 1600, 3600))*exp(-t*3.15)*fade(t)
    # Alternate sixteenth-note runs with held tritones and an exposed choir.
    roots = [25, 25, 26, 25, 25, 25, 28, 26, 33, 31, 26, 25,
             30, 30, 26, 26, 25, 28, 33, 31, 25, 25, 26, 31]
    patterns = (
        [(0, 2, 0), (2, 1, 0), (3, 2, 0), (6, 2, 7), (8, 3, 0), (12, 1, 0), (13, 3, 1)],
        [(0, 2, 0), (3, 2, 0), (5, 1, 12), (6, 2, 0), (8, 4, 6), (12, 2, 5), (14, 2, 1)],
        [(0, 4, 0), (4, 1, 0), (5, 1, 0), (6, 1, 0), (7, 1, 0), (8, 3, 3), (11, 5, 7)],
        [(0, 3, 0), (3, 3, 0), (6, 2, 0), (8, 2, 7), (10, 2, 6), (12, 2, 3), (14, 2, 1)],
    )
    for b, root in enumerate(roots):
        start = b*16*step
        quiet = 12 <= b < 16
        hits = [(0, 8, 0), (12, 4, 0)] if quiet else patterns[b%4]
        if b%4 == 0 or b == 15:
            drums.put(start, crash, .137, .31)
        for k, width, interval in hits:
            if k%4 != 0 or k%8 == 0:
                drums.put(start+k*step, kick, .74)
            if quiet and b in (12, 13):
                continue
            for side in (-1, 1):
                riff = chug(root+interval, step*width, side*.0041)
                riffs.put(start+k*step, riff, .285, .89*side)
        for k in ((8,) if quiet or b<4 else (4, 12)):
            drums.put(start+k*step, snare, .43)
            drums.put(start+k*step, snap, .51)
        if not quiet:
            for k in range(0, 16, 2):
                drums.put(start+k*step, crash[:8000]*fade(time(.25)), .052, -.51*(-1)**(k//2))
        if b%4 == 3:
            for i in range(4):
                drums.put(start+(12+i)*step, drum(147-21*i, 16, .19), .48, -.52+.31*i)
        if b >= 4 or b%2 == 0:
            for i, interval in enumerate((12, 19, 24, 27 if root!=26 else 28)):
                for side in (-1, 1):
                    voice = choir(root+interval, 2.05, side)
                    voices.put(start-.18+.015*i, voice, .088 if quiet else .058, .82*side)
        if b >= 16:
            for k, interval in enumerate((12, 19, 24, 27, 31, 27, 24, 19)):
                t = time(step*3.7)
                p = TAU*t*pitch(root+interval+12)
                lead = tanh(sin(p)+.44*sin(2.01*p)+.31*sin(5*p))*fade(t, .015, .17)
                voices.put(start+2*k*step, lead, .14, .61*(-1)**k)
    voices.reverb(2.77, .48)
    write("throne", drums.data+riffs.data+voices.data)


def signals():
    t = time(1.10)
    p = phase(379+19*t**2)
    alarm = tanh(1.7*sin(p)+.83*sin(1.064*p)+.52*sin(2.01*p))
    gate = .53+.47*tanh(9*sin(phase(2.5+1.7*t)+.54))
    x = alarm*gate*(.64+.46*t)+.38*sin(phase(73+94*t**2))
    x += .42*air(t, 340, 4200)*t**2
    write("surge", room(x, .27, .18)*fade(t, .018, .071))

    for name, length, notes, stride in (("shard", .65, (93, 85, 90, 102, 97), .036),
                                       ("chime", 1.4, (66, 73, 78, 82, 85, 90), .092)):
        t = time(length)
        x = np.zeros_like(t)
        for i, note in enumerate(notes):
            bell = metal(note, length, (1, 2.007, 3.005, 4.003))
            offset = round(i*stride*RATE)
            x[offset:] += .42*bell[:len(t)-offset]
        if name == "shard":
            x += .51*air(t, 1680, 11400)*exp(-t*29)
        else:
            x += .46*sin(TAU*pitch(54)*t)*fade(t, .22, .91)
        write(name, room(x, length*.71, .37)*fade(t, .001, .11))


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    dread()
    foundry()
    throne()
    signals()
