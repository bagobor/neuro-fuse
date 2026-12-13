"""Render the five attack tells with Blender's Python.

    blender -b --factory-startup -P art/tells.py
"""
from pathlib import Path
import runpy

import numpy as np
from numpy import exp, sin, tanh

# Share the sampler and room model without rebuilding the ability sounds.
audio = runpy.run_path(str(Path(__file__).with_name("extra_audio.py")))
clock, phase, noise = (audio[name] for name in ("clock", "phase", "noise"))
bell, delay, tail, save = (audio[name] for name in ("bell", "delay", "tail", "save"))


def slash():
    t = clock(.44)
    # A bright initial contact opens into three irregular, rising scrape tones.
    p = phase(849+2490*t+118*noise(t, 52, 250))
    drag = sin(p) + .58*sin(1.536*p) + .32*sin(2.43*p)
    metal = sin(14820*t)+.53*sin(19510*t)+.31*sin(29460*t)
    x = (.71*metal+.89*noise(t, 1300, 11100))*exp(-13*t)
    x += (.32*drag+.46*noise(t, 1050, 6200))*(.54+.39*sin(201*t)**2)
    x *= .34 + .72*bell(t, .131, .154)
    save("slash", tail(x, .19, .28), 1.08, .0007, .086)


def skitter():
    t = clock(.66)
    x = np.zeros_like(t)
    # The opening triplet has space between attacks. The last clicks crowd together.
    timings = (.001, .051, .103, .194, .223, .255, .316, .389, .431,
               .470, .504, .535, .564, .591, .617)
    for i, start in enumerate(timings):
        p = phase(2280+236*(i%3)+436*exp(-194*t))
        shell = .74*sin(p+.73*sin(2.51*p)) + .92*noise(t, 1930, 10200)
        click = shell*exp(-83*t) + .38*sin(.44*p)*exp(-73*t)
        x += delay(click*np.minimum(1, 2600*t), start)
    x += .21*noise(t, 2580, 7180)*(.6+.4*sin(167*t))*bell(t, .41, .18)
    save("skitter", tail(x, .11, .25), 1.64, .0005, .023)


def focus():
    t = clock(.74)
    p = phase(288+615*exp(-19*t)+510*t*t)
    # A downward bend under the first breath turns into a sustained intake.
    air = noise(t, 235, 890) + .42*noise(t, 2200, 5610)
    vowel = sin(p+.61*sin(2.006*p))+.46*sin(1.048*p)
    swell = .23+.55*exp(-8*t)+1.43*t*t
    x = (.43*air+.53*vowel)*swell + .32*sin(.5*p)
    x += .22*delay(x, .071) + .14*delay(x, .117)
    save("focus", tail(x, .36, .61), 1.02, .009, .037)


def volley():
    t = clock(.80)
    # Detuned brass fans out into an augmented fourth above the opening chord.
    x = np.zeros_like(t)
    for i, f in enumerate((174.6, 261.6, 349.2)):
        p = phase(f*(1-.12*exp(-91*t)+.007*sin(28*t+i)))
        horn = sin(p)+.41*sin(2*p)+.22*sin(3*p)+.14*sin(5*p)
        x += delay(horn*np.minimum(1, 145*t), i*.008)
    horn = tanh(.93*x)
    pulse = .36+.66*bell(t, .079, .075)+.62*bell(t, .308, .106)+.61*bell(t, .642, .14)
    fan = sin(phase(437+78*t)) + .45*sin(phase(586+29*t))
    x = horn*pulse + .39*fan*t + .19*noise(t, 620, 2240)*exp(-8*t)
    save("volley", tail(x, .25, .49), .81, .005, .073)


def nova():
    t = clock(.86)
    # The upper partials keep the orbit audible on laptop speakers.
    spin = phase(3.3+5.67*t*t)
    p = phase(49+78*t*t+31*exp(-22*t)+5.6*sin(spin))
    bass = .74*sin(p) + .33*sin(2*p) + .29*sin(3*p)
    orbit = sin(4*p+1.45*sin(spin)) + .45*sin(6*p+.8*sin(3*spin))
    wind = .37*noise(t, 147, 790) + .14*noise(t, 960, 4100)
    x = bass*(.78+.24*sin(spin)) + (.38*orbit+wind)*(.51+.45*sin(spin+1))
    x += .37*sin(phase(94+488*t**3))*t
    save("nova", tail(x, .18, .57), .95, .008, .052)


if __name__ == "__main__":
    audio["DEST"].mkdir(parents=True, exist_ok=True)
    slash()
    skitter()
    focus()
    volley()
    nova()
