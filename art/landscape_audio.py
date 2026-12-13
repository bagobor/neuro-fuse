"""Synthesize the three 48-second soundscapes and the exploration signals.

    blender -b --factory-startup --python-exit-code 1 -P art/landscape_audio.py
"""
from pathlib import Path
import runpy
import wave

import numpy as np
from numpy import exp, sin, tanh

S = runpy.run_path(str(Path(__file__).with_name("score.py")))
SR, OUT, TAU = S["RATE"], S["OUT"], S["TAU"]
Track, time, phase, pitch = (S[k] for k in ("Track", "time", "phase", "pitch"))
fade, air, band, room = (S[k] for k in ("fade", "air", "band", "room"))
rng = np.random.default_rng(70428)


def hill(t, center, width):
    return exp(-((t-center)/width)**2)


def save(label, audio, target=-18):
    x = audio-audio.mean(axis=0)
    if len(x) < 48*SR:
        x *= fade(np.arange(len(x))/SR, .009, .122)[:, None]
    # Soft saturation leaves room for the music and the near-field effects.
    lo, hi = .001, 80.
    for _ in range(15):
        gain = (lo+hi)*.5
        if np.mean((.77*tanh(gain*x[::7]))**2) < 10**(target/10):
            lo = gain
        else:
            hi = gain
    y = .77*tanh(gain*x)
    if len(y) == 48*SR:
        # Put the edit point between quiet samples, away from nearby rain or sparks.
        motion = np.max(np.abs(np.diff(y[:1280],axis=0)),axis=1)
        y = np.roll(y, -1-int(motion.argmin()), axis=0)
    with wave.open(str(OUT / f"field_{label}.wav"), "wb") as wav:
        wav.setparams((2, 2, SR, 0, "NONE", ""))
        wav.writeframes(np.rint(y*32767).astype("<i2").tobytes())
    print(f"field_{label}   {len(y)/SR:6.2f}s   RMS {10*np.log10(np.mean(y*y)):.1f} dBFS   "
          f"peak {20*np.log10(np.max(abs(y))):.1f} dBFS")


def move(track, start, x, amplitude, pan):
    """Pan moving sources continuously. Track.put wraps both arrivals together."""
    for side in (-1, 1):
        track.put(start, x*np.sqrt((1+pan*side)*.5), amplitude, side)


def crystal(hz, seconds):
    t = time(seconds)
    p = TAU*t*hz
    modes = ((1., 1.), (1.0027, .58), (2.011, .32), (2.71, .15), (3.44, .074))
    y = sum(level*sin(p*r)*exp(-(2+r)*t/seconds) for r, level in modes)
    return band(y, 120, 3800)*fade(t, .009, seconds*.31)


def gusts(field, altitude):
    for j, at in enumerate((-3.8, 1.9, 7.5, 14.1, 18.4, 24.9, 31.3, 37.1, 41.8)):
        t = time(12)
        strength = (.78, .46, .67, .32, .55, .78, .38, .61, .53)[j]
        field.put(at, air(t,48,138)*fade(t,4.7,6.6), strength*.086)
        for side in (-1, 1):
            pressure = hill(t, 4.8+.78*side, 3.4)
            breeze = .72*air(t, 114, 365)+.27*air(t, 430, 1270)
            eddy = air(t, 186, 246)+.31*air(t, 501, 652)
            wind = (breeze+.37*eddy)*pressure*(1+.113*air(t,.78,3.7))
            field.put(at, wind*fade(t,2.73,3.42), strength*.094, side*.92)
        # Turbulence briefly finds a resonance in the struts overhead.
        center = altitude*rng.uniform(.78, 1.23)
        p = phase(center + 15*sin(t*.83+j)+2.6*air(t, 2, 13))
        singing = (sin(p)+.35*sin(2.009*p))*hill(t, 6.44, 1.79)
        field.put(at, singing*fade(t,1.4,2.45), .026, .57*(-1)**j)


def train(track, closest, direction, gain):
    t = time(11.)
    u = (t-5.5)/1.05
    distance = np.sqrt(1+u*u)
    radial = u/distance
    doppler = 1-.127*radial
    motor = phase(97*doppler+1.2*sin(t*2.16))
    rail = phase(482*doppler+8*sin(t*4.4)+2.55*air(t,12,39))
    wheels = .49*sin(motor)+.23*sin(motor*2.035)+.13*sin(rail+.27*sin(9*t))
    slipstream = .74*air(t,60,310)+.29*air(t,470,1890)
    y = (wheels+slipstream)*fade(t,2.55,3.03)/distance
    move(track, closest-5.5, y, gain, direction*radial*.91)
    for i in range(9):
        for offset in (0, .074):
            s = time(.37)
            rattle = (.41*air(s,97,660)+.21*air(s,1250,3030)+sin(phase(119+47*exp(-s*61))))
            pos = i*.321-1.33+offset
            track.put(closest+pos, rattle*exp(-s*24)*fade(s), .47*gain, direction*pos*.43)


