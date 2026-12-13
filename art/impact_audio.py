"""Synthesize first-person cues with Blender's Python and NumPy.

    blender -b --factory-startup --python-exit-code 1 -P art/impact_audio.py
"""

from pathlib import Path
import wave

import numpy as np
from numpy import exp, sin, tanh

OUT = Path(__file__).resolve().parents[1] / "assets" / "audio"
SR = 32000
FS = SR * 2
TAU = 2 * np.pi
rng = np.random.default_rng(909210)


def clock(length):
    return np.arange(round(SR * length) * 2, dtype=np.float64) / FS


def phase(hz):
    return np.cumsum(hz) * TAU / FS


def shift(x, lag):
    count = round(lag * FS)
    return np.pad(x, (count, 0))[:len(x)]


def bell(t, at, width):
    return exp(-((t - at) / width) ** 2)


def hit(t, decay, rise=.0004):
    return (1. - exp(-t / rise)) * exp(-t / decay)


def filter_shape(x, freq, mag):
    count = 1 << (len(x) + 511).bit_length()
    bins = np.fft.rfftfreq(count, 1. / FS)
    response = np.interp(bins, freq, mag)
    return np.fft.irfft(np.fft.rfft(x, count) * response, count)[:len(x)]


def air(t, low, high):
    x = filter_shape(rng.standard_normal(len(t)), (0, low*.69, low, high, high*1.32),
                     (0., 0., 1., 1., 0.))
    return x / np.std(x)


def modes(t, root, ratios, decay, roughness=0.):
    """Excite a bank of slightly detuned surface modes with a shared impulse."""
    wavelet = np.zeros_like(t)
    for i, mult in enumerate(ratios):
        hz = root * mult * (1. + rng.uniform(-.004, .004))
        p = TAU * hz * t + rng.uniform(-.8, .8)
        if roughness:
            p += roughness * exp(-t*55.) * sin(p*1.38)
        decay_time = decay * rng.uniform(.83, 1.15) / (1. + i*.22)
        wavelet += sin(p) * hit(t, decay_time, .00025) / (1. + .31*i)
    return wavelet


def impact(t, base, decay, drop=1.):
    p = phase(base*(1. + drop*(1.82*exp(-54*t) + 5.83*exp(-322*t))))
    return (sin(p) + .43*sin(2.04*p) + .21*sin(3.08*p)) * hit(t, decay, .0005)


def room(x, length, mix):
    """A set of early reflections opens into a diffuse, high-damped tail."""
    t = clock(length)
    ir = air(t, 155, 4300) * exp(-6.2*t/length) * np.minimum(t/.032, 1.)
    ir[:round(.021*FS)] = 0.
    ir /= np.linalg.norm(ir)
    for dt, strength in [(0.009, .38), (.016, -.21), (.026, .31), (.047, .28), (.082, -.18)]:
        ir[round((dt + rng.uniform(-.0013, .0013))*FS)] += strength
    n = 1 << (len(x)+len(ir)).bit_length()
    diffuse = np.fft.irfft(np.fft.rfft(x, n) * np.fft.rfft(ir, n), n)[:len(x)]
    return x + mix * diffuse


def save(name, x, drive=1., ceiling=.84, highpass=40, fall=.032):
    # Saturate at 64 kHz, then reject frequencies above the target Nyquist limit.
    x = filter_shape(x, (0, highpass*.51, highpass, 130., 760., 1900., 3200., 7000., 14200., 16000.),
                     (0., 0., .9, 1., .92, 1.01, .82, .78, .43, 0.))
    x = tanh(x * drive)
    x = filter_shape(x, (0, 17., 34., 12400., 14300., 15500., 16000.),
                     (0., 0., 1., 1., .76, .04, 0.))[::2]
    t = np.arange(len(x)) / SR
    x *= np.clip(t / .00028, 0, 1) * np.clip((t[-1]-t) / fall, 0, 1)**1.6
    x *= ceiling / np.max(np.abs(x))
    assert np.all(np.isfinite(x)) and np.max(abs(x)) < .95
    with wave.open(str(OUT / ("fx_" + name + ".wav")), "wb") as wav:
        wav.setparams((1, 2, SR, 0, "NONE", ""))
        wav.writeframes(np.rint(x*32767.).astype("<i2").tobytes())
    db = lambda a: 10*np.log10(np.mean(a*a) + 1.e-14)
    print(f"fx_{name:10} {len(x) / SR:5.3f}s  rms {db(x):5.1f} dBFS  "
          f"first 50 ms {db(x[:1600]):5.1f}  peak {20*np.log10(ceiling):5.1f}", flush=True)


