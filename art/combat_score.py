"""Render the original action, pressure and exploration pieces in Blender.

    blender -b --factory-startup --python-exit-code 1 -P art/combat_score.py

Each action/rush pair starts on the same downbeat, on an exact 48-second cycle.
A score written in sixteenths keeps even the 140 BPM grid sample-accurate.
"""
from functools import lru_cache
from pathlib import Path
import runpy
import wave

import numpy as np
from numpy import exp, sin, tanh

S = runpy.run_path(str(Path(__file__).with_name("score.py")))
Track, SR, OUT, TAU = (S[k] for k in ("Track", "RATE", "OUT", "TAU"))
clock, phase, pitch, fade, room = (S[k] for k in ("time", "phase", "pitch", "fade", "room"))
LENGTH = 48
rng = np.random.default_rng(2186)
ROOTS = (30, 26, 25)
BPM = (120, 140, 160)


def eq(x, hz, response, factor=1):
    n = 1 << (len(x)+256).bit_length()
    f = np.fft.rfftfreq(n, 1/(SR*factor))
    h = np.interp(f, hz, response)
    return np.fft.irfft(np.fft.rfft(x, n)*h, n)[:len(x)]


def noise(t, low, high):
    y = eq(rng.normal(size=len(t)), [0, low*.78, low, high, high*1.32], [0, 0, 1, 1, 0])
    return y / y.std()


def bounce(name, x, target):
    """Use a soft ceiling on each bus so independently faded stems retain dynamics."""
    x -= x.mean(axis=0)
    lo, hi = 0., 24.
    for _ in range(16):
        drive = (hi+lo)/2
        if .86**2*np.mean(tanh(x[::11]*drive)**2) < 10**(target/10):
            lo = drive
        else:
            hi = drive
    y = .86*tanh(x*drive)
    with wave.open(str(OUT / (name+".wav")), "wb") as wav:
        wav.setparams((2, 2, SR, 0, "NONE", ""))
        wav.writeframes(np.rint(y*32767).astype("<i2").tobytes())
    print(f"{name:16} {len(y)/SR:.3f} s   {10*np.log10(np.mean(y*y)):.2f} dBFS", flush=True)


@lru_cache(None)
def guitar(note, frames, side, open_chord):
    """Two plucked strings through an oversampled preamp and a closed cabinet."""
    t = np.arange(frames*2)/(SR*2)
    f = pitch(note+12)*(1+.0038*side)
    vibrato = .004*sin(31*t+side)*np.minimum(1, t*4)
    p = phase(f*(1+.037*exp(-86*t)+vibrato))/2
    damp = 2.3 if open_chord else 8.2
    pluck = np.zeros_like(t)
    for i in range(1, 11):
        weight = sin(i*.52)*sin(i*(.245+.023*side))/(i**.84)
        wavelet = sin(p*i*(1+.000021*i*i)+.28*side)
        wavelet += (.74 if open_chord else .36)*sin(p*i*(1.499+.001*side)+.31)
        pluck += weight*wavelet*exp(-t*i*.21)
    attack = rng.normal(size=len(t))*(.14*exp(-t*86)+.009)
    pluck += .32*sin(p)+.27*sin(2.017*p)+.16*sin(3.98*p)+attack
    pluck *= exp(-damp*t) if not open_chord else .75+.25*exp(-damp*t)
    pre = eq(pluck, [0, 57, 149, 650, 1470, 3500, 7200], [0, .19, .88, 1.12, 1.71, .98, .13], 2)
    tube = tanh(16*pre+.11)-.108
    drive = eq(tube, [0, 90, 670, 1200, 4000, 7000], [0, .36, .81, 1.82, 1.46, .41], 2)
    tube = tanh(2.35*drive+.17*drive**2)
    driver = eq(tube, [0, 58, 78, 111, 210, 380, 667, 990, 1520, 2050, 2610, 3180, 3900, 5540, 7410],
                [0, .06, .74, 1.24, .79, .29, .41, .67, 1.04, 1.64, .86, 1.86, .92, .16, 0], 2)
    if not open_chord:
        driver *= exp(-5.1*t)
    dry = driver[::2] * fade(t[::2], .00078, .031 if open_chord else .013)
    return dry


