"""Render the Black Ice squad's mono calls, steps and attack cues.

    blender -b --factory-startup --python-exit-code 1 -P art/pack_audio.py
"""
from pathlib import Path
import runpy
import wave

import numpy as np
from numpy import exp, sin, tanh

S = runpy.run_path(str(Path(__file__).with_name("score.py")))
SR, OUT, clock, phase = (S[n] for n in ("RATE", "OUT", "time", "phase"))
air, fade, room, band = (S[n] for n in ("air", "fade", "room", "band"))
rng = np.random.default_rng(59314)


def swell(t, center, width):
    return exp(-((t-center)/width)**2)


def shift(x, seconds):
    return np.pad(x, (round(seconds*SR), 0))[:len(x)]


def curve(t, *points):
    at, value = zip(*points)
    return np.interp(t, at, value)


def write(name, x, db, attack=.001, release=.044, wet=.19):
    # Leave room for the positional mixer and preserve contact transients.
    t = np.arange(len(x))/SR
    x = band(room(x, .49, wet), 33, 11800)*fade(t, attack, release)
    target = 10**(db/20)
    lo, hi = .005, 30.
    for _ in range(14):
        drive = (lo+hi)/2
        y = tanh(drive*x)
        if np.sqrt(np.mean(y*y))*.84 < target*np.max(abs(y)):
            lo = drive
        else:
            hi = drive
    y *= min(.84/np.max(abs(y)), target/np.sqrt(np.mean(y*y)))
    with wave.open(str(OUT / ("pack_"+name+".wav")), "wb") as f:
        f.setparams((1, 2, SR, 0, "NONE", ""))
        f.writeframes(np.rint(y*32767).astype("<i2").tobytes())
    print(f"{name:<10} {len(y)/SR:.3f} s  RMS {10*np.log10(np.mean(y*y)):.1f} dBFS  "
          f"peak {20*np.log10(abs(y).max()):.1f} dBFS")


def resonance(x, *bands):
    """Each tuple sets the frequency, bandwidth and level of one throat cavity."""
    n = 1 << (len(x)+800).bit_length()
    hz = np.fft.rfftfreq(n, 1/SR)
    response = sum(gain*swell(hz, center, width) for center, width, gain in bands)
    return np.fft.irfft(np.fft.rfft(x, n)*response, n)[:len(x)]


def throat(t, pitch, opening, size=1.):
    # Two folds vibrate at competing rates. A third, slower fold rattles in the air.
    wobble = 1+.18*air(t, 16, 81)+.058*sin(141*t)
    p = phase(pitch*wobble)
    q = phase(pitch*(1.394+.085*sin(31*t)+.033*air(t, 23, 64)))
    pulse = sin(p+.97*sin(q)) + .42*sin(2.01*p) + .33*sin(q+.53*sin(3*p))
    growl = tanh(4.6*pulse) + .69*air(t, 270, 3890)
    growl *= .64+.36*tanh(2.2*sin(phase(34+17*air(t, 16, 47))))
    shut = resonance(growl, (321*size,126,1.8), (739*size,184,1.1), (1968*size,371,.67))
    opened = resonance(growl, (633*size,237,1.72), (1256*size,253,1.31), (2700*size,506,.83))
    chest = .25*sin(p*.501)+.13*sin(p) + .24*air(t, 163, 650)
    snarl = .59*air(t, 1070, 2510) + .27*air(t, 2600, 5480)
    snarl *= .51+.43*sin(phase(49+14*air(t,16,61)))
    return opened*(.23+.49*opening) + shut*(1-.59*opening) + chest + snarl


def snap(t, hz, decay):
    p = phase(hz*(1+.45*exp(-189*t)))
    shell = sin(p)+.69*sin(2.37*p)+.47*sin(3.77*p)+.37*sin(5.121*p)
    return (shell+.86*air(t, 1750, 9780))*exp(-t*decay)*fade(t, .00031)


def impact(t, hz, decay):
    low = phase(hz+126*exp(-78*t)+18*air(t, 37, 146))
    body = sin(low)+.48*sin(1.915*low)+.44*air(t, hz*.64, hz*4)
    grit = air(t, 240, 2780)*exp(-decay*t*2.71)
    return (body*exp(-decay*t)+.71*grit)*fade(t, .00088)