def pulse(index):
    t = clock(.305)
    bend = (1., .961, 1.047)[index]
    # The first strike is shared by all three voices. The return clack shifts in pitch and time.
    body = 1.12 * impact(t, 84*bend, .041, 1.15)
    p = phase((117. + 734.*exp(-55.*t) + 2107.*exp(-590.*t))*bend)
    discharge = sin(p + 1.92*exp(-33*t)*sin(p*2.131)) + .45*sin(3.12*p)
    shock = .72*air(t, 350, 4070)*hit(t, .018) + .83*air(t, 2100, 10700)*hit(t, .004)
    pin = modes(t, 976*bend, [1., 1.86, 2.77, 3.58], .011, .91)
    fizz = modes(t, 664/bend, [1., 1.282, 1.98, 3.72], .047, .44)
    return_time = (.041, .049, .038)[index]
    x = shock + body + .67*discharge*hit(t, .031) + .23*pin
    x += .31*air(t, 108, 1210)*hit(t, .053, .002)
    x += shift(.23*pin + .17*fizz + .25*air(t, 840, 5200)*hit(t, .011), return_time)
    x += .105*shift(fizz, .074 + index*.003)
    wire = phase((493. + 1430.*exp(-42.*t))*bend)
    x += .29*shift(sin(wire + .52*sin(2.56*wire))*hit(t, .042, .0012), .016)
    save("pulse"+str(index), room(x, .29, .13), 1.93, .78, 54.)


def volt():
    t = clock(.48)
    # The charge breaks into uneven micro-arcs with an audible pitch fall.
    pulses = [.0007, .005, .0108, .0224, .028, .044, .073, .083, .101, .123, .167, .21, .225]
    crackle = sum(bell(t, s, .0014 + rng.uniform(0, .0024)) for s in pulses)
    bent = phase(115. + 1047.*exp(-25.*t) + 73.*air(t, 23., 114.))
    coil = sin(bent + 2.4*sin(2.37*bent) + .54*sin(6.*bent))
    glow = sin(phase(690. + 390.*sin(44*t) + 83.*air(t, 30, 219)))
    glow += .65*sin(phase(1581. + 511.*sin(110*t) + 134.*air(t, 66, 320)))
    sparks = .92*air(t, 2600, 11400) + .52*air(t, 511, 2040)
    x = .63*impact(t, 98., .057) + .23*glow*hit(t, .076)
    x += (coil*(.64+.74*crackle) + sparks*(.14+.76*crackle))*hit(t, .109)
    x += .37*shift(modes(t, 1720, [1., 1.53, 2.74], .025), .083)
    x += .25*shift(modes(t, 640, [1., 2.19, 3.66], .042), .146)
    # A receding high harmonic keeps the arc audible after the first snap.
    track = phase(378.+2013.*exp(-12.*t)+28.*air(t,20,130))
    branch = sin(track + .25*sin(track*2.414))
    thread = phase(306.+139.*sin(43*t)+20.*air(t,20,100))
    field = sin(thread+.55*sin(2.78*thread))
    x += .71*branch*hit(t,.134,.0023)
    x += .50*bell(t,.177,.080)*field*(.64+.35*tanh(4*sin(226*t)))
    x += shift(.27*branch*hit(t,.094,.006),.112)
    save("volt", room(x, .32, .23), 1.48, .81)


