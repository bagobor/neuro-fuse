"""Generate the Neural Collapse audio with Blender's Python.

    blender -b --factory-startup --python-exit-code 1 -P art/collapse_audio.py
"""
from pathlib import Path
import runpy

import numpy as np
from numpy import exp, sin, tanh

ART = Path(__file__).resolve().parent
M = runpy.run_path(str(ART / "memories.py"))
S, ADA = M["score"], M["ada"]
OUT, SR, save = M["OUT"], M["SR"], M["save"]
Track, T, pitch, phase = (S[k] for k in ("Track", "time", "pitch", "phase"))
fade, air, room, band = (S[k] for k in ("fade", "air", "room", "band"))
RNG = np.random.default_rng(8476)


def testimony():
    lines = (
        (1, "Ren, the name on that ticket was mine. The voice that said yes was yours."),
        (4, "There were two recordings. One of me, and one of you listening."),
        (8, "You came back for me. I can choose what happens next."),
    )
    voices = []
    for i, (style, text) in enumerate(lines):
        raw = ADA["speak"](text)
        x = ADA["radio"](raw, style)
        assert len(x) <= ADA["RATE"]*6.3
        save(f"lost{i}", x, ADA["RATE"])
        voices.append(x)
    return voices


def bell(t, center, width):
    return exp(-((t-center)/width)**2)


def delay(x, sec):
    return np.pad(x, (round(SR*sec), 0))[:len(x)]


def print_cue(name, x, attack=.001, release=.055):
    t = np.arange(len(x))/SR
    y = tanh(x)
    envelope = fade(t, attack, release)
    y *= envelope[:, None] if y.ndim==2 else envelope
    save(name, y*.84/np.max(np.abs(y)), SR)


def transition():
    # Reverse the diffuse part of the impact, leave a short vacuum, then break.
    t = T(2.)
    p = phase(42+177*exp(-t*40)+39*exp(-t*6.8))
    body = .98*sin(p)+.47*sin(2*p)+.31*sin(3.07*p)
    boom = tanh(1.64*body)*exp(-3.4*t) + .77*air(t, 120, 2940)*exp(-18*t)
    rise = T(1.028)
    stereo = []
    for side in (-1, 1):
        haze = room(boom, 1.38, .74)[0:len(rise)][::-1]
        swirl = sin(phase((94+side*4)*exp(2.26*rise)) + 1.36*sin(120*rise))
        grain = air(rise, 370, 4100)*(.63+.37*sin(phase(9+33*rise)))
        vacuum = (haze+.47*swirl+.34*grain)*rise**1.48*fade(rise,.067,.031)
        click = air(t, 880, 4100)*exp(-94*t) + .37*sin(phase(84+540*exp(-36*t)))*exp(-9*t)
        collapse = room(boom, .97, .53) + .38*air(t, 2100, 8200)*exp(-4.7*t)
        x = .61*click + delay(collapse, 1.08)
        x[:len(vacuum)] += vacuum
        stereo.append(x)
    print_cue("phase_in", np.stack(stereo, axis=1), .002, .12)

    t = T(1.)
    p = phase(123+1090*exp(-t*9))
    clear = .41*sin(p+.39*sin(2.03*p)) + .29*air(t, 510, 4230)
    y = clear*exp(-4.1*t) + .42*sin(.49*p)*exp(-5*t)
    for j, note in enumerate((85, 78, 73)):
        y += .19*delay(M["felt"](note, 1.), .091+j*.066)
    print_cue("phase_out", room(y, .86, .39), .004, .165)


