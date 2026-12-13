"""Render the siblings' memories and beach scene from the dialogue reel.

    blender -b --factory-startup -P art/memories.py
"""
from pathlib import Path
import runpy
import wave

import numpy as np
from numpy import exp, sin, tanh

ART = Path(__file__).resolve().parent
OUT = ART.parent / "assets" / "audio"
ada = runpy.run_path(str(ART / "ada.py"))
score = runpy.run_path(str(ART / "score.py"))
RATE = ada["RATE"]
band = ada["band"]

LINES = (
    ("Ada", "We had a code when we swam past the rocks."),
    ("Ren", "Three taps on my wrist meant, pull me out."),
    ("Ada", "Mum needed surgery. The lab offered to pay for one scan."),
    ("Ren", "We picked the beach. It was your happiest memory."),
    ("Ada", "I tapped three times on the glass."),
    ("Ren", "I heard you. I put my hand over yours."),
    ("Ren", "They wanted one more minute. Mum was still in surgery."),
    ("Ren", "I signed your name, Ada."),
    ("Ada", "They turned that minute into an alarm."),
    ("Ada", "Every time it rings, I wake up in the tank."),
    ("Ren", "I pulled the wire so I could stop hearing you."),
    ("Ada", "I kept tapping long after the sound went dead."),
    ("Ren", "I heard you the first time. I should have let you out."),
    ("Ada", "Then answer me, Ren."),
    ("Ren", "I’ve got you. Come on. Let’s go home."),
)


def save(name, x, rate):
    y = np.rint(x*32767).astype("<i2")
    with wave.open(str(OUT / f"{name}.wav"), "wb") as f:
        f.setparams((x.ndim, 2, rate, 0, "NONE", ""))
        f.writeframes(y.tobytes())
    print(f"{name:<8} {len(y):>6d} samples   {len(y)/rate:.5f} s   "
          f"RMS {10*np.log10(np.mean(x*x)):5.1f} dBFS", flush=True)


def ren(line):
    x = ada["speak"](line, "Ren")
    x = x / np.sqrt(np.mean(x*x))
    # Ren is close to the listener. Keep the low register and a short room reflection.
    x = np.pad(x, (round(.065*RATE), round(.31*RATE)))
    t = np.arange(len(x)) / RATE
    speed = 1 + .021*sin(2*np.pi*t/t[-1]) + .005*sin(32*t)
    x = np.interp(np.cumsum(speed)/RATE, t, x, right=0)
    dry = band(x, 79, 8200) + .16*band(x, 110, 385) + .13*band(x, 1060, 3180)
    voice = tanh(.34*dry)
    for reflection, gain in ((.016, .061), (.041, .048), (.092, .023)):
        voice += gain*np.interp(t-reflection, t, voice, left=0)
    voice *= np.minimum(1, t/.013)*np.minimum(1, (t[-1]-t)/.069)
    return .87*tanh(voice*(.217/.87)/np.sqrt(np.mean(voice*voice)))


def dialogue():
    for i, (speaker, line) in enumerate(LINES):
        if speaker == "Ada":
            take = ada["speak"](line)
            x = ada["radio"](take, {0: 8, 2: 3, 4: 1, 8: 4, 9: 5, 11: 6, 13: 8}[i])
        else:
            x = ren(line)
        if len(x) > 5.5*RATE:
            raise ValueError(f"Memory {i} exceeds its caption window")
        save(f"mem{i}", x, RATE)


clock, air, pitch, phase = (score[key] for key in ("time", "air", "pitch", "phase"))
fade, room, Track = (score[key] for key in ("fade", "room", "Track"))
SR = score["RATE"]


def felt(note, length):
    """Two slightly detuned strings, with the upper partials dying out first."""
    t = clock(length)
    p = 2*np.pi*pitch(note)*t
    x = np.zeros_like(t)
    for i, strength in enumerate((1., .63, .26, .19, .083, .055, .036, .012), start=1):
        partial = p*i*(1+.00014*i*i)
        rings = sin(partial) + .66*sin(partial*1.0016)
        x += strength*rings*exp(-t*(.66+.33*i))
    hammer = air(t, 180, 1800)*.14*exp(-37*t)
    return (x+hammer)*fade(t, .012, .39)