@lru_cache(None)
def bass(note, frames, level, slide):
    t = np.arange(frames)/SR
    f = pitch(note)
    p = phase(f*(1+.073*exp(-96*t)+slide*exp(-31*t)))
    growl = (1.2, 2.5, 1.57)[level] + 2.6*exp(-t*20)
    mid = tanh(2.15*sin(2*p+growl*sin(3*p+.23*sin(33*t)))+.69*sin(4.01*p))
    mid = eq(mid, [0, 86, 164, 442, 1246, 3380], [0, .11, 1, 1.1, .58, 0])
    sub = sin(p)+.26*sin(2*p)+.145*sin(3*p)
    return (.88*sub+.48*mid)*fade(t, .0028, .021)


@lru_cache(None)
def kick(variant):
    t = clock(.39)
    p = phase(48+variant*1.4+126*exp(-43*t)+485*exp(-311*t))
    skin = sin(p)+.17*sin(2*p)+.095*sin(3*p)
    click = .76*noise(t, 1900, 6900)*exp(-242*t)+.34*noise(t, 350, 1570)*exp(-91*t)
    return tanh(2.13*skin*exp(-12*t)+click)*fade(t, .00022, .047)


@lru_cache(None)
def snare(variant):
    t = clock(.71)
    p = phase(186+variant*3+97*exp(-98*t))
    shell = (sin(p)+.36*sin(1.61*p)+.28*sin(2.37*p))*exp(-t*19)
    strings = noise(t, 1040, 8980)*exp(-14*t)
    crack = noise(t, 540, 3020)*exp(-34*t) + .61*noise(t, 3800, 11800)*exp(-89*t)
    x = tanh(1.5*shell+.57*strings+.59*crack)
    return room(x, .43, .39)*fade(t, .0003, .07)


@lru_cache(None)
def cymbal(decay, variant):
    t = clock(4.65/decay)
    modes = [3177, 3693, 4532, 5801, 6833, 8201, 9567]
    ring = sum(sin(TAU*t*f*(1+.008*variant)+.51*sin(32*t)) for f in modes)
    splash = noise(t, 4750, 13700)+.38*noise(t, 1790, 3920)
    x = (.092*ring+.72*splash)*exp(-t*decay)
    return x*fade(t, .00045, min(.08, t[-1]*.3))


@lru_cache(None)
def tom(note):
    t = clock(.75)
    p = phase(pitch(note)+78*exp(-31*t))
    x = (sin(p)+.29*sin(1.52*p))*exp(-7*t) + .36*noise(t, 660, 5790)*exp(-50*t)
    return room(tanh(1.68*x), .51, .26)*fade(t)


@lru_cache(None)
def pipe(note):
    t = clock(.84)
    p = TAU*t*pitch(note)
    modal = sum(sin(r*p)*exp(-t*(7+.78*r))/(r**.52) for r in (1, 1.79, 3.33, 5.6, 8.61, 11.16))
    return room(modal+.54*noise(t, 1200, 9000)*exp(-t*81), .51, .33)*fade(t, .0004)


@lru_cache(None)
def lead(note, frames, style):
    t = np.arange(frames)/SR
    p = phase(pitch(note)*(.974*exp(-65*t)+1-exp(-65*t)+.005*sin(32*t)))
    if style == 0:
        x = sin(p+1.37*sin(2.009*p)*exp(-9*t))+.31*sin(2.008*p)+.25*sin(.502*p)
        x += .24*sin(3.019*p)*exp(-6*t)
    elif style == 1:
        x = tanh(sin(p)+.58*sin(2.01*p)+.42*sin(3*p)+.21*sin(6.033*p))
        x += .32*sin(.5*p+.8*sin(2*p))
    else:
        x = .44*sin(p)+.38*sin(1.009*p)+.31*sin(.992*p)
        x += .28*sin(2.01*p)+.17*sin(3*p)+.16*sin(4.021*p)
    return x*(.66+.34*exp(-7*t))*fade(t, .008, min(.211, .27*t[-1]))


