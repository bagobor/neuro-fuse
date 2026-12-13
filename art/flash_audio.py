"""Render the six scored flashbacks from flashbacks.tsv.

    blender -b --factory-startup --python-exit-code 1 -P art/flash_audio.py
"""
from pathlib import Path
import runpy
import wave

import numpy as np
from numpy import exp, sin, tanh

ART = Path(__file__).resolve().parent
M = runpy.run_path(str(ART / "memories.py"))
ADA = M["ada"]
OUT = M["OUT"]
SR, VOICE = M["SR"], M["RATE"]
DURATION = 39
T, PITCH, PHASE = M["clock"], M["pitch"], M["phase"]
air, fade, room, felt = (M[k] for k in ("air", "fade", "room", "felt"))
RNG = np.random.default_rng(265)
ROWS = [row.split("\t") for row in (ART / "flashbacks.tsv").read_text().splitlines() if row.strip()]


def load(name, rate):
    with wave.open(str(OUT / f"{name}.wav"), "rb") as stream:
        assert stream.getframerate() == rate and stream.getnchannels() == 1
        return np.frombuffer(stream.readframes(stream.getnframes()), "<i2") / 32768.


def record():
    original = {(speaker, line): i for i, (speaker, line) in enumerate(M["LINES"])}
    takes = []
    for j, (scene, at, speaker, line) in enumerate(ROWS):
        if (speaker, line) in original:
            x = load(f"mem{original[speaker, line]}", VOICE)
        else:
            if speaker == "Ren":
                x = M["ren"](line)
            else:
                assert speaker == "Ada"
                dry = ADA["speak"](line)
                x = ADA["radio"](dry, (8, 3, 1, 4, 5, 6)[int(scene)])
        length = len(x)/VOICE
        latest = float(ROWS[j+1][1]) if j+1<len(ROWS) and scene==ROWS[j+1][0] else DURATION
        assert float(at) + length < latest, f"Dialogue overlap in scene {scene} at {at}"
        print(f"{scene}\t{at}\t{length:.5f}\t{speaker}\t{line}", flush=True)
        takes.append(x)
    (ART / "voice_lengths.txt").write_text("".join(f"{len(x)/VOICE:.5f}\n" for x in takes))
    return takes


def bell(t, center, width):
    return exp(-((t-center)/width)**2)


def hit(freq=110, length=.37):
    t = T(length)
    p = PHASE(freq+174*exp(-t*71))
    x = .68*sin(p)*exp(-t*24)+.35*air(t, 120, 1700)*exp(-t*53)
    return x*fade(t, .002)


def switch():
    t = T(.24)
    contact = air(t, 440, 5440)*exp(-t*83)+.67*sin(2*np.pi*426*t)*exp(-t*46)
    return contact*fade(t, .0006)


def tone(start, end, length, attack=.009, release=.069):
    t = T(length)
    return sin(PHASE(np.linspace(start, end, len(t))))*fade(t, attack, release)


def string(note, life, shift):
    t = T(life)
    p = PHASE(PITCH(note)*(1+.004*shift+.0035*sin(18*t+shift)))
    voice = sin(p) + .44*sin(2.003*p+.31*sin(3*t)) + .27*sin(3.012*p)
    return voice * fade(t, .38*life, .52*life)