def calls():
    for i in (0, 1):
        t = clock(.70)
        if i == 0:
            pitch = curve(t, (0, 72), (.117, 101), (.32, 73), (.395, 114), (.57, 63))
            jaw = swell(t,.135,.106)+.98*swell(t,.415,.079)
            contour = .93*swell(t,.162,.149)+.87*swell(t,.44,.099)
        else:
            pitch = curve(t, (0, 109), (.08, 81), (.19, 83), (.39, 119), (.58, 72))
            jaw = .81*swell(t,.058,.071)+swell(t,.34,.162)
            contour = .88*swell(t,.064,.053)+swell(t,.36,.179)
        x = throat(t, pitch, jaw, .79+.27*i)*contour
        # The short upward chirp distinguishes the leader from the answer.
        p = phase(524+978*swell(t,.417-.127*i,.071)+42*air(t,21,118))
        x += (.23+.17*i)*sin(p+1.22*sin(1.341*p))*swell(t,.383-.105*i,.066)
        if i:
            x += .58*sin(phase(752+383*swell(t,.466,.067)+48*sin(153*t)))*swell(t,.49,.057)
        else:
            x += .54*tanh(1.87*sin(phase(pitch)+.73*sin(231*t)))*swell(t,.196,.18)
        x += .25*air(t, 270, 880)*swell(t,.26,.23)
        x += .43*shift(x,.035)+.29*shift(x,.079)
        x += .31*snap(t, 535-41*i, 54)+.21*shift(snap(t,847,77),.036)
        write("call"+str(i), x, -12.15, .002, .105, .34)

        t = clock(.45)
        pitch = curve(t, (0, 284), (.069, 167), (.189, 233+48*i), (.345, 116))
        jaw = swell(t,.229,.106)
        envelope = swell(t,.049,.039)+.92*swell(t,.19+.045*i,.076+.02*i)
        voice = throat(t, pitch, jaw, 1.17+.112*i)
        p = phase(457+1301*swell(t,.16+.071*i,.098)+78*air(t, 34, 120))
        answer = (.88*voice+(.26+.29*i)*sin(p+1.1*sin(2.01*p)))*envelope
        if i:
            answer += .53*sin(phase(471+134*exp(-t*8)+16*sin(154*t)))*swell(t,.276,.066)
        else:
            answer += .41*voice*swell(t,.326,.034)
        answer += .55*shift(answer,.016)+.27*shift(answer,.056)
        for j in range(2+i):
            answer += .27*shift(snap(t, 1472+184*j, 94), .039*j)
        write("reply"+str(i), answer, -13.2, .0006, .075, .27)

    t = clock(.60)
    howl = throat(t, 87+253*exp(-5*t), .75*swell(t,.17,.189), 1.04)
    y = howl*swell(t,.153,.198)*(1-.63*swell(t,.168,.024))
    y += .62*sin(phase(539+153*exp(-7*t)))*(swell(t,.31,.036)+swell(t,.413,.051))
    write("loss", y+.19*shift(y,.071), -12.4, .006, .106, .41)


def motion():
    for side in (0, 1):
        # A heel plant, the rolling weight of the foot and a short scrape of ice.
        t = clock(.34)
        scuff = air(t, 728, 4250)*swell(t,.108+.014*side,.039)
        heavy = impact(t, 83-9*side, 21)+.68*shift(impact(t, 121,32),.054+.009*side)
        heavy = band(heavy, 46, 1040)
        for at in (.011, .077, .094, .137):
            heavy += .105*shift(snap(t, rng.uniform(550,1700), 76), at)
        write("ice"+str(side), heavy+.162*scuff, -16.1, wet=.148)

        t = clock(.237)
        legs = np.zeros_like(t)
        for j, at in enumerate((0, .026+.017*side, .085+.007*side, .135-.015*side)):
            tip = snap(t, rng.uniform(610,1120), 108)+.71*impact(t, 234,72)
            legs += (.85-.13*j)*shift(tip,at)
        servo = sin(phase(742+818*exp(-16*t)))+.41*air(t, 1800, 6780)
        write("widow"+str(side), legs+.22*servo*swell(t,.091,.045), -17., wet=.13)

        t = clock(.591)
        x = impact(t, 49+4*side, 8.4)+.62*shift(impact(t, 71, 19),.073+.012*side)
        x = band(x, 39, 920)+.41*sin(phase(52+77*exp(-t*44)))*exp(-t*8)
        # A hydraulic release trails the heavy contact. Loose plates settle later.
        x += .43*air(t,275,1570)*swell(t,.178,.09)
        x += .21*sin(phase(148+321*exp(-t*14)))*swell(t,.171,.074)
        for j, at in enumerate((.021, .096, .124, .177, .27, .34)):
            x += (.26-.028*j)*shift(snap(t,rng.uniform(240,620),36),at)
        write("boss"+str(side), x, -13.6, release=.128, wet=.36)

    t = clock(.552)
    pass_by = .77*air(t,124,743)+.31*air(t, 840,3390)
    wing = swell(t,.091,.072)+.67*swell(t,.259,.101)
    p = phase(178+422*exp(-t*10))
    flying = pass_by*wing+.34*sin(p+.84*sin(2.03*p))*swell(t,.191,.117)
    write("wraith", flying, -15., .035, .096, .28)