def city():
    field, skyline = Track(48), Track(48)
    gusts(field, 337)
    train(skyline, 6.51, 1, .092)
    train(skyline, 27.92, -1, .069)
    train(skyline, 43.17, 1, .045)
    # Isolated drops on railings become rain sheets only during two squalls.
    for at, length in ((7.9, 14.), (28.3, 12.)):
        t = time(length)
        for side in (-1, 1):
            rain = .47*air(t,570,2420)+.18*air(t,1990,5980)
            field.put(at+.41*side, rain*fade(t,length*.48,length*.5), .044, side)
    for _ in range(510):
        at = rng.uniform(0,48)
        strength = .3+.7*max(hill(at,15,6),hill(at,34,5))
        t = time(.12)
        pitch_hz = rng.uniform(596,2370)
        splash = sin(phase(pitch_hz*(1-.24*exp(-170*t))))+.53*air(t, 1840,5710)
        x = splash*exp(-t*rng.uniform(55,133))*fade(t,.00068)
        field.put(at, x, strength*rng.uniform(.013,.058), rng.uniform(-.98,.98))
    for i, (at, note) in enumerate(((1.41,78),(2.09,85),(11.3,73),(18.41,81),(20.2,78),
                                    (23.71,66),(31.74,85),(36.22,76),(37.03,73),(45.22,78))):
        y = crystal(pitch(note), 2.92)
        skyline.put(at, y, .024, .71*(-1)**i)
        skyline.put(at+.4, y, .007, -.73*(-1)**i)
    skyline.reverb(2.67,.48)
    save(1, field.data+skyline.data)


def leviathan(track, at, seconds, pitch_hz, pan):
    t = time(seconds)
    u = t/seconds
    f = pitch_hz*(.72+.55*hill(u,.31,.22)+.16*hill(u,.71,.14)+.027*sin(22*t))
    p = phase(f+1.72*air(t, 2, 14))
    throat = sin(p+.92*sin(1.01*p))+.39*sin(.51*p)+.37*sin(2.014*p)
    mouth = .39*sin(3.03*p+.93*sin(12*t))+.23*sin(4.13*p)+.19*air(t,216,743)
    song = throat+mouth*hill(u,.47,.25)
    song *= fade(t,.22*seconds,.53*seconds)*(.87+.12*sin(5.3*t))
    move(track, at, song, .103, pan*(1-1.4*u))
    track.put(at+.61,song,.042,-.87*pan)
    track.put(at+1.31,band(song,74,270),.028,pan)


def cache():
    water, vault = Track(48), Track(48)
    for i in range(8):
        t = time(9.6)
        start = 6*i-1.88
        p = phase(57+.43*sin(3.8*t)+.13*i)
        pressure = .36+.53*sin(t*1.27+i)**4+.11*sin(t*13)
        motor = sin(p)+.41*sin(2.017*p)+.34*air(t,67,202)
        water.put(start,motor*pressure*fade(t,3.74,4.31),.063,.25*(-1)**i)
        for side in (-1,1):
            flow = air(t,64,266)+.21*air(t,381,923)
            water.put(start+.27*side,flow*fade(t,4.7,4.78),.033,side)
    for at, duration, freq, pan in ((1.11,6.3,164,-.69),(9.55,5.4,97,.74),
                                    (18.97,8.21,129,-.55),(29.03,5.8,196,.77),
                                    (36.85,7.5,82,.21),(41.3,6.35,151,-.76)):
        leviathan(vault,at,duration,freq,pan)
    # Air vents along the tiered beds release strings of different-sized bubbles.
    for start in (0.,4.36,8.02,13.4,15.83,19.37,23.13,27.62,31.12,34.3,39.84,46.23):
        pan = rng.uniform(-.69,.69)
        t = time(2.48)
        vent = (.68*air(t,143,546)+.28*air(t,500,1340))*fade(t,.39,2.06)
        water.put(start,vent,.052,pan)
        for _ in range(29):
            t = time(.34)
            age = rng.uniform(.053,2.41)
            hz = rng.uniform(296,1310)
            bubble = sin(phase(hz*(1-.29*exp(-113*t))))+.37*air(t,460,1480)
            decay = rng.uniform(25,58)
            water.put(start+age,bubble*exp(-decay*t)*fade(t,.0027),
                      rng.uniform(.013,.057),pan+.19*sin(age*3.1))
    for at in (8.11,23.06,36.02,46.21):
        t = time(2.3)
        valve = sin(phase(91+151*exp(-3.53*t)))+.44*air(t,238,1460)
        vault.put(at,valve*exp(-3.2*t)*fade(t,.093),.081,-.47)
        vault.put(at+.12,S["metal"](38,2.3),.041,.37)
    vault.reverb(3.86,.46)
    save(2,water.data+vault.data)