class Film:
    """Keep the dialogue centered and duck the underscore before each line."""
    def __init__(self):
        self.music = np.zeros((DURATION*SR, 2))
        self.foley = np.zeros_like(self.music)

    def put(self, at, x, gain, pan=0, *, fx=False):
        bus = self.foley if fx else self.music
        i = round(at*SR)
        if isinstance(pan, tuple):
            pan = np.linspace(*pan, len(x))
        stereo = gain*x[:, None]*np.sqrt(np.stack([1-pan, 1+pan], axis=-1))
        a, b = max(i, 0), min(i+len(x), len(bus))
        bus[a:b] += stereo[a-i:b-i]

    def spot(self, at, x, gain, pan=0):
        self.put(at, x, gain, pan, fx=True)

    def chord(self, at, length, notes, level):
        for j, note in enumerate(notes):
            pan = .62*(-1)**j
            self.put(at, string(note, length, pan), level/(1+.14*j), pan)

    def piano(self, phrase, level=.06):
        for at, note in phrase:
            self.put(at, felt(note, 4.6), level, np.clip((note-58)/55, -.5, .5))

    def taps(self, times, level=.59, pan=.11, damp=False):
        tap = load("tap", SR)
        if damp:
            tap = M["score"]["band"](tap, 80, 510)
        for i, start in enumerate(times):
            self.spot(start, tap, level*(1-.073*i), pan+.036*i)

    def finish(self, scene, takes):
        voice = np.zeros(DURATION*VOICE)
        t = np.arange(len(voice))/VOICE
        duck = np.zeros_like(t)
        for j, (n, when, _, _) in enumerate(ROWS):
            if int(n) != scene:
                continue
            x = takes[j]
            start = float(when)
            i = round(start*VOICE)
            voice[i:i+len(x)] += x
            close = start+len(x)/VOICE
            mask = np.minimum((t-start+.26)/.31, (close+.58-t)/.85)
            duck = np.maximum(duck, np.clip(mask, 0, 1))

        def downsample(bus):
            # All beds have silent ends. Keep the lower 12 kHz of each channel.
            bus *= fade(T(DURATION), .21, .83)[:, None]
            return np.fft.irfft(np.fft.rfft(bus, axis=0), len(t), axis=0)*(VOICE/SR)

        for c in (0, 1):
            self.music[:, c] = room(self.music[:, c], 2.5, .36)
        music, spots = downsample(self.music), downsample(self.foley)
        if scene == 5:
            music *= np.interp(t, [22.95, 23.08, 31.82, 32.6], [1, .011, .011, 1])[:, None]
        bed = music*(1-.54*duck[:, None])+spots*(1-.25*duck[:, None])
        mix = .93*tanh((bed + 1.035*voice[:, None])/.93)
        mix *= fade(t, .08, .58)[:, None]
        M["save"](f"film{scene}", mix, VOICE)


def surf(f, start, volume):
    t = T(6.7)
    f.put(start, air(t, 43, 195)*bell(t, 2.1, 1.38)*fade(t, .97, 1.23), volume)
    for side in (-1, 1):
        u = t-2.14-.28*side
        foam = np.clip((u+.48)/.77, 0, 1)*exp(-np.maximum(u, 0)*.71)
        roll = air(t, 147, 775)*bell(u, 0, 1.21)
        hiss = .73*air(t, 670, 5580)*foam*(1+.137*air(t, 3, 18))
        draw = .28*air(t, 310, 2210)*bell(u, 2.19, 1.04)
        f.put(start, (roll+hiss+draw)*fade(t, .72, .96), volume*.89, .88*side)


def shell(f):
    # Sea air and the beach melody come back at the end of the final film.
    for i, start in enumerate((-1.1, 3.81, 7.52, 11.48, 16.42, 21.76, 25.52, 30.91, 34.52)):
        surf(f, start, .035+.006*sin(2.5*i))
    for start, hz, pan in ((.84, 893, -.68), (1.46, 870, -.61), (6.72, 1059, .41),
                           (13.4, 891, .66), (24.73, 927, -.41), (25.39, 810, -.32)):
        t = T(.82)
        p = PHASE(hz*(1+.25*bell(t, .17, .12)-.2*t)+17*sin(44*t)+7*air(t, 27, 90))
        cry = sin(p+.24*sin(1.02*p))+.43*sin(2.021*p)+.21*air(t, 740, 2390)
        f.spot(start, cry*fade(t, .074, .61), .033, pan)
    for start, notes in ((0, (38, 45, 54)), (6.6, (35, 42, 50)), (13, (37, 44, 52)),
                         (20, (42, 49, 58)), (25.3, (38, 45, 54)), (32, (42, 49, 58))):
        f.chord(start-.4, 8.6, notes, .038)
    f.piano([(1.8, 66), (2.36, 73), (6.17, 78), (7.43, 76), (11.9, 73), (13.6, 66),
             (17.16, 65), (19.61, 66), (24.41, 73), (25.26, 78), (28.81, 76),
             (32.51, 73), (35.73, 66), (36.68, 78)])
    f.taps((17.7, 18.2, 18.7), .56, -.13, True)
    t = T(3.17)
    p = PHASE(90+.36*sin(8*t))
    horn = sin(p)+.55*sin(2*p)+.34*sin(3.011*p)+.13*sin(4*p)
    f.spot(30, room(horn*fade(t, .31, 1.38), 1.45, .53), .095, -.41)


