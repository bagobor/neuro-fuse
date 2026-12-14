"""Render the six chapter and ending mixes from the screenplay and dry speech.

    blender -b --factory-startup --python-exit-code 1 -P art/reel_score.py
"""
from pathlib import Path
import csv
import runpy
import wave

import numpy as np
from numpy import exp, sin, tanh

ART = Path(__file__).resolve().parent
F = runpy.run_path(str(ART / "flash_audio.py"))
M = F["M"]
S = M["score"]
T, hz, phase, air, band, fade, room = (S[k] for k in
                                      ("time", "pitch", "phase", "air", "band", "fade", "room"))
bell, hit, click, surf = (F[k] for k in ("bell", "hit", "switch", "surf"))
RATE, SR = S["RATE"], 24000
TAU = 2*np.pi
LENGTH = (36, 36, 36, 18, 14, 28)
RNG = np.random.default_rng(31427)


def envelope(t, *points):
    time, value = zip(*points)
    return np.interp(t, time, value)


def norm(x, target=1.):
    return x * (target/max(1e-8, np.sqrt(np.mean(x*x))))


def reflect(x, dt, fs=RATE):
    # Fractional delays let reflections drift without moving the dry line.
    samples = np.arange(len(x))
    return np.interp(samples-dt*fs, samples, x, left=0., right=0.)


def glass(note, span):
    t = T(span)
    p = hz(note)*TAU*t
    x = sum(sin(p*h)*exp(-t*k)*v for h, k, v in
            ((1, .98, .81), (2.712, 1.47, .34), (3.014, 1.77, .27),
             (4.984, 2.39, .31), (5.83, 4.8, .13), (7.013, 2.18, .06)))
    return (x+.27*air(t, 1330, 7770)*exp(-t*91))*fade(t, .0013, .24)


def bow(note, length, side, brass):
    """Vary bow pressure, vibrato and the starting phase across the section."""
    t = T(length)
    v = RNG.uniform(0, TAU)
    vibrato = .0032*sin(t*(29.9+side)+v)*(1-exp(-2*t))
    p = phase(hz(note)*(1.+.0034*side+vibrato+.0017*sin(5*t+v)))
    pressure = (.61+.33*sin(np.pi*t/length)+.06*air(t, 4, 17))
    reed = sin(p+pressure*(.38+brass)*sin(p+.23*sin(12*t+v)))
    reed += .33*sin(2.006*p+.29*sin(v+5*t))+.12*sin(3.011*p+v)
    reed += .12*sin(5*p+.8*sin(25*t))+.044*air(t, 470, 2880)
    x = tanh(reed*pressure*(.92+brass*.6))
    return x*fade(t, min(length*.39, .92), min(length*.43, 1.29))


def shutter(t, tone):
    p = phase(tone*(1+.55*exp(-t*124)))
    x = (sin(p) + .57*sin(p*2.36) + .28*sin(p*4.74))*exp(-37*t)
    return (x+.71*air(t, 650, 4980)*exp(-95*t))*fade(t, .0005, .029)


def speak(samples, speaker, reel):
    """The radio channel recedes until Ada and Ren share the same acoustic space."""
    t = np.arange(len(samples))/SR
    dry = norm(samples)
    filt = M["ada"]["band"]
    depth = (1., .82, .49, 1., .24, .02)[reel-1] if speaker.casefold()=="ada" else 0.
    core = filt(dry, 78+64*depth, 8760-4180*depth)
    core += .22*filt(dry, 920, 3890) + .19*(1-depth)*filt(dry, 117, 395)
    core = norm(tanh(core*.39), .227)
    double = reflect(core, .029+.0034*sin(14*t)+.0015*sin(47*t), SR)
    salt = np.repeat(np.rint(core[::3]*46.)/46., 3)[:len(t)]
    core += depth*(.19*double+.17*(salt-core))
    outputs = []
    for side in (-1., 1.):
        echo = reflect(core, .027+.007*side, SR)*.072
        echo += reflect(core, .075-.014*side, SR)*.054
        echo += depth*(.18*reflect(core, .115+.037*side, SR)
                       +.101*reflect(core, .259-.043*side, SR))
        noise = filt(RNG.normal(size=len(t)), 1250, 5540)
        echo += depth*noise*(.011+.063*bell(t,.04,.021)+.031*bell(t,t[-1]-.045,.025))
        outputs.append((core+echo)*fade(t,.003,.023))
    return np.stack(outputs, axis=1)