@lru_cache(None)
def pad(note, frames, side, choir):
    t = np.arange(frames)/SR
    hz = pitch(note)
    p = phase(hz*(1+.0049*side+.0051*sin(31*t+side)+.0024*sin(8*t)))
    if choir:
        x = np.zeros_like(t)
        lift = .5+.5*sin(3.51*t+side)
        for i in range(1, 17):
            body = .34/i + .37*exp(-((i*hz-685)/175)**2) + .19*exp(-((i*hz-1170)/203)**2)
            dark = .37/i + .31*exp(-((i*hz-403)/137)**2) + .21*exp(-((i*hz-850)/219)**2)
            x += (body*lift + dark*(1-lift))*sin(i*p+side*.17*i)
        x += .052*noise(t, 413, 3090)
    else:
        x = sin(p)+.44*sin(2*p+.41*sin(4*t))+.23*sin(3*p)+.112*sin(5*p)
    return x*fade(t, min(.312, .25*t[-1]), .411)


def impact():
    t = clock(2.32)
    p = phase(43+227*exp(-t*37)+27*exp(-t*5))
    boom = (sin(p)+.38*sin(2*p))*exp(-3.4*t)+noise(t, 79, 1060)*.45*exp(-11*t)
    return room(tanh(1.78*boom), 1.92, .58)*fade(t, .0005, .39)


def rise(seconds):
    t = clock(seconds)
    p = phase(69+203*(t/seconds)**3)
    x = noise(t, 330, 4760)+.64*sin(p+1.13*sin(2.02*p))
    return x*(t/seconds)**2*fade(t, .19, .034)


# One bar per row. Hex digits are semitone offsets from the chord root.
# Dashes let the strings ring out. A dot lifts the fretting hand.
RIFFS = {
    "ice":     "0--. .00. 7-.0 .13.",
    "frost":   "0.0- .0.7 0-.. 6-5.",
    "hunt":    "0..0 -.0- ..00 .7-.",
    "fang":    "00.0 00.0 3-7- 6-1.",
    "press":   "0-.0 ..0- .00- .6.7",
    "wheel":   "0.0. 0-.. 00.3 .70.",
    "grind":   "0..0 .0-. 0-57 .600",
    "piston":  "0-00 .0-0 0.0- 3.1.",
    "march":   "0--. 00.0 --.0 1--.",
    "blast":   "000. 00.0 00.3 .710",
    "gallop":  "0.00 0.00 0.00 7-6-",
    "rift":    "0-.. 0-.. 00.0 -1.0",
    "tower":   "0--- ---- 0-.0 --..",
    "wide":    "0--- --.0 -0-- .7-.",
    "rise":    "0--- .0-7 ---- .0..",
    "fall":    "0-.. 7--- 0--- ----",
    "hold":    "0--- ---- ---- --..",
    "hollow":  "0--- .... .... 7-..",
    "pull":    "0-.. 0-.. 0.0. 0000",
    "cut":     "0--. .00. 7-.. ....",
}

# Sections change the drum kit, layers, register and density. The foundation
# and pressure part read the same chord changes and attack positions.
CHARTS = [
    [
        ("verse", [0, 0, 1, 0], "ice frost hunt fang"),
        ("drive", [0, 3, 5, 1], "ice hunt frost cut"),
        ("hook", [0, 8, 3, 10], "wide tower rise fall"),
        ("mist", [5, 8, 1, 7], "hold hollow hold pull"),
        ("hook", [0, 8, 3, 10], "tower wide fall rise"),
        ("drive", [0, 1, 5, 7], "fang hunt ice cut"),
    ],
    [
        ("verse", [0, 0, 1, 0, 6, 1, 0], "press wheel grind piston wheel press cut"),
        ("hook", [0, 8, 3, 10], "press tower wheel wide"),
        ("mist", [8, 1, 7], "hollow hold pull"),
        ("drive", [0, 0, 3, 0, 1, 5, 6], "piston grind press grind press wheel cut"),
        ("hook", [0, 8, 3, 10], "wheel rise press fall"),
        ("drive", [1, 6, 7], "piston grind cut"),
    ],
    [
        ("verse", [0, 0, 8, 7], "march rift march cut"),
        ("drive", [0, 3, 1, 7], "gallop blast gallop pull"),
        ("hook", [0, 8, 3, 10, 0, 8, 3, 7], "wide rise tower fall gallop wide rise cut"),
        ("mist", [5, 8, 1, 0], "hold hollow hold tower"),
        ("verse", [0, 1, 8, 7], "rift march blast pull"),
        ("hook", [0, 8, 3, 10, 0, 8, 3, 7], "wide gallop march rise blast gallop tower cut"),
    ],
]

