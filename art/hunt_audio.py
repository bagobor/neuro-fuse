"""Render nine positional attack and movement sounds.

    blender -b --factory-startup --python-exit-code 1 -P art/hunt_audio.py
"""
from pathlib import Path
import runpy
import wave

import numpy as np
from numpy import exp, sin, tanh

pack = runpy.run_path(str(Path(__file__).with_name("pack_audio.py")))
SR, OUT, clock, phase, air, fade, band, room = (
    pack[k] for k in ("SR", "OUT", "clock", "phase", "air", "fade", "band", "room")
)
bell, delay, bend, impact = (pack[k] for k in ("swell", "shift", "curve", "impact"))
rng = np.random.default_rng(346070)


def render(name, t, signal, db, tail, wet):
    # Leave headroom for simultaneous sources. Limit only the loudest transients.
    x = band(room(signal, .71, wet), 35, 12100) * fade(t, .00072, tail)
    x *= 10**(db/20) / np.sqrt(np.mean(x*x))
    y = .87 * tanh(1.09*x/.87)
    with wave.open(str(OUT / f"hunt_{name}.wav"), "wb") as f:
        f.setparams((1, 2, SR, 0, "NONE", ""))
        f.writeframes(np.rint(y*32767).astype("<i2").tobytes())
    print(f"{name:8} {len(y)/SR:.3f} s   {10*np.log10(np.mean(y*y)):.2f} dBFS   "
          f"peak {np.max(abs(y)):.3f}")


def plate(t, pitch, decay, roughness=.17):
    """Inharmonic modes decay at different speeds after the initial strike."""
    p = phase(pitch*(1+.14*exp(-194*t)+.006*sin(78*t)))
    x = sum(sin(p*h+roughness*sin(p*2.575))*strength*exp(-decay*t*loss)
            for h, strength, loss in [(1, 1, 1), (1.53, .54, 1.7), (2.86, .37, .8),
                                      (3.39, .29, 1.23), (5.111, .27, 3.2)])
    return (x + .8*air(t, 940, 9360)*exp(-t*166))*fade(t, .00024)


def shrapnel(t, start, duration, count, pitch):
    x = np.zeros_like(t)
    for _ in range(count):
        age = rng.random()
        at = start + age*duration
        ring = plate(t, pitch*rng.uniform(.54, 1.36), rng.uniform(24, 115))
        x += delay(ring, at)*rng.uniform(.31, .85)*exp(-age*2.35)
    return x


def rush():
    t = clock(.86)
    # The pawls catch, the flywheel accelerates, then the air valve slams shut.
    x = .60*impact(t, 93, 17) + .68*plate(t, 338, 23)
    x += delay(.43*impact(t, 89, 22) + .52*plate(t, 647, 32), .143)
    x += .27*delay(plate(t, 971, 39), .172)
    pressure = bend(t, (0, .17), (.18, .43), (.47, .65), (.68, 1.), (.78, .85), (.82, 0))
    speed = phase(5.8 + 44*t**2 + 1.1*sin(34*t))
    shaft = phase(62+204*t**2+2.7*sin(speed)+9*air(t, 20, 58))
    motor = sin(shaft+.48*sin(shaft*1.46)) + .47*sin(shaft*2.04) + .23*sin(shaft*4.01)
    x += .76*tanh(1.46*motor)*pressure*(.72+.28*sin(speed))
    draw = .62*air(t, 162, 765) + .24*air(t, 840, 3610) + .16*air(t, 3600, 7400)
    x += draw*pressure*(.73-.17*sin(speed))*bell(t, .58, .32)
    growl = pack["throat"](t, 78+54*t, bell(t, .63, .14), .89)
    x += .35*growl*bell(t, .57, .176)
    rotor = phase(518+1254*t*t+23*sin(speed))
    x += .32*sin(rotor+.64*sin(3.24*rotor))*bell(t,.486,.163)
    x += delay(.36*plate(t, 921, 71)+.72*impact(t, 135, 43), .738)
    render("rush", t, x, -11.2, .063, .22)


def scythe():
    t = clock(.78)
    x = .73*plate(t, 1161, 21) + .76*impact(t, 189, 36)
    x += delay(.51*plate(t, 726, 24)+.48*impact(t, 103, 31), .108)
    # A second plate drags across the first. Scrape pitch follows the contact point.
    p = phase(322 + 1310*t**1.7+15*sin(179*t)+31*air(t, 42, 98))
    rasp = .67*sin(p+.63*sin(1.437*p))+.41*sin(p*1.947)+.16*sin(p*3.21)
    grit = .63*air(t, 741, 3340)+.31*air(t, 3310, 7990)
    envelope = bell(t, .36, .22)+.6*bell(t, .593, .087)
    x += (.64*rasp+grit)*envelope*(.73+.18*sin(phase(42+69*t)))
    x += .52*tanh(1.5*sin(.246*p))*bell(t, .49, .217)
    x += .61*delay(plate(t, 1779, 24), .62)+.35*delay(plate(t, 1021, 45), .674)
    render("scythe", t, x, -12.9, .073, .265)