def load_voices():
    with wave.open(str(ART/"lines.wav"), "rb") as stream:
        if stream.getparams()[:3] != (1, 2, SR):
            raise ValueError("Expected mono PCM16 at 24 kHz")
        raw = np.frombuffer(stream.readframes(stream.getnframes()), "<i2")/32768.
    voices = [[] for _ in LENGTH]
    with (ART/"screenplay.tsv").open(encoding="utf8") as source:
        for row in csv.reader(source, delimiter="\t", quoting=csv.QUOTE_NONE):
            if not row or row[0].startswith("#") or row[0].lower()=="reel":
                continue
            reel, at, speaker, text, offset, samples = row
            reel, offset, samples = int(reel), int(offset), int(samples)
            start = round(float(at)*SR)
            if not (1 <= reel <= len(LENGTH) and 0 <= start < start+samples <= LENGTH[reel-1]*SR
                    and 0 <= offset < offset+samples <= len(raw)):
                raise ValueError(f"Invalid reel/offset for {text!r}")
            voices[reel-1].append((start, speaker, raw[offset:offset+samples]))
    return voices


class Scene(F["Film"]):
    """Separate music, spot effects and voice so effects can outlive a score cut."""
    def __init__(self, index, lines):
        self.index = index
        self.lines = lines
        self.seconds = LENGTH[index-1]
        self.music = np.zeros((self.seconds*RATE, 2))
        self.foley = np.zeros_like(self.music)
        self.level = np.ones(len(self.music))
        self.space = (1.86, 2.62, 4.82, 2.45, 1.85, 3.34)[index-1]

    def strings(self, at, length, notes, level, brass=0.):
        for n, note in enumerate(notes):
            for side in (-1., 1.):
                self.put(at+.031*n+.009*side, bow(note,length,side,brass),
                         level/(1+.133*n), side*min(.86,.28+.17*n))

    def bells(self, at, notes, spacing=.37, gain=.11, pan=.61):
        for j,note in enumerate(notes):
            self.put(at+spacing*j,glass(note,3.7),gain*(1-.08*j),(-1)**j*pan)

    def sweep(self, at, length, level, direction=1.):
        t = T(length)
        whoosh = .7*air(t, 62, 383)+.35*air(t, 415, 2132)+.12*air(t, 2050, 7130)
        bend = phase(59+231*t/length+4*sin(t*12))
        x = (whoosh+.41*sin(bend+.44*sin(bend*1.97)))*fade(t,.87*length,.11*length)
        self.spot(at-length,x,level,(-.86*direction,.86*direction))

    def boom(self, at, note, level):
        t = T(3.65)
        p = phase(hz(note)+132*exp(-t*45)+19*exp(-t*3.2))
        x = tanh(1.3*sin(p)+.63*sin(2.022*p))*exp(-2.17*t)
        grit = (.64*air(t, 72, 322)+.34*air(t, 423, 4060))*exp(-5.4*t)
        self.spot(at, room((x+grit)*fade(t,.003,.39),self.space,.36),level)
        self.spot(at+.032, hit(83), level*.61, -.27)

    def cut(self, *points):
        self.level *= envelope(T(self.seconds),*points)

    def finish(self):
        t = np.arange(SR*self.seconds)/SR
        voice = np.zeros((len(t),2))
        duck = np.zeros(len(t))
        for start, speaker, x in self.lines:
            voice[start:start+len(x)] += speak(x,speaker,self.index)
            close = (start+len(x))/SR
            window = np.minimum((t-start/SR+.23)/.275, (close+.68-t)/.89)
            duck = np.maximum(duck, np.clip(window, 0, 1))

        # Keep the score wide. Clear space for consonants between 500 and 4000 Hz.
        for ch in (0, 1):
            self.music[:,ch] = room(self.music[:,ch], self.space, .34)
            self.foley[:,ch] = room(self.foley[:,ch], .54*self.space,.117)
        self.music *= self.level[:,None]
        mixed = np.zeros_like(voice)
        for stem, amount in ((self.music,.51),(self.foley,.47)):
            stem *= fade(T(self.seconds),.069,.29)[:,None]
            stem = np.fft.irfft(np.fft.rfft(stem,axis=0),len(t),axis=0)*(SR/RATE)
            for ch in (0,1):
                stem[:,ch] -= .23*duck*M["ada"]["band"](stem[:,ch],510,4090)
            mixed += stem*(1-amount*duck[:,None])

        exposed = mixed[duck<.16]
        if len(exposed) < SR//3:
            exposed = mixed
        gain = np.clip(.13/np.sqrt(np.mean(exposed**2)), .66,1.57)
        mixed *= gain
        # Keep incidental transients below a speaking mouth. The glass knocks
        # and exposed impacts retain their full dynamic range in dialogue gaps.
        cap = .39
        mixed += duck[:,None]*(cap*tanh(mixed/cap)-mixed)
        if np.max(duck)>0.:
            active = duck>.86
            ratio = 10*np.log10(np.mean(voice[active]**2)/np.mean(mixed[active]**2))
            print(f"Reel {self.index}, {len(self.lines)} takes, dialogue margin {ratio:.2f} dB")
        mix = .92*tanh((voice*1.08+mixed)/.92)
        mix *= fade(t,.028,.137)[:,None]
        return mix