def signals():
    t = clock(.38)
    # The glove damps the high modes of the glass. A low thud carries the rhythm.
    contact = .57*air(t, 140, 2350)*exp(-124*t)
    contact += .62*sin(phase(141+118*exp(-119*t)))*exp(-38*t)
    for freq, level, decay in ((425, .82, 23), (698, .57, 29), (1251, .29, 41),
                               (2168, .14, 51), (3305, .083, 66)):
        contact += level*sin(2*np.pi*freq*t)*exp(-decay*t)
    tap = tanh(room(contact, .33, .36)*1.14)*fade(t, .0007, .032)
    save("tap", tap*.87/np.max(abs(tap)), SR)

    t = clock(1.70)
    chime = np.zeros_like(t)
    for note, start, weight in ((85, .54, .23), (80, .59, .21), (78, .643, .26)):
        k = round(start*SR)
        folded = felt(note, start)*exp(-t[:k]*4.65)
        chime[:k] += folded[::-1]*weight
    for j, note in enumerate((54, 61, 66, 70, 73, 80)):
        k = round((.55+.047*j)*SR)
        chime[k:] += felt(note, 1.70)[:len(t)-k]*(.16 if j<4 else .085)
    chime = tanh(room(chime, 1.05, .51)*1.22)*fade(t, .026, .25)
    save("recall", chime*.81/np.max(abs(chime)), SR)


def shore():
    water, keys = Track(16), Track(16)
    # Overlap low swells, breaking crests and a longer, thinner backwash.
    for index, start in enumerate((-.68, 3.31, 6.04, 10.9, 13.19)):
        t = clock(6.16)
        strength = (.91, .78, 1.13, .86, .7)[index]
        roll = air(t, 38, 231)*exp(-((t-1.8)/1.18)**2)
        water.put(start, roll*fade(t, .98, 1.22), .139*strength)
        for side in (-1, 1):
            crest = 1.48+.206*side*(-1)**index
            y = air(t, 97, 694)*exp(-((t-crest)/1.23)**2)
            spray = air(t, 580, 4240)*.64 + air(t, 2430, 8800)*.28
            foam = np.clip((t-crest+.39)/.56, 0, 1)*exp(-np.maximum(t-crest, 0)*.78)
            y += spray*foam*(1+.12*air(t, 2, 14))
            y += .37*air(t, 404, 2190)*exp(-((t-4.21)/1.01)**2)
            water.put(start, y*fade(t, 1.05, 1.36), .112*strength, side*.92)
    for start, pitch_hz, pan in ((2.02, 855, -.57), (2.61, 914, -.38),
                                 (10.43, 1024, .56), (11.08, 912, .44)):
        t = clock(.84)
        bend = 1+.29*exp(-((t-.155)/.129)**2)-.18*t
        p = phase(pitch_hz*bend + 13*sin(46*t) + 8*air(t, 15, 67))
        cry = sin(p+.22*sin(1.01*p)) + .51*sin(p*2.023) + .22*air(t, 920, 2460)
        water.put(start, cry*fade(t, .086, .62)*exp(-t*2.8), .046, pan)
    # A suspended fourth returns to the same F-sharp chord as the memory pickup.
    changes = [(0, (38, 45, 54, 61)), (4, (35, 42, 50, 57)),
               (8, (37, 44, 54, 59)), (12, (42, 49, 58, 61))]
    for start, notes in changes:
        for j, note in enumerate(notes):
            keys.put(start+.38+.063*j, felt(note, 5.51), .074, -.37+.13*j)
    melody = ((.58, 66), (1.91, 73), (2.68, 78), (4.58, 76), (6.34, 73),
              (8.59, 68), (9.95, 66), (10.79, 65), (12.57, 66), (13.59, 73), (14.31, 78))
    for start, note in melody:
        keys.put(start, felt(note, 4.34), .113, .21)
    keys.reverb(3.19, .64)
    sea = water.data + keys.data
    sea -= sea.mean(axis=0)
    save("shore", .83*tanh(1.74*sea), SR)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    dialogue()
    signals()
    shore()