def warnings():
    # The ICE snarl rises under three colliding metal edges.
    t = clock(.44)
    p = phase(861+2190*t+147*air(t,52,211))
    drag = sin(p)+.47*sin(1.59*p)+.32*sin(2.77*p)+air(t,1350,7440)
    x = .48*snap(t, 813, 32)+.35*shift(snap(t, 1421, 38), .039)
    x += .41*drag*swell(t,.128,.092)
    x += throat(t, 93+189*swell(t,.199,.154),swell(t,.228,.123))*swell(t,.217,.158)
    write("slash", x, -11.5, .0006, .076)

    # Widow starts with a dry triplet, then accelerates into a warning trill.
    t = clock(.66)
    x = np.zeros_like(t)
    for j, at in enumerate((0,.052,.105,.187,.246,.294,.338,.377,.417,.449,.479,.51,.539,.565,.59)):
        x += (.91-.016*j)*shift(snap(t, 1510+197*(j%3), 90), at)
    rattle = sin(phase(917+2890*t+123*air(t, 57, 181)))+.73*air(t, 1780, 8280)
    x += .35*rattle*swell(t,.451,.127)*(.56+.44*sin(phase(18+34*t)))
    x += .39*throat(t, 149+168*t, swell(t, .478,.14),1.35)*swell(t,.37,.195)
    write("skitter", x, -11.9, .0004, .043, .18)

    # Wraith inverts a diving whistle into an intake of air.
    t = clock(.74)
    p = phase(247+725*exp(-19*t)+586*t*t)
    wail = sin(p+.75*sin(2.02*p))+.58*sin(1.053*p)+.42*sin(.49*p)
    whisper = .63*air(t,310,777)+.37*air(t,1340,1860)+.19*air(t,2870,6170)
    x = .61*wail*(.47+.52*exp(-14*t)+.53*t)
    x += whisper*(.42+.63*t)+.31*shift(x,.079)
    x += .21*room(whisper, .66, .73)[::-1]*swell(t,.58,.157)
    write("focus", x, -11.5, .012, .055, .36)

    # Boss fan. The second burst still lands inside the shortest enraged wind-up.
    t = clock(.94)
    brass = np.zeros_like(t)
    for hz in (154, 222, 309):
        p = phase(hz*(1-.09*exp(-99*t)+.014*sin(22*t)))
        brass += sin(p)+.47*sin(2*p)+.26*sin(3*p)
    pulses = .81*swell(t,.056,.056)+swell(t,.269,.083)+.69*swell(t,.633,.163)
    x = tanh(.91*brass)*pulses+.65*throat(t,74+14*sin(t*17),pulses,.79)*swell(t,.36,.293)
    for at in (0,.192,.489):
        x += shift(.27*snap(t,376,38)+.37*impact(t,96,29),at)
    write("volley", x, -10.8, .003, .123, .33)

    t = clock(1.04)
    orbit = phase(3.1+5.7*t*t)
    p = phase(46+79*t*t+51*exp(-27*t)+7*sin(orbit))
    core = .86*sin(p)+.34*sin(2*p)+.28*sin(3*p)
    swirl = sin(4*p+1.86*sin(orbit))+.45*sin(5.24*p)+.47*air(t,171,1100)
    x = core*(.76+.24*sin(orbit))+swirl*(.33+.29*sin(orbit+1.28))
    scream = throat(t, 108+185*t, swell(t,.719,.217),.89)
    x += .74*scream*t + .56*impact(t,76,24)
    write("nova", x, -10.55, .002, .106, .26)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    calls()
    motion()
    warnings()