def rain(s, length):
    t = T(length)
    for side in (-1.,1.):
        drops = air(t, 460, 5100)+.46*air(t, 2710, 9200)
        s.spot(0, drops*(.73+.26*sin(.79*t+side)),.023,.91*side)
        for _ in range(round(length*5)):
            u = T(.116)
            glass_hit = sin(phase(RNG.uniform(614,2900)*(1-.3*exp(-u*85))))
            x = (glass_hit+.37*air(u, 1080, 4610))*exp(-u*RNG.uniform(54,108))
            s.spot(RNG.uniform(.03,length-.3),x*fade(u,.001),RNG.uniform(.018,.061),
                   side*RNG.uniform(.24,.97))


def rails(s, at, length, reverse=False):
    t = T(length)
    speed = envelope(t,(0,1.),(length*.4,.87),(length*.73,.62),(length,.16))
    pulse = phase(12.8*speed)
    p = phase(53+44*speed+1.73*sin(t*7.2))
    floor = (.41*sin(p)+.39*sin(2.0032*p)+air(t, 54, 190)*.61)*(.71+.29*sin(pulse))
    x = floor+.57*air(t,152,643)+.18*air(t,916,4990)
    carrier = speed**.54 * x * fade(t,.06,1.1)
    s.spot(at, carrier[::-1] if reverse else carrier,.086)
    t = T(.32)
    wheel = .73*hit(79,.32)+.44*shutter(t,242)+.18*shutter(t,697)
    r = 0.
    while r < length-.59:
        weight = .57 + .43*speed[int(r*RATE)]
        for catch,pan in ((r,-.37),(r+.108,.12)):
            if reverse:
                s.spot(at+length-catch-.38,wheel[::-1],.132*weight,pan)
            else:
                s.spot(at+catch,wheel,.142*weight,pan)
        r += .48/max(.22,weight**2.48)
    t = T(4.18)
    stop = phase(1459-148*t+6*sin(143*t)+51*air(t,21,98))
    brake = (.81*sin(stop)+.47*sin(1.73*stop)+.16*air(t,3020,7570))
    brake *= bell(t,2.29,1.02)*fade(t,.83,.88)
    s.spot(at if reverse else at+length-4.18,brake[::-1] if reverse else brake,.042,
           (.57,-.39) if reverse else (-.67,.29))


def door(s, at, duration):
    t=T(duration)
    s.spot(at, shutter(T(.47),302),.28,-.31)
    s.spot(at+.077, hit(96), .39,.38)
    for d in (-1.,1.):
        slide = .51*air(t, 124, 846)+.31*air(t,980,6180)
        rate = phase(102+116*bell(t,.61*duration,.34*duration)+6*sin(47*t))
        motor = sin(rate+1.13*sin(2.01*rate)) + .4*sin(2.64*rate)
        s.spot(at+.13,(slide+.46*motor)*fade(t,.14,duration*.21),.094,(0.,d*.94))
        s.spot(at+duration+.104,hit(78),.46,d*.86)


def ticket(s, at):
    t = T(.53)
    fold = air(t, 720, 6510)*(.63+.37*sin(phase(24+83*t)))
    s.spot(at-.16,fold*(bell(t,.095,.046)+bell(t,.27,.109)),.139,(-.43,.14))
    s.spot(at,click(),.29,.06)
    s.spot(at+.18,shutter(T(.21),342),.17,.13)