# The exposed upper melody returns as a distorted octave answer in the last act.
HOOK = [
    [(0, 0, 3), (3, 7, 3), (6, 12, 6), (13, 10, 3)],
    [(0, 8, 7), (8, 7, 3), (11, 3, 5)],
    [(0, 3, 3), (3, 7, 3), (6, 10, 4), (10, 12, 4), (14, 15, 2)],
    [(0, 14, 6), (6, 10, 4), (10, 7, 3), (13, 5, 3)],
    [(0, 0, 3), (3, 7, 3), (6, 12, 7), (13, 15, 3)],
    [(0, 17, 5), (5, 15, 3), (8, 12, 3), (11, 8, 4)],
    [(0, 10, 3), (3, 12, 3), (6, 15, 4), (10, 19, 6)],
    [(0, 14, 7), (7, 11, 5), (12, 7, 4)],
]


def notes(pattern):
    line = RIFFS[pattern].replace(" ", "")
    assert len(line) == 16
    for i, value in enumerate(line):
        if value not in ".-":
            end = i+1
            while end < 16 and line[end] == "-":
                end += 1
            yield i, int(value, 16), end-i


class Song:
    def __init__(self, level):
        self.index = level
        self.tonic = ROOTS[level]
        self.step = 15/BPM[level]
        self.drums, self.low, self.space, self.edge, self.lift = [Track(LENGTH) for _ in range(5)]
        self.duck = np.ones(LENGTH*SR)
        self.fader = np.ones(LENGTH*SR)
        self.transient = impact()
        self.position = 0

    def drumkit(self, section, j, ending, pattern):
        slow, hot = section == "mist", section == "drive"
        metal = self.index == 2
        a, s = self.position*16*self.step, self.step
        bar = self.position
        hits = [n[0] for n in notes(pattern)]
        if slow:
            feet = [0] if j%2 == 0 else [0, 10]
        elif self.index == 0:
            feet = ([0, 4, 8, 12] if section=="hook" else
                    [[0, 3, 6, 10, 11, 14], [0, 2, 7, 8, 11], [0, 3, 6, 9, 14]][bar%3])
        elif self.index == 1:
            feet = ([0, 4, 8, 12, 15] if j%3 == 1 else
                    [0, 3, 6, 9, 12, 14] if j%3 == 2 else [0, 3, 6, 10, 13])
        else:
            feet = [k for k in hits if k not in (4, 12)] + [0, 8]
        cutoff = 10 if pattern=="cut" else 16
        regular = {k for k in feet if k < cutoff}
        for k in sorted(regular):
            at = a+k*s
            self.drums.put(at, kick((bar+k)%3), .84 if k%4==0 else .68)
            # The sub and guitar step back for the kick, including across the seam.
            t = clock(.193)
            idx = (round(at*SR)+np.arange(len(t))-95)%len(self.duck)
            self.duck[idx] *= 1-.55*exp(-13*t)*fade(t, .003, .058)
        backbeat = (8,) if slow or (section=="verse" and self.index!=1) else (4, 12)
        for k in backbeat:
            if k < cutoff:
                self.drums.put(a+k*s+.004, snare((bar+k)%4), .68 if not slow else .46)
        if j == 0 and not slow:
            self.drums.put(a, cymbal(2.54, bar%3), .23, .36*(-1)**bar)
            self.drums.put(a, self.transient, .34)
        for k in range(0, cutoff, 4 if slow else 2):
            level = .057 if slow else (.151 if k%4==2 else .10)
            decay = 9 if metal and hot else 18 if k%4==2 else 42
            self.drums.put(a+k*s+rng.uniform(0,.005), cymbal(decay,(k+bar)%3),level,-.36)
        if ending:
            self.space.put(a+7*s, rise(9*s), .13)
            if pattern!="cut":
                for tick, tone in enumerate((51, 48, 46, 42, 40, 37)):
                    self.drums.put(a+(12+tick*2/3)*s, tom(tone), .42+.034*tick, -.62+.24*tick)
        # Double pedal and ghost hits occupy the gaps in the main kit.
        for k in range(cutoff):
            if k not in regular and k not in backbeat and (k in hits or (metal and (hot or j%2==1))):
                self.edge.put(a+k*s, kick(3), .58 if not slow else .39)
            if k%2 == 1:
                self.edge.put(a+k*s+.002, cymbal(49,(k+bar)%4), .134 if hot else .097, .52)
        ghost = (3, 6, 14) if bar%2==0 else (5, 10, 11, 15)
        for k in ghost:
            if k < cutoff and k not in regular:
                self.edge.put(a+k*s+.008, snare(4), .16 if k!=15 else .25, .21)
        if self.index == 1:
            # A seven-hit cam keeps its phase as the four-beat bar turns over.
            for k in range(16):
                pos = (bar*16+k)%7
                if pos in (0, 3, 5):
                    self.drums.put(a+k*s, pipe((42, 47, 59, 54, 66, 49, 61)[pos]),
                                   .167 if pos==0 else .096, -.64 if pos==3 else .61)
                if pos == 0:
                    self.edge.put(a+(k-1.8)*s, cymbal(10, 5)[::-1], .156, -.59)
                    t = clock(s*3)
                    steam = noise(t,570,3720)*exp(-t*8)*fade(t)
                    self.drums.put(a+k*s,steam,.118,.76*(-1)**(bar+k))
            if j%2==0:
                self.drums.put(a+12*s,pipe(39),.254,-.37)
                self.drums.put(a+12.18*s,pipe(54),.205,.61)
        if self.index == 2 and j%2 == 1:
            for k in (0, 6, 10, 14):
                self.edge.put(a+k*s, cymbal(4.9,(bar+k)%4), .16, .47)

    def rhythm(self, section, pattern, root, j):
        a, s = 16*self.position*self.step, self.step
        slow = section == "mist"
        hits = list(notes(pattern))
        for n, (k, interval, length) in enumerate(hits):
            at = a+k*s
            note = root+interval
            ring = length>=3
            span = round(SR*s*(length-.07))
            level = 1 if k%4==0 else .88
            accent = .11 if (k==0 and j%2) else 0
            self.low.put(at,bass(note,span,self.index,accent),.49*level)
            if not slow or pattern == "pull":
                for side in (-1, 1):
                    at_pick = at+(.001 if side<0 else .006)+rng.uniform(-.001,.001)
                    x = guitar(note, span, side, ring)
                    gain = (.259, .362, .405)[self.index] * level
                    self.low.put(at_pick, x, gain*(1 if ring else 1.13), .94*side)
            # A second player answers sustained notes with picked, muted subdivisions.
            end = hits[n+1][0] if n+1<len(hits) else (10 if pattern=="cut" else 16)
            for tick in range(k, end, 2 if slow or self.index==0 else 1):
                if tick>k and (tick-k)%4 == 3 and self.index!=2:
                    continue
                fifth = 7 if (tick-k)%4==2 else 0
                harmonic = guitar(note+fifth, round(.84*s*SR), 2*(-1)**tick, False)
                self.edge.put(a+tick*s+.003, harmonic, .39 if tick==k else .28, .6*(-1)**tick)
        if pattern == "pull" or pattern == "cut" and self.position<6:
            t = clock(s*3.9)
            p = phase(2100*exp(-8*t)+162)
            scratch = (sin(p+2.1*sin(1.31*p))+.68*noise(t,761,4760))*fade(t,.091,.114)
            self.lift.put(a+12*s, scratch,.09,-.5)

    def harmony(self, section, root, j, hook_number):
        a, s = 16*self.position*self.step, self.step
        choir = self.index==2
        slow, refrain = section=="mist", section=="hook"
        third = 4 if root-self.tonic in (1,3,7,8,10) else 3
        chord = [root+12, root+19, root+24+third, root+31]
        for i, note in enumerate(chord):
            side = (-1)**i
            length = round(SR*(16*s+.56))
            if refrain or slow or choir or i%2==0:
                vol = (.122 if slow else .079 if refrain else .05) * (1.24 if choir else 1.)
                for d in (-1, 1):
                    voice = pad(note, length, d, choir)
                    self.space.put(a-.18+i*.012,voice,vol,.87*d)
            if i != 1:
                spread = pad(note+12,length,side, choir or slow)
                self.lift.put(a-.23,spread,.071 if refrain else .051,side*.74)
        if refrain:
            hook = HOOK[(j+hook_number*4)%8]
        elif slow:
            hook = [[(0,0,7),(8,7,8)],[(0,12,10),(11,10,5)],
                    [(0,8,6),(7,7,4),(12,3,4)],[(0,1,10),(11,0,4)]][j%4]
        elif j%2==0:
            hook = [(0,0,3),(3,7,3),(6,12,7)]
        else:
            hook = [(7,8,2),(10,7,3),(13,3,3)]
        for k, interval, width in hook:
            note = self.tonic+36+interval
            at = a+k*s
            width_frames = round(SR*s*(width+.39))
            voice = lead(note, width_frames, 0 if slow else self.index)
            level = .213 if refrain else .159 if slow else (.061 if self.index else .093)
            self.space.put(at, voice, level)
            self.space.put(at+s*3, voice, .28*level, .68)
            self.space.put(at+s*6, voice, .14*level, -.68)
            answer = lead(note+12,width_frames,2 if not choir else 1)
            self.lift.put(at+.009,answer,.133 if refrain else .068,-.36)
        if not slow:
            offsets = [0,7,12,12+third,19,12+third,7,12]
            for k in range(16):
                interval = offsets[(k+self.position*2)%8]
                pulse = lead(root+24+interval,round(1.35*SR*s),self.index)
                if k%2 == 0 and self.index==0:
                    self.space.put(a+k*s,pulse,.076,.6*(-1)**(k//2))
                elif (k%2 or self.index!=0) and (refrain or j%3==1 or self.index==0):
                    self.lift.put(a+k*s,pulse,.134 if k%4==0 else .107,.67*(-1)**k)
        if choir and not slow:
            for k in ((0, 6, 10) if j%2==0 else (0, 3, 8, 11)):
                for i in (0, 2):
                    chant = S["choir"](chord[i],s*6.8,(-1)**(i//2))
                    self.lift.put(a+(k-1.35)*s,chant,.20,(-1)**(i//2)*.59)
        if self.index==0 and j%2==1:
            # Unstable bowed glass at the edge of the upper register.
            t = clock(10*s)
            for side in (-1,1):
                p = phase(pitch(root+43)+side*3.3+21*exp(-3.9*t))
                bowed = sin(p+.73*sin(2.016*p))+.33*noise(t,1140,4990)
                self.space.put(a+4*s,bowed*fade(t,6.9*s,3.1*s),.079,.84*side)
        if choir and (slow or (refrain and self.position>=24)):
            for i, note in enumerate((chord[1],chord[2],chord[3])):
                voice = pad(note,round((16*s+.5)*SR),1 if i==0 else -1,True)
                self.space.put(a-.135,voice,.146 if slow else .092,.56*(i-1))

    def breaks(self, section, j, length, pattern):
        # Pull down the ensemble at transitions, letting the room ring across cuts.
        start = round(self.position*16*self.step*SR)
        end = round((self.position+1)*16*self.step*SR)
        pos = np.arange(end-start)/((end-start)/16)
        if section=="mist":
            u = (j+pos/16)/length
            self.fader[start:end] *= np.interp(u,[0,.063,.31,.72,.96,1],[1,.55,.51,.74,1.05,1])
        elif pattern=="cut":
            self.fader[start:end] *= np.interp(pos,[0,9,10.6,13.7,15.82,16],[1,1,.42,.39,1,1])

    def render(self):
        count = 0
        for section, change, ids in CHARTS[self.index]:
            names = ids.split()
            assert len(names)==len(change)
            for j, (interval, pattern) in enumerate(zip(change,names)):
                root = self.tonic+interval
                self.drumkit(section,j,j==len(names)-1,pattern)
                self.rhythm(section, pattern, root, j)
                self.harmony(section,root,j,count)
                self.breaks(section,j,len(names),pattern)
                self.position+=1
            if section=="hook":
                count += 1
        assert abs(self.position*16*self.step-LENGTH)<1e-7
        self.space.reverb(2.13,.31)
        self.lift.reverb(1.42,.24)
        body = self.drums.data+self.low.data*self.duck[:,None]+self.space.data
        rush = self.edge.data+self.lift.data
        bounce(f"action{self.index}",body*self.fader[:,None],-11.1)
        bounce(f"rush{self.index}",rush*self.fader[:,None],-13.5)


def descent():
    """An 80 BPM statement of the hook with the backbeat removed."""
    air, keys, pulse = (Track(LENGTH) for _ in range(3))
    s = 15/80
    progression = ((30, 42, 49), (30, 43, 54), (26, 42, 49), (28, 44, 55),
                   (30, 42, 49), (31, 43, 54), (35, 42, 50), (25, 41, 49))
    for i, noteset in enumerate(progression):
        start = i*6
        t = clock(9.)
        for j, note in enumerate(noteset):
            p = phase(pitch(note)+.18*sin(2.4*t+j))
            x = sin(p)+.26*sin(p*2.011+.24*sin(11*t))+.14*sin(p*3.021)
            air.put(start-1.54,x*fade(t,2.92,3.83),(.225,.119,.068)[j],(.02,-.61,.72)[j])
        for side in (-1, 1):
            wind = .48*noise(t,104,374)+.21*noise(t,1100,3860)
            air.put(start-.83,wind*fade(t,2.81,4.37),.086,side)
            if i in (2,3,4,7):
                high = pad(noteset[-1]+12,len(t),side,True)
                air.put(start-1.28,high*fade(t,2.46,3.99),.072,.86*side)
        for k, vol in ((0,.24), (1.43,.114), (14,.16), (15.47,.09)):
            at = start + k*s
            pulse.put(at,tom(noteset[0]+12),vol)
        if 2 <= i <= 5:
            for k in (0,3,6,8,11,14,16,19,22,24,27):
                x = bass(noteset[0],round(s*1.44*SR),0,0)
                pulse.put(start+k*s, x, .118 if k%8==0 else .073)
        if i in (1,3,6):
            t = clock(4.75)
            p = phase(112+173*(t/4.75)**2+7*sin(26*t))
            bow = sin(p+3.19*sin(2.052*p))+.55*noise(t,720,2940)
            air.put(start+.83,bow*fade(t,3.47,1.28),.071,.64*(-1)**(i//2))
        # Bare motif, full phrase, then a single unresolved semitone.
        if i in (0,2,3,4,6):
            phrase = HOOK[{0:0,2:0,3:1,4:2,6:3}[i]]
            for k, note, length in phrase:
                at = start+(2*k+1)*s
                x = lead(66+note,round((length*2+2.4)*s*SR),0)
                x = x*exp(-np.arange(len(x))/(.84*SR))
                keys.put(at,x,.211)
                keys.put(at+3*s,x,.095,-.77)
                keys.put(at+7*s,x,.045,.72)
    for at, note in ((4.79, 61), (11.12, 67), (28.95, 61), (30.76, 55), (44.46, 67)):
        x = pipe(note)
        keys.put(at-.83,x[::-1],.062,-.46)
        keys.put(at,x,.121,.49)
    keys.reverb(3.32,.86)
    air.reverb(2.26,.41)
    bounce("descent_theme",air.data+keys.data+pulse.data,-13.1)


def stinger():
    body = impact()
    x = np.zeros((len(body),2))
    t = clock(len(body)/SR)
    p = phase(73.42+96*exp(-26*t))
    growl = tanh(1.35*sin(p)+.75*sin(1.501*p)+.38*sin(3.03*p))*exp(-t*3.27)
    for i in (0,1):
        splash = noise(t,1900,11700)*exp(-t*7.3)
        tail = room(.22*splash+.37*growl,1.95,.73)
        x[:,i] = .84*tanh(1.03*body+tail)*fade(t,.00053,.26)
    with wave.open(str(OUT/"impact.wav"), "wb") as wav:
        wav.setparams((2,2,SR,0,"NONE",""))
        wav.writeframes(np.rint(x*32767).astype("<i2").tobytes())


if __name__ == "__main__":
    OUT.mkdir(parents=True,exist_ok=True)
    for level in range(3):
        Song(level).render()
    descent()
    stinger()