def spiral():
    t = clock(.92)
    # Two sets of folding pinions speak in counterpoint.
    keys = np.zeros_like(t)
    for i, (start, hz) in enumerate(zip(
        (0, .132, .246, .37, .469, .558, .638, .708, .769, .821),
        (523, 784, 1047, 554, 831, 1109, 740, 988, 1480, 1976)
    )):
        p = phase(hz*(1-.059*exp(-147*t)+.003*sin(41*t)))
        note = sin(p+.41*exp(-31*t)*sin(p*2.76))+.27*sin(.505*p)+.31*sin(2.006*p)
        keys += delay(note*exp(-t*(11+i*.62))*fade(t, .005), start)
    orbit = phase(3.6+5*t+8*t*t)
    whistle = phase(234+18*sin(orbit)+431*t*t)
    wings = .64*air(t, 103, 949)+.26*air(t, 1230, 4560)
    x = .79*keys+.34*delay(keys,.071)+.23*delay(keys,.129)
    x += (wings+.43*sin(whistle+.53*sin(1.94*whistle)))*(.55+.33*sin(orbit))
    hiss = pack["resonance"](air(t, 250, 5700), (929,161,1.5), (2680,361,.83))
    x += (.51*hiss+.41*sin(whistle*.5))*bell(t, .606, .303)
    x += .41*room(keys[::-1], .54, .4)*bell(t, .528, .273)
    render("spiral", t, x, -12.45, .082, .30)


def quake():
    t = clock(1.05)
    x = .70*impact(t, 47, 9)+.44*plate(t, 173, 14)
    x += delay(.64*impact(t, 67, 14)+.34*plate(t, 241, 13), .193)
    swell = bend(t,(0,.27),(.23,.56),(.64,.85),(.9,1.),(.986,.03),(1.01,0))
    # Build a dissonant rising horn cluster above the pressure wave.
    horn = np.zeros_like(t)
    for i, (hz, power) in enumerate(((43.65,.88),(87.3,.57),(130.8,.49),(185,.34),(277.2,.19))):
        p = phase(hz*(.83+.49*t*t+.027*sin(26*t+i*1.9)))
        horn += power*(sin(p+.53*sin(p*2.018))+.37*sin(2*p)+.14*sin(4.03*p))
    x += .78*tanh(1.27*horn)*swell
    choir = sum(sin(phase(hz*(1+.017*sin(23*t+i)+.11*t*t)))*gain
                for i, (hz,gain) in enumerate(((130.8,.48),(196,.32),(277,.38),(392,.24))))
    x += choir*(.31+.68*bell(t,.702,.245))
    thunder = .85*air(t, 54, 186)+.38*air(t, 196, 662)+.24*air(t, 800, 2880)
    rattle = pack["throat"](t, 56+50*t, bell(t,.79,.22),.71)
    x += (.27*rattle+.32*thunder)*swell
    x += .39*shrapnel(t, .71, .27, 16, 927)
    render("quake", t, x, -10.35, .116, .39)


def slam():
    t = clock(1.4)
    p = phase(42+58*exp(-8*t)+162*exp(-103*t))
    x = 1.6*impact(t, 87, 10)+1.07*delay(impact(t, 45, 8.3), .052)
    x += 1.43*tanh(1.37*sin(p)+.62*sin(2.05*p))*exp(-6.4*t)
    x += .53*plate(t, 123, 10)+.52*delay(plate(t, 461, 15), .067)
    debris = shrapnel(t,.035,.84,38,1557)
    x += .53*debris+.34*delay(debris,.097)
    shock = .88*air(t,48,254)+.46*air(t, 163, 1037)+.26*air(t,1140,4270)
    x += 1.38*shock*(exp(-t*3.78)+.4*bell(t,.297,.062))
    x += .28*delay(x,.129)+.18*delay(x,.261)
    render("slam", t, x, -13.0, .31, .51)


def crash():
    t = clock(.65)
    x = 1.3*impact(t, 78, 13)+.93*plate(t, 288, 12)
    x += .56*delay(plate(t, 487, 16)+impact(t, 96, 12), .061)
    x += .51*shrapnel(t,.037,.39,14,1164)
    brake = phase(137+556*exp(-12*t)+19*air(t,41,95))
    x += (.48*sin(brake+.85*sin(2.59*brake))+.53*air(t, 487, 4374))*bell(t,.139,.117)
    x += .25*delay(x,.088)
    render("crash",t,x,-12.8,.15,.34)


def shear():
    t = clock(.45)
    p = phase(81+623*exp(-14*t))
    passby = .82*air(t,165,1243)*bell(t,.092,.061) + .33*air(t,1130,6930)*bell(t,.058,.054)
    x = passby+.65*tanh(1.34*sin(p)+.27*sin(p*3.92))*bell(t,.108,.083)
    x += .31*delay(plate(t,1422,12),.042)+.24*delay(plate(t,963,12),.106)
    x += .27*delay(passby,.081)
    render("shear",t,x,-13.6,.103,.18)


def veil():
    t = clock(.38)
    p = phase(326+759*exp(-13*t)+1271*t*t)
    veil = .74*air(t, 245, 2285)+.29*air(t,2220,8950)
    x = (.72*veil+.41*sin(p+.57*sin(2.52*p)))*bell(t,.093,.072)
    x += .57*sin(.26*p)*bell(t,.13,.086)
    x = .82*x+.36*delay(x,.046)+.25*delay(x,.073)
    x += .27*x[::-1]*bell(t, .281,.051)
    render("veil",t,x,-14.6,.059,.20)


def block():
    t = clock(.25)
    p = phase(972+1873*exp(-31*t))
    x = .86*plate(t, 1223, 19)+.70*impact(t, 215, 24)
    x += .52*delay(plate(t, 783, 28), .014)
    x += .45*sin(p+.44*sin(1.12*p))*bell(t,.047,.041)
    render("block",t,x,-14.55,.055,.13)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for cue in (rush, scythe, spiral, quake, slam, crash, shear, veil, block):
        cue()