def null():
    t = clock(1.08)
    start = .084
    suck = sin(phase(113.+1840.*(t/start)**2 * (t < start)))
    suck = (.7*suck + .61*air(t, 245., 3030.))*bell(t, .067, .032)*np.clip((start-t)*168, 0, 1)
    pulled = phase(38. + 78.*exp(-12.*t) + 418.*exp(-111.*t))
    gravity = sin(pulled) + .52*sin(pulled*2.01) + .29*sin(pulled*3.035)
    tear = air(t, 90, 1120)*hit(t, .087) + .56*air(t, 2700, 7900)*hit(t, .018)
    x = .56*suck + .59*impact(t, 145., .036)
    x += .38*air(t, 980, 4800)*hit(t, .016)
    x += shift(1.17*gravity*hit(t, .189) + .66*tear, start)
    for i, amt in enumerate([1., .992, 1.49]):
        p = phase((104 + 462.*exp(-7.6*t))*amt)
        howl = sin(p + sin(3.59*p)*1.6 + .52*sin(p*.27))
        x += .18*shift(howl*hit(t,.26,.017), start+i*.019)
    x += .18*shift(impact(t, 53, .167, .4), .393)
    save("null", room(x, .77, .25), 1.6, .86, 34., .11)


def shatter():
    t = clock(.901)
    x = 1.18*impact(t, 58., .125, 1.11)
    x += .62*modes(t, 122., [1., 1.66, 2.92, 5.25], .08, 1.8)
    # The impacts split in a staggered cascade that opens into a shower of glass.
    for i, lag in enumerate([0, .003, .0088, .015, .026, .038, .073]):
        blast = air(t, 304, 4571)*hit(t, .026) + .75*air(t, 3300, 11900)*hit(t, .008)
        x += shift(.51*blast + .29*impact(t, 116.+i*17., .042,.72), lag)
    splinters = np.zeros_like(t)
    for at in sorted(rng.uniform(.037, .36, 19)):
        root = rng.uniform(1470, 3930)
        splinters += .24*shift(modes(t, root, [1., 1.42, 2.36], rng.uniform(.018, .085)), at)
    x += splinters*exp(-4.55*t)
    x += shift(.22*modes(t, 425, [1., 1.55, 2.42, 3.87], .066) +
               .31*air(t, 420, 4110)*hit(t, .020), .187)
    x += shift(.19*impact(t, 68, .056, .49), .249)
    save("shatter", room(x, .81, .29), 1.39, .84, 41., .085)


def injuries():
    t = clock(.312)
    # Leave room for the firing transient. The fifth resolves above it.
    head = .73*air(t, 3600, 12300)*hit(t,.008) + .49*impact(t, 262., .017)
    head += .56*shift(modes(t, 1848., [1., 1.487, 2.243], .052), .014)
    head += .41*shift(modes(t, 2781., [1., 1.33, 1.997], .042), .042)
    head += .33*shift(air(t, 2970, 7040)*hit(t, .014), .029)
    save("head", shift(room(head, .24, .16), .014), 1.34, .79, 110.)

    t = clock(.253)
    p = phase(191. + 506.*exp(-83.*t))
    core = .76*sin(p+1.69*sin(p*1.42))*hit(t,.039)
    core += .46*air(t, 340, 1700)*hit(t,.037) + .52*air(t, 2300, 6800)*hit(t,.009)
    core += shift(.56*modes(t, 855., [1.,1.512,2.707],.025,.67), .012)
    core += shift(.45*air(t, 540, 2800)*hit(t,.017), .043)
    save("core", shift(room(core, .207, .13), .011), 1.44, .72, 68.)

    for index in range(2):
        t = clock(.258)
        shell = modes(t, [524., 617.][index], [1., 1.81, 2.56, 3.87, 5.23, 9.1], .043, .44)
        edge = .56*air(t, 1550, 10240)*hit(t,.014) + .68*shell
        pop = .3*impact(t, 262., .025, .35) + .30*air(t, 1770, 5610)*hit(t,.012)
        x = edge + shift(pop, .021+index*.006) + .27*shift(shell, .056-index*.010)
        save("plate"+str(index), shift(room(x,.29,.14), .012), 1.12, .73, 148.)