def ticket(f):
    # Rain patters close on the glass. A slower rumble passes in the street.
    t = T(DURATION)
    for side in (-1, 1):
        rain = .63*air(t, 405, 3420)+.28*air(t, 2400, 9370)
        f.put(0, rain*(1+.23*sin(t*.56+side)), .027, side)
        for _ in range(162):
            s = T(.127)
            freq = RNG.uniform(640, 3180)
            drop = sin(PHASE(freq*(1-.32*exp(-s*85))))+.46*air(s, 710, 4080)
            f.spot(RNG.uniform(0, 38.8), drop*exp(-s*RNG.uniform(43, 109))*fade(s),
                   RNG.uniform(.011, .048), RNG.uniform(.18, .93)*side)
    for at in (2.7, 13.8, 28.1):
        t = T(6.7)
        f.put(at, air(t, 57, 263)*fade(t, 3.41, 3.29), .052, (-.81, .76))
    for i, chord in enumerate(((35, 47, 54), (38, 45, 57), (33, 49, 52),
                                (37, 44, 56), (35, 42, 54), (30, 49, 57))):
        f.chord(i*6.6-1, 8.97, chord, .042)
    f.piano([(1.04, 59), (5.67, 66), (6.59, 69), (12.79, 61), (18.35, 57),
             (19.04, 61), (23.47, 54), (30.2, 66), (31.17, 73), (36.05, 78)], .049)

    t = T(2.5)
    gear = PHASE(145+8*sin(t*9)+49*exp(-34*t))
    feed = .76*sin(gear+1.93*sin(3*gear))+.6*air(t, 280, 1860)
    feed *= (.56+.46*tanh(2*sin(t*26)))*fade(t, .076, .15)
    f.spot(10.8, feed, .102, .46)
    f.spot(10.8, switch(), .22, .45)
    f.spot(13.29, hit(182), .24, .45)
    t = T(.39)
    rip = air(t, 580, 7200)*(.71+.28*sin(PHASE(18+61*t)))
    f.spot(17.4, rip*fade(t, .043, .097), .147, (.35, -.28))
    f.spot(17.47, M["score"]["metal"](83, 1.55, (1, 2.004, 3.01)), .133, .15)
    t = T(2.)
    for side in (-1, 1):
        door = .73*air(t, 159, 950)+.21*air(t, 880, 6500)+.37*sin(PHASE(97+34*sin(t*1.58)))
        f.spot(23.3, door*fade(t, .34, .47), .08, (.04*side, .87*side))
        f.spot(25.18, hit(), .21, .83*side)