def electronic(s, at, level):
    t = T(.29)
    carrier = phase(527+70*exp(-37*t))
    ratchet = sin(carrier)+.36*sin(carrier*2.647)+.49*air(t, 830, 5990)
    ratchet *= fade(t,.001,.08)*(.64+.36*tanh(3*sin(phase(73-58*t))))
    for k,delta in enumerate((0.,.12,.175,.364)):
        s.spot(at+delta,ratchet,level*(1-k*.13),.59*(-1)**k)


def alert(s, at, strength):
    for j,note in enumerate((78,72)):
        t = T(.34)
        p = phase(hz(note)*(1-.15*exp(-68*t)))
        x = sin(p)+.32*sin(2.01*p)+.27*sin(.5*p)+.09*air(t, 1100, 2490)
        s.spot(at+j*.35,x*fade(t,.017,.08),strength,-.38+j*.6)


def station(s):
    # The carriage wheels catch the spacing of three remembered knocks.
    rain(s,35.7)
    rails(s,1.62,29.25)
    for j,at in enumerate((.42,.86,1.34)):
        s.spot(at,hit(102-j*5),.53-.029*j,.18*(-1)**j)
        s.spot(at,shutter(T(.43),287),.21,.32*(-1)**j)
    s.taps((.42,.86,1.34),.26,-.31,True)
    ticket(s,5.)
    for at in (4.1,10.13,17.4,21.11):
        s.sweep(at,2.36,.107,-1)
    electronic(s,10.96,.087)
    s.spot(11.,hit(116),.32,-.42)
    # A descending rail interval becomes a sustained scanner shriek.
    for start,notes in ((-.76,(30,42,49,54)),(5.4,(26,45,52,61)),(10.85,(23,42,50,57)),
                         (15.32,(25,44,52,56)),(19.61,(30,41,49,55)),(23.83,(24,30,48,55)),
                         (28.5,(25,32,44,52)), (32.,(30,37,49,57,61))):
        s.strings(start,7.8,notes,.047,.36 if start<21 else .77)
    s.piano([(1.62,54),(2.52,61),(3.82,66),(6.4,64),(8.05,61),(10.9,53),(11.49,54),
             (14.75,62),(16.66,59),(18.16,61),(19.01,68),(21.43,62),(23.36,54)],.101)
    s.bells(5.14,(78,85,90),.31,.063)
    # The piano phrase runs from the left-hand carriage to the platform.
    for i,note in enumerate((54,61,66,68,61,66,71,69,66,62,61,56)):
        at=12.53+i*.71
        if i in (3,7,11):
            s.put(at-.73,glass(note+12,.73)[::-1],.068,.53)
        s.put(at,M["felt"](note,2.18),.069,-.5+.08*i)
    s.piano([(27.13,49),(27.84,54),(28.55,61),(29.26,66),(29.97,68)],.104)
    for j,n in enumerate((30,37,42,48)):
        s.put(10.97+3.12*j,glass(n+36,3.05)[::-1],.067,.57*(-1)**j)
    t = T(5.34)
    ring = phase(87+341*bell(t,1.25,1.17)+21*air(t,26,110))
    roar = .77*tanh(sin(ring+1.3*sin(2.63*ring)))+.61*air(t, 183, 1000)
    roar += .16*air(t,1400,5210)*(.54+.46*sin(phase(21+t*5)))
    s.sweep(23.98,3.16,.22)
    s.spot(23.97,roar*fade(t,.071,2.7),.175,(-.71,.71))
    s.boom(24.,26,.44)
    s.cut((0,1.),(10.94,1.),(11.04,.1),(11.37,1.),(30.39,1.),(30.76,.052),
          (32.69,.08),(33.44,1.35))
    door(s,31.,1.73)
    s.bells(33.,(66,73,78),.28,.127)
    s.boom(33.,30,.26)