def fracture(index):
    t = clock(1.16)
    ratio = (1., .873)[index]
    x = .85*impact(t, 65*ratio, .102)
    x += .71*air(t, 280, 3150)*hit(t,.065) + .42*air(t, 2900, 7940)*hit(t,.028)
    # Swarm of resonant cracks. High, fine fragments disappear before the low groan.
    bright = np.zeros_like(t)
    for i in range(60):
        at = rng.uniform(0., 1.)**1.8 * .63 + .029
        hz = rng.uniform(880., 5680.) * ratio
        life = rng.uniform(.022, .079)
        part = modes(t, hz, [1., 1.319, 2.24], life)
        part += .36*air(t, 2450, 10300)*hit(t, .004)
        bright += shift(part, at)*rng.uniform(.09,.21)
    x += .76*bright*exp(-2.6*t)
    melt = phase(ratio*(2420.*exp(-6.2*t) + 141.) + 43.*air(t, 16, 115))
    x += .19*shift(sin(melt+.5*sin(1.98*melt))*bell(t,.241,.15), .122)
    p = phase(ratio*(72 + 348*exp(-7*t)) + 8*air(t, 13, 68))
    flutter = .64+.33*tanh(3.1*sin(phase(26.+75.*t)))
    tearing = tanh(1.6*sin(p + 3.4*sin(p*1.382)) + .79*sin(p*2.69))
    x += .56*flutter*tearing*hit(t, .269,.027)
    x += .16*air(t, 260, 1210)*hit(t, .29, .022)
    x += .35*shift(impact(t, 53., .101, .68), .118+.035*index)
    x += .21*shift(modes(t, 233*ratio, [1.,1.49,2.004,3.17], .131), .26)
    save("break"+str(index), shift(room(x,.78,.34),.037), 1.46,.82,48.,.115)


def boot(index):
    heavy = index==2
    t = clock(.646 if heavy else .367)
    root = (94., 102., 71.)[index]
    lag = (.028, .037, .043)[index]
    rub = .25 * air(t, 290, 1330) * hit(t, .039, .002)
    slap = .7*impact(t, root, .046, .65) + .47*air(t, 155, 940)*hit(t, .023)
    slap += .22*air(t, 1230, 4400)*hit(t, .008)
    deck = modes(t, root*1.73, [1., 1.56, 2.24, 4.85, 7.77], .072)
    x = rub + .77*slap + .195*deck + shift(.46*slap + .105*deck, lag)
    # Shoe compression, sole drag, then the small click of a stiff heel.
    x += .38*air(t, 96, 430)*hit(t, .044,.002)
    tread = air(t, 470, 2600)*hit(t, .031, .004)
    x += shift(.24*tread + .09*air(t, 2650, 9840)*hit(t,.029,.011), lag)
    x += shift(.19*air(t, 150,1100)*hit(t, .020), .071 + .005*index)
    for i, at in enumerate([.038+lag,.06+lag,.117]):
        clink = modes(t, root*(12.06+2.1*i), [1., 1.72], .012)
        x += shift(.11*clink+.13*air(t, 980, 7320)*hit(t, .008), at)
    if heavy:
        x += .82*impact(t, 52, .118, .47)
        x += shift(.39*air(t, 137, 1130)*hit(t, .094), .037)
        x += shift(.34*modes(t, 346, [1.,1.32,2.42,3.71], .078, .31), .124)
    save("land" if heavy else "step"+str(index), room(x,.41,.17),
         1.54 if heavy else 1.14, .81 if heavy else .72, 44., .062)


def flyby():
    t = clock(.338)
    travel = t-.074
    doppler = travel/np.sqrt(travel**2+.00043)
    p = phase(1077. - 710.*doppler + air(t, 41., 220.)*57.)
    whiz = sin(p + .76*sin(p*2.17))
    pressure = air(t, 110, 840)
    rush = air(t, 1100, 5140)
    x = .43*whiz * bell(t, .065,.048) + .67*pressure*bell(t,.088,.032)
    x += .41*rush*bell(t,.072,.033) + .41*shift(impact(t, 119., .028, .28), .073)
    save("flyby", room(x,.25,.13), 1.26, .75, 88.)


if __name__ == '__main__':
    OUT.mkdir(exist_ok=True, parents=True)
    for k in range(3):
        pulse(k)
    volt()
    null()
    shatter()
    injuries()
    for k in range(2):
        fracture(k)
    for k in range(3):
        boot(k)
    flyby()