def bracelet(f):
    for i, chord in enumerate(((30, 42, 49), (30, 43, 54), (35, 42, 49),
                                (31, 42, 48), (30, 37, 43), (30, 42, 49))):
        f.chord(i*6.4-1, 9.2, chord, .061)
    for i, start in enumerate((.83, 1.22, 5.07, 6.8, 11.31, 16.24, 20.17, 25.6, 31.28, 36.3)):
        note = (85, 90, 79, 78, 73, 66, 54, 61, 55, 54)[i]
        f.put(start, M["score"]["metal"](note, 3.31), .059, .62*(-1)**i)
    t = T(6.)
    rush = air(t, 122, 894)+.54*air(t, 930, 4600)
    f.spot(10, rush*(.42+t/6)*fade(t, .83, .37), .075, (-.45, .13))
    t = T(23.1)
    f.put(15.9, air(t, 59, 333)*fade(t, .66, 1.59), .033)
    for _ in range(118):
        at = RNG.uniform(10.1, 37)
        t = T(.3)
        p = PHASE(RNG.uniform(175, 1080)*(1-.52*exp(-34*t)))
        b = sin(p)*exp(-24*t)*fade(t, .005)
        f.spot(at, b, .076 if at < 16 else .034, RNG.uniform(-.87, .87))
    f.taps((17.8, 18.37, 18.94), .71)
    f.spot(29.4, hit(91), .32, -.19)
    f.spot(29.4, M["score"]["band"](load("tap", SR), 74, 519), .29, -.17)
    f.put(35.47, tone(131, 76, 3.42, .35, 2.27), .079)


def waiver(f):
    # The hum of the console picks up the pulse of Ren's heart.
    t = T(33.1)
    hum = sin(2*np.pi*59.78*t)+.45*sin(2*np.pi*120*t)+.37*air(t, 270, 1410)
    f.put(0, hum*fade(t, 1.5, 1.72), .029, -.21)
    start = .42
    while start < 31.5:
        drive = min(start/26, 1)
        f.put(start, hit(57), .16+.116*drive)
        f.put(start+.217-.044*drive, hit(73), .113+.037*drive)
        start += 1.12-.54*drive
    for i, notes in enumerate(((30, 42, 54), (30, 41, 54), (30, 43, 55),
                                (29, 42, 54), (28, 41, 55), (30, 37, 49))):
        f.chord(i*6.33-.88, 9.24, notes, .059)
    f.piano([(1.09, 49), (7.8, 61), (12.03, 55), (18.41, 54), (24.12, 55),
             (29.96, 42), (33.22, 61), (36.44, 66)], .041)
    for i, hz in enumerate((739, 987, 1109)):
        f.spot(7+i*.139, tone(hz, hz, .114, .012, .048), .099, .31)
    # Individual strokes separate the verticals from a long, wavering crossbar.
    for i, (at, length) in enumerate(((22., .34), (22.47, .41), (23., .17),
                                      (23.35, .57), (24.06, .56), (24.67, .93))):
        t = T(length)
        scratch = air(t, 810, 4290)+.26*sin(PHASE(850+111*air(t, 14, 63)))
        pressure = .51+.33*sin(21*t+i)+.19*sin(93*t)
        f.spot(at, scratch*pressure*fade(t, .027, .051), .046 if i == 0 else .09, -.34+i*.117)
        f.spot(at, switch(), .065 if i == 0 else .132, -.34+i*.117)
    t = T(.93)
    buzz = tanh(1.86*sin(2*np.pi*136*t)+sin(2*np.pi*199*t))
    f.spot(28.9, buzz*fade(t, .017, .152), .144, .27)
    t = T(1.70)
    shutter = air(t, 110, 720)*.56+.23*air(t, 1200, 5160)+.62*sin(PHASE(87+41*t))
    f.spot(31.5, shutter*(.72+.24*sin(146*t))*fade(t, .11, .17), .15, (.56, -.41))
    for i in range(11):
        f.spot(31.54+.145*i, hit(137), .18, .51-i*.092)
    f.spot(33.13, hit(66), .53)


def rewind(f, at, duration):
    # A little of Ada's last phrase bleeds through the fast winding tape.
    z = load("mem9", VOICE)[::-1]
    t = T(duration)
    x = np.interp(np.linspace(0, len(z)-1, len(t)), np.arange(len(z)), z)
    wheel = PHASE(410+1480*sin(np.pi*t/duration)+37*sin(112*t))
    x += .25*sin(wheel+.6*sin(1.01*wheel))+.16*air(t, 513, 4850)
    f.spot(at, x*fade(t, .087, min(.21, .23*duration)), .24, (-.55, .45))