def abilities():
    t = T(.25)
    p = phase(1109-451*exp(-72*t))
    x = .79*sin(p+.47*sin(2.002*p)) + .49*sin(1.503*p)
    plink = x*exp(-19*t)+.27*air(t, 2850, 8810)*exp(-136*t)
    print_cue("absorb", room(plink, .19, .18), .0012, .055)

    t = T(.65)
    bell_metal = S["metal"](66, .65, (1, 1.506, 2.276, 4.57, 7.02))
    snap = .88*air(t, 470, 7900)*exp(-41*t)
    clang = .68*sin(phase(82+326*exp(-t*82)))*exp(-10*t)
    x = .77*bell_metal+snap+clang+.28*delay(bell_metal, .035)
    print_cue("counter", room(x, .58, .36), .0004, .089)

    t = T(.45)
    p = phase(61+245*exp(-t*21)+21*sin(121*t))
    x = (.57*sin(p+2.08*sin(1.53*p))+.45*air(t, 143, 1780))*exp(-11*t)
    x += .38*sin(phase(177+691*bell(t,.123,.074))+.5*sin(123*t))*bell(t,.151,.083)
    for i in range(17):
        start = RNG.uniform(0, .244)
        throat = phase(RNG.uniform(145, 1260)*(1-.69*exp(-83*t)))
        drop = sin(throat)*exp(-RNG.uniform(41, 87)*t)*fade(t,.002)
        x += .57*delay(drop, start)
    print_cue("blight", room(x, .21, .19))

    t = T(1.15)
    p = phase(47+418*exp(-91*t)+162*exp(-11*t))
    punch = tanh(1.73*sin(p)+.77*sin(2*p)+.4*sin(3*p))*exp(-t*3.73)
    snap = .81*air(t, 360, 8500)*exp(-t*37)
    ion = phase(326+2116*exp(-t*7.2))
    wavefront = .55*sin(ion+.73*sin(3*ion))+.43*air(t, 1700, 7700)
    stereo = []
    for side in (-1, 1):
        chirp = wavefront*bell(t,.143+.043*side,.112)*(.71+.29*sin(88*t))
        aftershock = air(t, 79, 890)*exp(-t*4.06)
        stereo.append(room(punch+snap+chirp+.45*aftershock, .91, .45))
    print_cue("discharge", np.stack(stereo, axis=1), .0006, .142)

    t = T(.50)
    latch = (.67*air(t, 780, 6300)+.58*sin(phase(207+490*exp(-91*t))))*exp(-54*t)
    pulley = .49*sin(phase(247+1870*exp(-7*t))) + .29*air(t, 570, 4280)
    teeth = .61+.39*sin(phase(74-117*t))
    x = latch+delay(latch, .033)+.89*delay(latch, .331)
    x += pulley*teeth*bell(t,.142,.113) + .64*S["metal"](63,.5)*exp(-17*t)
    print_cue("grapple", room(x, .3, .23))

    t = T(.72)
    x = .41*sin(phase(186+119*exp(-103*t)))*exp(-8.26*t)
    for i,note in enumerate((66, 73, 78, 82, 85)):
        p = 2*np.pi*pitch(note)*t
        struck = (sin(p+.41*sin(2.01*p))+.39*sin(2.005*p))*exp(-9.2*t)
        x += delay(.39*struck*fade(t,.002), i*.061)
    print_cue("node",room(x,.61,.32),.003,.14)


def loop(name, bus, rms):
    x = bus.data-bus.data.mean(axis=0)
    y = .84*tanh(x*(10**(rms/20)/.84)/x.std())
    y *= 10**(rms/20)/np.sqrt(np.mean(y*y))
    assert np.max(abs(y)) < .98
    save(name, y, SR)