def submerged(s):
    ticket(s,.79)
    # The monitor and pump fall into phase, then the second pressure cycle lags.
    for k in range(6):
        s.spot(k+.71,F["tone"](988,984,.147),.084,-.37)
        s.spot(k+.64,hit(57),.17)
    s.sweep(6.98,2.32,.23)
    s.boom(7.,25,.42)
    for k in range(22):
        at=7.+k*1.066
        if at>30: break
        s.spot(at,hit(72),.25,-.25)
        s.spot(at+.26+k*.005,hit(57),.154,.49)
        t=T(.82)
        p=phase(74+77*bell(t,.27,.217))
        hiss = .61*air(t,76,446)+.26*air(t,530,1330)+.42*sin(p+1.51*sin(1.94*p))
        s.spot(at,hiss*fade(t,.24,.39),.071,.76*(-1)**k)
    for side in (-1.,1.):
        t=T(24.)
        swell=air(t,45,331)*(.73+.27*sin(.96*t+side))
        s.spot(6.94,swell*fade(t,.165,.23),.073,.78*side)
        for _ in range(47):
            t=T(.30)
            p=phase(RNG.uniform(275,1450)*(1-.57*exp(-42*t)))
            s.spot(RNG.uniform(7.02,30.38),sin(p)*fade(t,.003)*exp(-23*t),
                   RNG.uniform(.022,.096),side*RNG.uniform(.22,.96))
    for j,(root,notes) in enumerate(((30,(49,54,62)),(25,(44,50,57)),(23,(42,54,61)),
                                    (30,(37,48,55)),(26,(38,45,49)),(25,(37,44,50)))):
        s.strings(6*j-1,8.45,(root,*notes),.051,.47)
    s.piano([(.31,61),(3.27,54),(5.1,49),(7.58,42),(9.5,54),(10.53,61),
             (13.01,78),(13.38,73),(14.28,66),(21.82,60),(25.37,54),(30.9,53)],.09)
    for j in range(3):
        delay=8.18+j*6.48
        alert(s,delay,.063+j*.021)
        for i,note in enumerate((66,60,54)):
            s.put(delay+i*.35+.69,glass(note,3.05),.078,(-.71+.43*i))
    # A hand brushes the tank. The three taps must be easy to count.
    t=T(1.32)
    rub=air(t,182,1125)+.55*sin(phase(317+98*sin(t*7)+23*air(t,21,65)))
    s.spot(12.73,rub*fade(t,.31,.66),.078,(-.27,.23))
    s.taps((16.45,16.91,17.38),.77,.08)
    for a in (16.45,16.91,17.38):
        s.spot(a+.025,hit(65),.116,-.18)
    # The copies carry speech into the opposite ear, in reverse and through glass.
    for n, (_,speaker,take) in enumerate(s.lines):
        if speaker.casefold()!="ada":continue
        span=min(len(take),SR*3)
        voice=np.interp(np.linspace(0,span-1,round(span*RATE/(SR*.83))),np.arange(span),take[:span])
        echo=norm(band(voice[::-1],130,1400))*.5
        s.spot(7.42+(n%4)*3.17,echo*fade(np.arange(len(echo))/RATE,.43,.81),.049,.87*(-1)**n)
    s.sweep(24.8,1.48,.209)
    s.boom(24.8,26,.34)
    alert(s,24.8,.116)
    electronic(s,24.83,.12)
    s.cut((0,1.),(6.6,1.),(7.15,.38),(8.31,.93),(15.68,1.),(16.24,.14),(17.56,.14),
          (19.43,1.13),(24.73,1.2),(24.86,.12),(25.71,1.2),(30.83,1.),(31.,.011),(34.3,.05),(36,.42))
    s.spot(30.95,hit(65),.36)
    s.spot(31.,F["tone"](147,43,.94,.008,.75),.134,-.11)
    s.bells(33.96,(73,66),.52,.061)


def pendulum(s, at, accent=1., side=1.):
    t=T(.47)
    clack=shutter(t, 594-146*side)
    s.spot(at,clack,.196*accent,.47*side)
    s.spot(at+.042,shutter(t,1842),.085*accent,.47*side)
    s.spot(at,hit(114),.17*accent)
    s.spot(at+.061,glass(45,1.21),.047*accent,-side*.21)


def tether(s, at, side):
    # The cable rings under tension. Its two halves recoil in opposite directions.
    t=T(1.24)
    p=phase(141+873*exp(-t*11)+158*bell(t,.27,.038))
    strand=sin(p+.49*sin(2.79*p))+.38*sin(3.12*p)
    s.sweep(at,.58,.127,side)
    s.spot(at,hit(109),.58)
    s.spot(at+.004,shutter(T(.42),752),.36,side*.57)
    s.spot(at+.01,strand*exp(-t*3.76)*fade(t,.002,.2),.17,(-side*.42,side*.92))
    s.spot(at+.04,air(t,2240,8430)*exp(-t*5.87)*fade(t,.003),.103,side*.65)


