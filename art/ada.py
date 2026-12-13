"""Regenerate Ada's radio dialogue from the dialogue reel.

    blender -b --factory-startup -P art/ada.py
"""
from pathlib import Path
import wave

import numpy as np

OUT = Path(__file__).resolve().parents[1] / "assets" / "audio"
RATE = 24000
LINES = (
    "Ren? It's your sister. I'm still inside the scanner.",
    "They copied my fear. That's what's hunting you.",
    "Find both memory keys. Get me out of here.",
    "I can see the tanks. One of them is mine.",
    "The reactor feeds on us. It resets us every night.",
    "Stop both pumps before I forget your name.",
    "That face in the sky. That's my last copy.",
    "Cut both tethers. Then kill the Overlord.",
    "I remember the beach, Ren. I can feel the sun.",
)


ART = Path(__file__).resolve().parent
TAKES = {(who, line): (int(start), int(size)) for who, start, size, line in
         (row.split("\t") for row in (ART / "dialogue.tsv").read_text().splitlines())}


def speak(text, speaker="Ada"):
    """Read an unprocessed take from the 24 kHz mono studio reel."""
    offset, frames = TAKES[speaker, text]
    with wave.open(str(ART / "dialogue.wav"), "rb") as stream:
        assert stream.getparams()[:3] == (1, 2, RATE)
        stream.setpos(offset)
        pcm = stream.readframes(frames)
        assert len(pcm) == frames * 2
        return np.frombuffer(pcm, dtype="<i2") / 32768.


def band(x, low, high):
    f = np.fft.rfftfreq(len(x), 1/RATE)
    gain = (1 - np.exp(-(f/low)**5)) / np.sqrt(1 + (f/high)**10)
    return np.fft.irfft(np.fft.rfft(x) * gain, len(x))


def radio(speech, index):
    rng = np.random.default_rng(index + 185)
    speech = speech / np.sqrt(np.mean(speech**2))
    x = np.pad(speech, (round(.085*RATE), round(.41*RATE)))
    t = np.arange(len(x)) / RATE
    # Bend the opening of each sentence upward and let the voice sink at the end.
    tremor = [.016, .014, .022, .013, .016, .024, .018, .023, .009][index]
    speed = 1 + .029*np.sin(2*np.pi*t/t[-1]) + tremor*np.sin(36.1*t)
    x = np.interp(np.cumsum(speed)/RATE, t, x, right=0)

    # Preserve the consonants above the radio band in the direct voice.
    voice = .73*band(x, 184, 4400) + .27*band(x, 110, 7800)
    voice += .22*band(x, 1100, 3200)
    voice = np.tanh(.38*voice)
    crushed = np.repeat(np.rint(voice[::3] * 42) / 42, 3)[:len(t)]
    voice = .84*voice + .16*crushed

    def echo(lag):
        return np.interp(t-lag, t, voice, left=0)

    # A drifting double and two reflections stay behind the dry signal.
    double = echo(.027 + .0027*np.sin(10.3*t) + .00052*np.sin(43*t))
    signal = voice + .19*double + .14*echo(.129) + .066*echo(.264)
    # A faint breath follows the cadence of the words.
    cadence = np.convolve(abs(voice), np.ones(480)/480, mode="same")
    signal += .22*cadence*band(rng.normal(size=len(t)), 710, 3400)
    noise = band(rng.normal(size=len(t)), 1190, 6400)
    hiss = noise*(.012 + .067*np.exp(-((t-.046)/.022)**2))
    hiss += noise*.048*np.exp(-((t-t[-1]+.115)/.035)**2)
    for at in rng.uniform(.28, t[-1]-.42, 4):
        drop = np.exp(-((t-at)/.014)**2)
        signal += drop*(.43*echo(.047) - .41*voice + .042*noise)
    signal += hiss
    signal *= np.clip(t/.017, 0, 1)*np.clip((t[-1]-t)/.079, 0, 1)
    signal *= .217 / np.sqrt(np.mean(signal**2))
    return .87*np.tanh(signal/.87)


def build():
    OUT.mkdir(parents=True, exist_ok=True)
    for i, text in enumerate(LINES):
        audio = radio(speak(text), i)
        if len(audio) > RATE * 4.3:
            raise ValueError(f"Line {i} exceeds 4.30 s")
        with wave.open(str(OUT / f"ada{i}.wav"), "wb") as output:
            output.setparams((1, 2, RATE, 0, "NONE", ""))
            output.writeframes(np.rint(audio*32767).astype("<i2").tobytes())
        rms = 10*np.log10(np.mean(audio**2))
        print(f"ada{i}  {len(audio)/RATE:.3f} s   RMS {rms:.1f} dBFS   peak {20*np.log10(abs(audio).max()):.1f} dBFS")


if __name__ == "__main__":
    build()