def vault():
    choir, keys = Track(32), Track(32)
    # The piano answers the beach motif, first in minor, then in major.
    harmony = ((38, 45, 54, 61), (35, 42, 50, 57), (42, 49, 57, 61), (40, 47, 56, 59),
               (38, 45, 54, 61), (35, 42, 50, 57), (37, 44, 53, 59), (42, 49, 58, 61))
    for bar, chord in enumerate(harmony):
        start = 4*bar
        for j, note in enumerate(chord):
            keys.put(start+.093*j, M["felt"](note, 6), .052, -.4+.19*j)
            for side in (-1, 1):
                vowel = S["choir"](note+12, 6.55, side)
                soft = band(vowel, 92, 1220)*fade(T(6.55), 1.99, 2.97)
                choir.put(start-1.26+j*.12, soft, .061, side*.91)
        for i in range(6):
            t = T(.72)
            p = 2*np.pi*pitch(chord[i%4]+36)*t
            drop = (sin(p+.23*sin(3*p))+.28*sin(1.992*p))*exp(-14*t)*fade(t,.01)
            keys.put(start+RNG.uniform(0, 4), drop, .029, RNG.uniform(-.9,.9))
    phrase = ((.44,66), (1.57,73), (2.68,78), (4.44,76), (5.87,74), (7.07,73),
              (9.22,69), (11.4,66), (13.01,68), (14.1,71), (15.12,68), (16.55,66),
              (17.61,73), (18.58,78), (20.44,81), (21.57,78), (22.7,73), (24.22,68),
              (25.96,66), (26.87,65), (28.51,66), (29.93,73), (30.93,78))
    for at, note in phrase:
        piano = M["felt"](note, 5)
        keys.put(at, piano, .098, .24)
        keys.put(at+.66, piano, .026, -.73)
    choir.reverb(4.11, .52)
    keys.reverb(3.28, .61)
    choir.data += keys.data
    loop("vault", choir, -14.8)


def distortion(voices):
    """A changing cloud of breath, short voice grains and detuned machine noise."""
    breath, machine = Track(48), Track(48)
    for i in range(12):
        start = 4*i
        weight = (.31, .38, .52, .45, .65, .58, .74, .63, .78, .92, 1., .52)[i]
        for side in (-1, 1):
            t = T(7.9)
            exhale = air(t, 113, 365)*.48 + air(t, 520, 1260)*.36 + air(t, 1500, 4400)*.12
            exhale *= (.82+.17*sin(19*t+side))*fade(t, 2.8, 4.36)
            breath.put(start-1.51+.3*side, exhale, .122, .89*side)
            # Isolate fragments shorter than a syllable and scatter them backwards.
            source = voices[(i+side)%3]
            for j in range(19):
                g = T(RNG.uniform(.058, .185))
                at = RNG.integers(12000, len(source)-7200)
                grain = np.interp(at-g*ADA["RATE"]*RNG.uniform(.52,1.37),
                                  np.arange(len(source)), source)
                grain *= np.hanning(len(grain))
                pos = start+RNG.uniform(0,3.2)+.19*side
                breath.put(pos, grain, .39, .8*side)
                breath.put(pos+.142, grain[::-1], .19, -.65*side)
            # This pitch never settles into one key, so all three songs can share it.
            speed = phase(43+11*side+12*sin(.87*t)+6.2*air(t, 8, 23))
            scrape = sin(speed+4.6*sin(speed*3.1417))+.48*air(t, 310, 2050)
            scrape = band(tanh(scrape*1.64), 164, 1790)*fade(t, 4.45, 3.42)
            machine.put(start-1.31, scrape, .145*weight, side*.81)
        t = T(4.5)
        whine = phase(157+RNG.uniform(-8,8)+17*sin(3.5*t)+36*air(t, 14, 67))
        steel = tanh(1.8*sin(whine+.58*sin(6.31*whine))+sin(whine*1.85))
        machine.put(start-.12, steel*fade(t, 3.04, 1.45), .103*weight, .61*(-1)**i)
    # The tracks at 120, 140 and 160 BPM all meet on a downbeat every 12 seconds.
    for index, at in enumerate((0., 12., 24., 36.)):
        strength = (.23, .17, .34, .52)[index]
        t = T(3.86)
        hiss = air(t, 940, 4620)*fade(t,3.76,.087)
        machine.put(at-3.86, hiss, .29*strength, -.49)
        p = phase(41+114*exp(-t*15)+23*air(t, 8, 58))
        body = sin(p+1.74*sin(2.62*p)) + .57*air(t, 88, 470)
        hit = (body+.39*air(t, 1280, 5470))*exp(-2.13*t)*fade(t, .01)
        machine.put(at, hit, strength)
        machine.put(at+.213, hit, .34*strength, .61)
    breath.reverb(2.68,.66)
    machine.reverb(1.68,.35)
    breath.data += machine.data
    loop("distortion", breath, -14.8)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    lost = testimony()
    transition()
    abilities()
    vault()
    distortion(lost)