def cathedral(s):
    # The clock winds itself tighter until the creature opens its mouth.
    for i in range(16):
        pendulum(s,i+.34,1.+.29*(i%4==0),(-1)**i)
    for at,notes in ((-.76,(25,37,44,52)),(4.9,(26,38,45,54)),(9.4,(23,35,42,49)),
                     (12.22,(24,36,43,51)),(17.83,(25,37,44,55)),(22.6,(26,33,42,54)),
                     (26.72,(23,34,45,52)),(31.46,(25,37,44,49))):
        s.strings(at,7.32,notes,.055,1.09)
        if at<4 or 9<at<16 or at>22:
            for j,note in enumerate(notes[1:]):
                pan=.61*(-1)**j
                s.put(at+.27*j,S["choir"](note+12,6.61,pan),.087,pan)
    for i,(start,note) in enumerate(((0,37),(5.15,38),(9.08,35),(12.,24),(24.,38),(26.5,35),(32.96,37))):
        strike=glass(note,5.14)
        s.put(start, room(strike,3.45,.62),.148,.46*(-1)**i)
    # A pen drags across the release form in Ren's confession.
    for i,at in enumerate((5.18,5.63,6.24,6.59,6.81)):
        t=T(.23+i*.042)
        pencil=air(t,1277,5270)*(.64+.31*sin(t*37)+.18*air(t,71,162))
        s.spot(at,pencil*fade(t,.027,.057),.106,-.4+i*.15)
    s.sweep(11.96,2.86,.288)
    s.boom(12.,23,.58)
    t=T(4.17)
    hinge=.62*air(t,117,473)+.21*air(t,540,2790)
    metal=phase(79+51*bell(t,1.1,.82)+5*air(t,23,58))
    hinge+=.44*tanh(sin(metal+1.81*sin(1.427*metal)))
    s.spot(11.88,hinge*fade(t,.19,1.21),.163,(.38,-.38))
    s.sweep(16.34,1.13,.17,-1)
    # Back the word Stop with a pitched-down duplicate in the cathedral.
    for start,_,x in s.lines:
        if abs(start/SR-16.6)<.09:
            octave=np.interp(np.arange(round(len(x)*RATE/(SR*.605)))*SR*.605/RATE,np.arange(len(x)),x)
            shadow=norm(tanh(norm(octave)*.47))
            s.spot(16.67,room(shadow*fade(np.arange(len(shadow))/RATE,.017,.2),3.92,.83),.11)
            s.spot(16.89,band(shadow,145,2050),.067,(-.77,.81))
    s.boom(16.82,24,.45)
    for j,at in enumerate((24.,26.5)):
        tether(s,at,(-1)**j)
    for at in (28.62,30.61,32.56):
        alert(s,at,.091)
    s.sweep(33.,2.4,.219)
    door(s,33.,1.72)
    s.boom(34.83,25,.47)
    s.cut((0,.67),(9.,.87),(12.,1.21),(15.38,.97),(16.26,.009),(17.36,.01),
          (19.39,.56),(23.86,.89),(26.28,.92),(31.99,1.18),(33.1,.36),(35.,1.3))


def repeat(s):
    rain(s,17.97)
    rails(s,-.31,9.1)
    rails(s,8.79,9.02,True)
    s.strings(-.58,7.3,(30,42,49,54),.047,.47)
    s.strings(5.17,5.04,(26,37,49,57),.053,.42)
    s.piano([(1.62,54),(2.52,61),(3.82,66),(6.4,64),(8.05,61)],.101)
    for start,note in ((8.76,61),(9.56,64),(12.11,66),(13.41,61),(14.31,54)):
        s.put(start-1.72, M["felt"](note,1.72)[::-1],.108,.39)
    s.sweep(8.8,1.36,.19)
    s.spot(8.8,click(),.52,-.13)
    electronic(s,8.86,.13)
    # The carriage ambience drops out. A borrowed breath starts the loop.
    t=T(2.23)
    breath=air(t,315,1460)*.89+air(t,1750,5180)*.32
    breath*=bell(t,.69,.37)+.7*bell(t,1.57,.42)
    s.spot(11.22,breath,.065,.26)
    s.strings(12.53,6.33,(30,37,43,55),.057,.36)
    s.taps((15.98,16.42,16.9),.27,-.31,True)
    s.bells(16.37,(73,66),.37,.073)
    s.cut((0,1.),(8.63,1.07),(8.82,.014),(9.66,.21),(11.99,.49),
          (12.88,.11),(13.56,.41),(17.16,.86),(17.52,0.))