def recorder(f):
    # The broken phrase repeats at the same interval as the dialogue.
    t = T(36.)
    tape = .53*air(t, 142, 610)+.33*air(t, 1250, 7800)+.57*sin(2*np.pi*78*t)
    f.put(1.45, tape*(.67+.23*sin(38*t))*fade(t, .039, .53), .043)
    f.spot(1.45, switch(), .53, -.25)
    f.spot(1.494, hit(228), .47, -.25)
    f.spot(10.01, switch(), .56, .21)
    rewind(f, 10.12, 1.85)
    f.spot(19.8, switch(), .48, -.26)
    rewind(f, 19.83, .386)
    t = T(1.47)
    p = PHASE(415+77*t*t)
    rings = tanh(1.31*sin(p)+.63*sin(2.03*p)+.52*sin(.531*p))
    alarm = rings*(.52+.47*tanh(6*sin(2*np.pi*2.15*t)))*(.57+.46*t)
    alarm = room(alarm*fade(t, .075, .162), .85, .39)
    for i, at in enumerate((12.9, 20.25)):
        f.spot(at, alarm, .21, .22*(-1)**i)
    for i, start in enumerate((-.44, 5.12, 12.17, 19.47, 27.03, 33.38)):
        notes = (30, 42, 49) if i<2 else ((31, 42, 54) if i<4 else (30, 37, 49))
        f.chord(start, 8.3, notes, .053)
        for j, note in enumerate((78, 73, 66, 67)):
            x = M["score"]["metal"](note, 2.05)
            f.put(start+1.09+j*.66, x[::-1] if i in (2, 3) else x, .028, .61*(-1)**j)
    f.spot(32, switch(), .67, -.39)
    f.spot(32.053, hit(216), .35, -.41)
    f.piano([(32.36, 54), (33.4, 61), (36.47, 66)], .062)


def intercom(f):
    t = T(23.)
    squelch = (.71*air(t, 260, 3360)+.41*air(t, 1250, 5890))*(.6+.35*sin(4*t))
    f.put(0, squelch*fade(t, .52, .114), .061, -.28)
    for i, at in enumerate((.47, 5.82, 12.21, 17.66)):
        fragment = load("mem9" if i%2 else "mem4", VOICE)
        s = T(1.42)
        voice = np.interp(s*VOICE*1.12, np.arange(len(fragment)), fragment)
        f.put(at, voice*fade(s, .41, .57), .117, (-.77, .69))
        hiss = .42*sin(PHASE(615+218*s+19*sin(44*s))) + .36*air(s, 2000, 6180)
        f.put(at+.29, hiss*fade(s, .56, .76), .061, .62*(-1)**i)
    for i, notes in enumerate(((30, 42, 49), (26, 42, 54), (28, 35, 49), (25, 41, 48))):
        f.chord(i*5.77-1., 8.87, notes, .058)
    f.taps((10.8, 11.3, 11.8), .53, .21)
    t = T(.36)
    cable = air(t, 1230, 8890)*(1+.63*sin(222*t))*fade(t, .036, .059)
    f.spot(22.59, cable, .051, -.24)
    t = T(.195)
    arc = sin(PHASE(349+2190*exp(-21*t))+1.71*sin(2450*t))
    zap = (arc+.69*air(t, 1070, 11340))*exp(-17*t)
    f.spot(22.95, zap*fade(t, .0005, .025), .34, (-.26, .46))
    f.spot(22.95, hit(98), .48, -.15)
    f.taps((25.3, 25.8, 26.3), .29, .06, True)
    surf(f, 32., .029)
    surf(f, 35.19, .035)
    f.chord(32.08, 6.78, (42, 49, 58), .046)
    f.piano([(32.67, 66), (33.52, 73), (36.45, 78), (37.43, 73)], .067)


def render(takes):
    for index, cue in enumerate((shell, ticket, bracelet, waiver, recorder, intercom)):
        f = Film()
        cue(f)
        f.finish(index, takes)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    render(record())