def belfry(hz):
    t = time(12.)
    # The hum, prime, minor third, fifth and nominal decay at different rates.
    modes = ((.5,.53,.33),(1.,1.,.48),(1.197,.6,.57),(1.51,.38,.51),
             (2.004,.61,.65),(2.734,.39,.95),(3.022,.25,1.16),(4.28,.17,1.88),
             (5.405,.164,2.71),(6.79,.11,3.45))
    toll = np.zeros_like(t)
    for ratio, amp, decay in modes:
        p = TAU*t*hz*ratio
        toll += amp*(sin(p)+.41*sin(p*1.0043))*exp(-decay*t)
    toll += air(t,90,770)*.73*exp(-t*9)
    return toll*fade(t,.026,2.9)


def godhead():
    wind, voices, bells = Track(48), Track(48), Track(48)
    gusts(wind, 172)
    for at, note, gain, pan in ((.74,37,.093,-.37),(8.36,44,.058,.68),(17.5,37,.065,-.37),
                               (27.14,33,.084,.32),(33.87,37,.069,-.37),(43.18,44,.046,.68)):
        y = belfry(pitch(note))
        bells.put(at, y, 1.34*gain, pan)
        bells.put(at+1.13, y, .32*gain, -.91*pan)
    for start, chord in ((-3.1,(49,56)),(6.2,(52,56,61)),(16.8,(45,52,61)),
                         (22.3,(44,56)),(30.04,(49,52,56)),(37.86,(44,51,56))):
        t = time(10.8)
        for i, note in enumerate(chord):
            for side in (-1,1):
                mouth = S["choir"](note,10.8,side)
                whisper = band(mouth,122,984)*fade(t,4.52,5.91)
                voices.put(start+i*.49+side*.21,whisper,.042,.79*side)
    for at in (2.46,7.66,14.37,20.36,22.64,28.9,36.03,41.2,46.01):
        pan = rng.uniform(-.86,.86)
        t = time(3.68)
        fire = (.61*air(t,117,454)+.19*air(t,557,1720))*fade(t,1.17,2.31)
        wind.put(at,fire*(1+.37*air(t,7,18)),.054,pan)
        for _ in range(21):
            t = time(.108)
            spark = air(t,805,4430)+.41*sin(phase(599+2134*exp(-122*t)))
            wind.put(at+rng.uniform(.49,2.74),spark*exp(-t*rng.uniform(70,186))*fade(t,.001),
                     rng.uniform(.007,.031),pan+rng.uniform(-.115,.115))
    voices.reverb(5.3,.72)
    bells.reverb(4.12,.51)
    save(3,wind.data+voices.data+bells.data)


def signals():
    t = time(.62)
    beacon = crystal(pitch(78),.62)*.69 + .38*sin(phase(342+28*(1-exp(-38*t))))*exp(-6*t)*fade(t,.019)
    answer = crystal(pitch(85),.475)
    beacon[-len(answer):] += .47*answer
    clue = np.column_stack([room(beacon,.28,.16) for _ in range(2)])
    save("clue",clue,-14.8)

    t = time(1.64)
    pulse = phase(53+143*exp(-26*t))
    release = tanh(1.8*sin(pulse)+.78*sin(2*pulse)+.49*air(t,151,635))*exp(-4.6*t)
    latch = .29*air(t,390,3610)*exp(-39*t)
    gate = np.zeros((len(t),2))
    for side in (0,1):
        channel = release+latch+.38*air(t,235,1560)*hill(t,.417+.11*side,.241)
        channel += .23*sin(phase(83+128*exp(-3.61*t)))*hill(t,.58,.23)
        for i, note in enumerate((42,49,54,66)):
            at = round((.572+i*.063+side*.015)*SR)
            channel[at:] += .21*crystal(pitch(note),1.37)[:len(t)-at]
        gate[:,side] = room(channel,1.15,.39)
    save("open",gate,-13.5)

    t = time(1.95)
    lore = np.zeros((len(t),2))
    for side in (0,1):
        y = .17*sin(TAU*pitch(54)*t)*fade(t,.34,1.33)
        for j, note in enumerate((78,85,88,85,90)):
            at = round((.15+j*.201+side*.009)*SR)
            y[:at] += .052*crystal(pitch(note),at/SR)[::-1]
            y[at:] += .21*crystal(pitch(note),1.98)[:len(y)-at]*exp(-t[:len(y)-at]*3.45)
        lore[:,side] = room(y,1.83,.42)
    save("lore",lore,-14.)


if __name__ == "__main__":
    OUT.mkdir(parents=True,exist_ok=True)
    city()
    cache()
    godhead()
    signals()