def intercom(s):
    t=T(13.92)
    noise=air(t,593,3780)*.34+air(t,5100,8120)*.186+sin(TAU*58.94*t)*.48
    s.spot(0,noise*fade(t,.26,.65),.032)
    s.spot(.26,click(),.31,-.17)
    s.strings(-1.,7.,(30,42,49,56),.047,.23)
    s.strings(4.23,6.52,(25,37,44,54),.039,.18)
    s.piano([(.39,42),(4.58,54),(5.12,61),(7.92,66),(11.77,73)],.084)
    for i,at in enumerate((.41,1.43,2.41,3.35,4.23,5.04,5.8,6.5,7.15,7.8,8.42)):
        s.spot(at,hit(62),.179+i*.009)
        s.spot(at+.184,hit(86),.085+i*.006)
    # Keep this triplet dry, then leave space for three interactive answers.
    s.taps((9.3,9.8,10.32),.82,.043)
    s.spot(10.68,click(),.113,-.45)
    s.cut((0,.56),(4.24,.73),(7.46,.91),(8.8,.026),(10.6,.043),(11.12,.44),(13.6,.0))


def departure(s):
    s.strings(-.82,6.08,(25,37,44,55),.051,.61)
    s.spot(.8,shutter(T(.46),416),.47,.32)
    s.spot(.847,click(),.27,.43)
    s.spot(.914,hit(73),.32,.33)
    tether(s,3.1,-1)
    tether(s,3.75,1)
    s.piano([(4.19,54),(4.89,61),(5.44,66)],.079)
    pendulum(s,6.15,1.56,1)
    s.bells(6.15,(85,78),.42,.13)
    door(s,8.93,1.73)
    s.sweep(10.67,2.3,.093)
    # Resolve the unfinished station phrase into the beach theme.
    for start,notes in ((8.63,(38,45,54,61)),(12.53,(35,42,50,57)),(16.05,(37,44,54,59)),
                        (19.79,(42,49,58,61)),(23.84,(30,42,54,58,61))):
        s.strings(start-.38,6.4,notes,.043,.12)
        for j,note in enumerate(notes):
            s.put(start+.11*j,M["felt"](note,4.98),.083,-.46+.21*j)
    s.piano([(9.01,66),(10.34,73),(11.11,78),(13.01,76),(14.77,73),
             (17.02,68),(18.38,66),(19.99,66),(21.01,73),(22.44,78),(23.83,80),
             (24.24,78),(25.02,73),(26.07,66)],.112)
    # The station tune gains a second, lower line after the fourth knock.
    for start,note in ((20.24,54),(21.26,61),(22.69,66),(24.49,70),(25.27,66),(26.32,61)):
        s.put(start,M["felt"](note,3.2),.078,-.33)
    for start in (9.75,14.76,20.11,24.17):
        surf(s,start,.062)
    for i,start in enumerate((11.03,12.14,23.77,25.23)):
        t=T(.95)
        p=phase((889-45*i)*(1+.29*bell(t,.19,.122)-.23*t)+14*sin(t*39))
        call=sin(p+.44*sin(1.13*p))+.45*sin(2.007*p)+.19*air(t,870,2680)
        s.spot(start,call*fade(t,.147,.62),.041,(-.66+.26*i,-.44+.26*i))
    s.foley *= (1.-.86*bell(T(s.seconds),19.35,.49))[:,None]
    s.taps((19.35,),.91,.12)
    s.cut((0,.77),(3.94,.38),(5.55,.77),(6.26,.068),(8.66,.34),(10.92,1.32),
          (17.53,1.),(19.06,.14),(19.51,.14),(20.19,.79),(25.83,.91),(27.83,.28))


if __name__ == "__main__":
    lines = load_voices()
    for index,cue in enumerate((station,submerged,cathedral,repeat,intercom,departure),1):
        s = Scene(index,lines[index-1])
        cue(s)
        M["save"](f"reel_{index}",s.finish(),SR)
