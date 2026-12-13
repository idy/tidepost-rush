import random
import re
import subprocess
from array import array
from functools import lru_cache
from math import cos, exp, sin, sqrt, tanh, tau
from pathlib import Path


RATE = 32000
SOUND = Path(__file__).resolve().parents[1] / "assets" / "sound"


def pitch(note):
    letter = "C D EF G A B".index(note[0])
    return 12 * (1 + int(note[-1])) + letter + note.count("#")


def hz(key):
    return 440 * 2 ** ((key - 69) / 12)


def signal(duration, sample):
    return array("f", (sample(frame / RATE) for frame in range(round(duration * RATE))))


def silence(frames):
    return array("f", [0]) * frames


def add(bus, start, wave, gain):
    count = min(len(wave), len(bus) - start)
    for index in range(count):
        bus[start + index] += gain * wave[index]


def envelope(time, attack, gate, release):
    return min(1, time / attack) * max(0, 1 - max(0, time - gate) / release) ** 2


def slide(time, base, bend, decay):
    return tau * (base * time + bend * decay * (1 - exp(-time / decay)))


@lru_cache(maxsize=1024)
def voice(kind, key, gate):
    freq = hz(key)
    angular = freq * tau
    if kind in ("bass", "growl"):
        growl = kind == "growl"

        def bass(time):
            phase = slide(time, freq, freq * .26, .009)
            bite = exp(-time * 28)
            wobble = .5 - .5 * cos(tau * 4.6 * time)
            modulation = .48 + 2.8 * bite + (1.65 * wobble if growl else 0)
            edge = sin(phase * 2 + modulation * sin(phase * 3))
            if growl:
                edge += .48 * sin(phase * 2.019 + 2 * sin(phase * .989))
            body = sin(phase) + .28 * sin(phase * 2) + .24 * sin(phase * 3)
            low = tanh(.94 * body + (.53 if growl else .29) * edge)
            return low * envelope(time, .002, gate, .037) * (.83 + .24 * bite)

        return signal(gate + .037, bass)

    if kind in ("kite", "horn"):
        horn = kind == "horn"

        def lead(time):
            bend = slide(time, freq, -freq * (.14 if horn else .062), .011)
            phase = bend + .35 * sin(tau * 5.8 * time) * min(1, time * 4)
            bright = .44 + .48 * exp(-time * 15) + (.29 if horn else 0)
            reed = sin(phase + bright * sin(phase * 2))
            brass = sin(bend * 1.005 + .75 * sin(bend * 1.005 + .4))
            shimmer = sin(bend * 1.993 + .56 * sin(bend * 1.993))
            tone = .72 * reed + .38 * brass + .25 * shimmer + .12 * sin(phase * 3)
            return tanh(tone) * envelope(time, .007, gate, .078)

        return signal(gate + .078, lead)

    if kind == "pad":
        def pad(time):
            phase = angular * time
            wave = sin(phase * .995 + .35 * sin(phase * .995))
            wave += sin(phase * 1.005 + 1.4) + .42 * sin(phase * 2.003 + .7)
            return .48 * wave * envelope(time, .084, gate, .22)

        return signal(gate + .22, pad)

    decay, release, mod, ratio = {
        "keys": (2.4, .095, 1.03, 2.006),
        "glass": (5.3, .28, 1.58, 3.004),
        "chop": (12, .034, 2.42, 1.001),
        "bell": (3.1, .40, 1.05, 3.51),
    }[kind]

    def mallet(time):
        phase = angular * time
        fm = mod * exp(-time * 18) * sin(phase * ratio)
        wood = sin(phase + fm) + .27 * sin(phase * 2.003 + fm)
        tine = .23 * sin(phase * 4.01 + .6) * exp(-time * 24)
        return (wood + tine) * exp(-time * decay) * envelope(time, .0025, gate, release)

    return signal(gate + release, mallet)


def noise(duration, low, high, seed):
    rng = random.Random(seed)
    bass = air = 0
    samples = array("f")
    for frame in range(round(duration * RATE)):
        value = rng.random() * 2 - 1
        air += high * (value - air)
        bass += low * (air - bass)
        samples.append(air - bass)
    return samples


def hiss(duration, decay, low=.15, high=.92, seed=3, attack=.0006):
    raw = noise(duration, low, high, seed)
    return array("f", (value * exp(-index / RATE * decay)
                       * envelope(index / RATE, attack, duration * .8, duration * .2)
                       for index, value in enumerate(raw)))


def thump(duration, base, bend, fall, decay, drive=1.6):
    def drum(time):
        phase = slide(time, base, bend, fall)
        attack = sin(phase + 1.15 * exp(-time * 175) * sin(phase * 3.3))
        return tanh(drive * attack) * exp(-time * decay) * envelope(time, .0008, duration * .7, duration * .3)

    return signal(duration, drum)


def kit():
    kick = thump(.23, 52, 154, .026, 12, 2.25)
    add(kick, 0, thump(.032, 190, 1200, .0025, 116), .46)
    add(kick, 0, hiss(.033, 140), .55)
    snare = thump(.23, 182, 128, .013, 23, 1.94)
    add(snare, 0, thump(.14, 335, 237, .009, 41), .42)
    add(snare, 0, hiss(.21, 21, .064, .86), 1.22)
    add(snare, 85, hiss(.15, 37, .25, .96, 48), .6)
    clap = hiss(.22, 14, .22, .59, 61, .017)
    for offset in (0, 318, 536, 773):
        add(clap, offset, hiss(.037, 89, .17, .82, offset), 1.2)
    crash = hiss(1.44, 3.9, .46, 1, 88, .004)
    steel = (3733, 5012, 5437, 7201, 8093, 9071, 10391)
    add(crash, 0, signal(1.3, lambda time: .035 * exp(-4 * time) *
                         sum(sin(tau * freq * time) for freq in steel)), 1)
    return {
        "kick": kick, "snare": snare, "clap": clap, "crash": crash,
        "hat": hiss(.072, 69, .61, 1, 45),
        "chick": hiss(.095, 54, .47, .91, 28),
        "open": hiss(.23, 18, .56, .99, 9),
        "shake": hiss(.12, 33, .53, 1, 4, .025),
        "rim": thump(.074, 693, 283, .0028, 68),
        "tom": thump(.19, 112, 61, .016, 20),
        "high": thump(.16, 151, 101, .013, 28),
        "riser": crash[::-1],
    }


DRUMS = kit()


def encode(name, audio, stereo=False):
    path = SOUND / (name + (".mp3" if stereo else ".wav"))
    options = (["-c:a", "libmp3lame", "-b:a", "112k" if name == "home" else "128k",
                "-write_xing", "1"] if stereo else ["-ar", "22050", "-c:a", "pcm_s16le"])
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE),
                    "-ac", "2" if stereo else "1", "-i", "-", "-map_metadata", "-1",
                    "-fflags", "+bitexact", *options, str(path)],
                   input=audio.tobytes(), check=True)
    print(f"{name:10} {len(audio)/RATE/(2 if stereo else 1):6.2f}s  {path.stat().st_size:9} bytes",
          flush=True)


class Mix:
    def __init__(self, name, tempo, bars):
        self.name = name
        self.step = 15 / tempo
        self.frames = round(bars * 16 * self.step * RATE)
        self.rhythm = [silence(self.frames) for channel in range(2)]
        self.music = [silence(self.frames) for channel in range(2)]
        self.duck = array("f", [1]) * self.frames
        self.energy = array("f", [1]) * self.frames
        self.rng = random.Random(tempo)

    def put(self, bus, time, wave, level, pan):
        start = round(time * RATE) % self.frames
        for channel, side in zip(bus, (-1, 1)):
            gain = level * sqrt(1 + side * pan)
            add(channel, start, wave, gain)
            if start + len(wave) > self.frames:
                add(channel, 0, wave[self.frames - start:], gain)

    def drum(self, pos, name, level, pan=0):
        time = pos * self.step
        self.put(self.rhythm, time, DRUMS[name], level, pan)
        if name == "kick":
            frame = round(time * RATE)
            for offset in range(-120, 4416):
                index = (frame + offset) % self.frames
                depth = min(1 + offset / 120, (1 - offset / 4416) ** 2)
                self.duck[index] = min(self.duck[index], 1 - .57 * depth)

    def note(self, pos, kind, key, length, level, pan=0, echo=0):
        wave = voice(kind, key, round(length * self.step, 4))
        time = pos * self.step
        self.put(self.music, time, wave, level, pan)
        if echo:
            for delay, side, volume in ((.37, -.63, .15), (.6, .71, .11),
                                        (3, .64, .21), (6, -.68, .115), (9, .26, .052)):
                self.put(self.music, time + delay * self.step, wave, level * volume * echo, side)

    def dynamics(self, bar, style):
        if style not in ("half", "surf", "build"):
            return
        start = round(bar * 16 * self.step * RATE)
        end = round((bar + 1) * 16 * self.step * RATE)
        for frame in range(start, end):
            progress = (bar % 4 + (frame - start) / (end - start)) / 4
            if style == "build":
                level = .73 + .31 * progress
            elif style == "half":
                level = .66 + .12 * progress
            else:
                level = .8 + .2 * progress
            self.energy[frame] = level

    def render(self):
        output = silence(self.frames * 2)
        ceiling = {"home": .64, "run": .58, "boss": .56}[self.name]
        for side, (drums, music) in enumerate(zip(self.rhythm, self.music)):
            other = self.music[1 - side]
            early, late = ((407, 1391), (671, 1877))[side]
            dc = low = 0
            energy = 1
            for frame in range(-2048, self.frames):
                reflection = .23 * other[frame - early] + .12 * music[frame - late]
                low += .055 * (reflection - low)
                width = .38 * (music[frame] - other[frame])
                bed = music[frame] + width + reflection - low
                energy += .003 * (self.energy[frame] - energy)
                total = (drums[frame] + self.duck[frame] * bed) * energy
                dc += .004 * (total - dc)
                output[frame * 2 + side] = ceiling * tanh((total - dc) * 1.42)
        encode(self.name, output, True)


VOICINGS = {
    "G": "G1 B3 D4 F#4 A4",
    "A": "A1 C#4 E4 G4 B4",
    "F#m": "F#1 A3 C#4 E4 A4",
    "Bm": "B1 B3 D4 F#4 C#5",
    "Em": "E1 G3 B3 D4 F#4",
    "D": "D2 A3 C#4 E4 F#4",
    "D7": "D2 A3 C4 E4 F#4",
    "F#7": "F#1 A#3 C#4 E4 G4",
    "C": "C2 G3 B3 D4 E4",
}
QUAY = "G A F#m Bm Em A D D7"
LIFT = "G A F#m Bm Em F#m G A"
DRIFT = "Bm F#m G D Em F#m G F#7"
SQUID = "Bm C Bm F#7 G Em C F#7"

POSTMARK = (
    "0D5 3F#5 6A5 9. 10B5 12A5 14F#5",
    "0E5 4. 5C#5 6E5 9A5 12. 14E5",
    "0C#5 3E5 6A5 9. 10C#6 12B5 14A5",
    "0F#5 6. 7D5 9F#5 12E5 14D5",
    "0B4 3D5 6G5 10F#5 12E5 14B4",
    "0C#5 3B4 5C#5 6E5 9A5 12G5 14E5",
    "0F#5 6A5 9. 10E5 12D5",
    "0. 4A4 6C5 8D5 11. 12A4 14B4",
)
TAILWIND = (
    "0D5 3F#5 6A5 9. 10B5 12A5 14F#5",
    "0E5 3. 4E5 6C#5 8E5 11. 12A5 14B5",
    "0C#6 6A5 9F#5 12E5 14C#5",
    "0D5 4. 6B4 9D5 12F#5 14A5",
    "0G5 6B4 8. 9G5 12F#5 14E5",
    "0A5 6C#5 8. 9A5 12B5 14A5",
    "0B5 6A5 9. 10F#5 12D5 14F#5",
    "0E5 7. 8C#5 10E5 12A5 15.",
)
CANAL = (
    "0B4 2B4 4. 6D5 9C#5 11. 12B4 14A4",
    "0C#5 3. 4A4 6F#4 10. 12E4 14F#4",
    "0G4 3B4 6D5 10. 11B4 13F#4 14G4",
    "0A4 5. 8A4 10C#5 12E5 14F#5",
    "0G5 3F#5 5E5 7. 8D5 11B4 14G4",
    "0A4 2A4 4. 6C#5 10. 12C#5 14A4",
    "0B4 3D5 6F#5 11. 12E5 14D5",
    "0C#5 4A#4 7. 10F#4 12A#4 14C#5",
)
SKYLINE = (
    "0B4 6D5 9A5 14F#5",
    "0E5 8. 10C#5 12B4 14A4",
    "0C#5 6E5 9A5 14C#6",
    "0B5 8. 10A5 12F#5 14D5",
    "0G5 6E5 8B4 12D5",
    "0A5 6F#5 8C#5 12E5",
    "0B5 3A5 6F#5 9D5 12G5",
    "0A5 6. 8A4 10C#5 12E5 14A5",
)
INK = (
    "0B4 2. 3B4 5. 6F#5 9D5 12B4 14.",
    "0C5 3B4 6G4 10. 12E4 14G4",
    "0B4 2. 3B4 5. 6F#5 9D5 12B4 14D5",
    "0C#5 4A#4 8. 10F#4 12A#4 14C#5",
    "0D5 3F#5 6B5 10A5 12F#5 14D5",
    "0E5 3. 4B4 6G4 8B4 11. 12D5 14B4",
    "0C5 3E5 6G5 10E5 12C5 14B4",
    "0A#4 4C#5 7. 10F#5 12E5 14C#5",
)
CROWN = (
    "0F#5 3D5 6B4 9. 10B4 12D5 14F#5",
    "0G5 3F#5 6E5 9C5 12G4 14C5",
    "0F#5 3D5 6B4 9. 10B4 12F#5 14A5",
    "0A#5 6F#5 9E5 12C#5 14A#4",
    "0B4 3D5 6G5 9. 10B5 12A5 14G5",
    "0E5 3B4 6G4 9. 10B4 12D5 14E5",
    "0G5 3E5 6C5 9E5 12G5 14B5",
    "0A#5 6C#6 9. 10F#5 12E5 14C#5",
)
UNDERTOW = CROWN[:4] + (
    "0D5 3F#5 6B5 9D6 12B5 14F#5",
    "0G5 3F#5 6E5 9D5 10E5 12F#5 14G5",
    "0C6 3B5 6G5 8E5 10C5 12E5 14G5",
    "0A#5 4. 6C#6 9. 10A#5 12F#5 14C#5",
)


def melody(mix, start, line, kind, level, octave, double):
    events = [(int(slot), note) for slot, note in re.findall(r"(\d+)([A-G]#?\d|\.)", line)]
    for (slot, note), (end, _) in zip(events, events[1:] + [(16, ".")]):
        if note == ".":
            continue
        key = pitch(note) + octave
        length = (end - slot) * .9 - .15
        accent = 1 if slot in (0, 6, 12) else .88
        mix.note(start + slot, kind, key, length, level * accent, .04, .92)
        if double and length > 1.5:
            mix.note(start + slot + .053, "horn", key - 12, length, level * .48, -.29)


def rhythm(mix, bar, style):
    start = bar * 16
    home = mix.name == "home"
    boss = mix.name == "boss"
    last = bar % 8 == 7
    build = style == "build"
    easy = style in ("surf", "half")
    if not bar % 8:
        mix.drum(start, "crash", .52, -.24)
        if not home:
            mix.drum(start, "tom", .25)
    if last:
        mix.drum(start + 16 - len(DRUMS["riser"]) / RATE / mix.step, "riser", .39, .31)

    if style == "half":
        kicks = (0, 11) if bar % 2 else (0, 6)
    elif home:
        kicks = (0, 6, 10) if easy else (0, 4, 8, 12)
    elif build:
        kicks = (0, 3, 6, 11) if boss else (0, 6, 11)
    else:
        kicks = ((0, 10), (0, 3, 10), (0, 7, 10), (0, 6, 10, 15),
                 (0, 10, 13), (0, 3, 10, 14), (0, 7, 10), (0, 3, 8, 10))[bar % 8]
    for slot in kicks:
        if not last or slot <= 10:
            mix.drum(start + slot, "kick", .71 if slot in (0, 10) else .57)
    for slot in ((8,) if easy or build else (4, 12)):
        mix.drum(start + slot + .027, "snare", .43 if home else .62)
        mix.drum(start + slot + .076, "clap", .39, .19)
        mix.drum(start + slot + .25, "clap", .18, -.48)
    if not easy:
        for slot in ((2, 7, 13) if bar % 2 else (7, 9, 15)):
            mix.drum(start + slot + .075, "snare", .105, -.27)
    for slot in range(16):
        if (easy and slot % 2) or (last and slot > 11):
            continue
        offset = .078 if slot % 2 else .012
        time = start + slot + offset + mix.rng.uniform(-.013, .013)
        hat = ("hat", "chick", "open", "shake")[slot % 4]
        level = (.25, .09, .23, .18)[slot % 4]
        if slot % 4 == 2 and (easy or (slot != 14 and not home and bar % 2 == 0)):
            hat = "hat"
        mix.drum(time, hat, level * mix.rng.uniform(.84, 1.16), .35 if slot % 2 else -.26)
    if last and (bar // 8) % 2 and not build:
        mix.drum(start + 10.5, "high", .46, -.41)
        mix.drum(start + 11, "tom", .44, .24)
        mix.drum(start + 14, "kick", .54)
        mix.drum(start + 15.5, "snare", .23, .18)
    elif bar % 4 == 3:
        fill = ("snare", "high", "snare", "tom") if last else ("rim", "rim", "snare")
        for offset, name in enumerate(fill):
            mix.drum(start + 16 - len(fill) + offset, name, .24 + .08 * offset, .45 - .29 * offset)
    elif not easy:
        for slot in (3, 11, 14):
            mix.drum(start + slot + .08, "rim", .086, -.56)
    if build:
        stride = (4, 2, 1, .5)[bar % 4]
        for hit in range(int(16 / stride)):
            pos = hit * stride
            amount = (bar % 4 + pos / 16) / 4
            mix.drum(start + pos, "snare", (.12 + .26 * amount) * (1 - .32 * (hit % 2)))


def backing(mix, bar, changes, style):
    start = bar * 16
    root, *chord = changes[bar % 8]
    target = changes[(bar + 1) % 8][0]
    home = mix.name == "home"
    boss = mix.name == "boss"
    easy = style in ("half", "surf")
    if style == "half":
        bass = ((0, 5, 0), (9, 2, 7), (11, 3, 12))
    elif style == "build":
        bass = ((0, 6, 0), (6, 2, 12), (8, 4, 0), (12, 2, 7))
    elif boss:
        bass = ((0, 2, 0), (3, 2, 0), (6, 3, 12), (9, 1, 7), (10, 3, 0), (13, 2, 0))
    elif easy:
        bass = ((0, 6, 0), (6, 1, 12), (8, 3, 7), (11, 3, 0))
    elif home or bar % 4 == 1:
        bass = ((0, 2, 0), (2, 1, 12), (4, 2, 0), (6, 3, 7),
                (9, 1, 12), (10, 2, 0), (12, 1, 7), (13, 2, 12))
    elif bar % 4 == 2:
        bass = ((0, 5, 0), (6, 1, 12), (7, 3, 0), (10, 2, 0), (12, 2, 7), (14, 1, 12))
    else:
        bass = ((0, 3, 0), (3, 2, 12), (6, 3, 7), (9, 1, 12), (10, 3, 0), (13, 2, 12))
    for slot, length, interval in bass:
        if bar % 8 == 7 and slot >= 12:
            break
        mix.note(start + slot, "growl" if boss else "bass", root + interval,
                 length - .22, .356 if interval == 0 else .26)
    if bar % 8 != 7 and not easy:
        mix.note(start + 15, "bass", target + (1 if target < root else -1), .68, .23)

    stabs = (0, 6, 9, 14) if bar % 2 else (0, 3, 6, 10, 13)
    if easy:
        stabs = (0, 9)
    elif boss:
        stabs = (0, 3, 6, 10, 12)
    for order, key in enumerate(chord):
        side = (-.55, .37, -.28, .58)[order]
        if not boss or style in ("half", "build", "final"):
            mix.note(start, "pad", key - 12 if boss else key, 14.5, .062 if easy else .048, side)
        for slot in stabs:
            long = slot == 0 or (slot == 6 and not home)
            gate = (5.6 if easy else 2.6) if long else 1.04
            mix.note(start + slot + .038 * order, "horn" if boss else "keys",
                     key, gate, .077 if long else .061, side)
    if style in ("funk", "verse", "final"):
        for slot in (2, 5, 7, 11, 13, 14):
            key = chord[(slot + bar) % 4]
            mix.note(start + slot + .08, "chop", key + 12, .62, .083, .54)
    if style in ("rise", "build", "final") or (boss and not easy):
        for slot in range(0, 16, 1 if style in ("final", "build") else 2):
            key = chord[(0, 1, 2, 3, 1, 3, 2, 1)[slot % 8]]
            mix.note(start + slot, "glass", key + 12, 1.02, .067, -.51 if slot % 4 else .49)


def song(name, tempo, sections):
    mix = Mix(name, tempo, len(sections) * 8)
    if name == "home":
        for time, side in ((0, -.47), (1.4, .53), (15, -.34)):
            mix.put(mix.rhythm, time, hiss(2.9, 1.4, .009, .39, int(time * RATE), .48), .41, side)
        mix.put(mix.music, 27 * mix.step, pip(.093, 740, 1094, 110), .151, .45)
        mix.put(mix.music, 28 * mix.step, pip(.178, 829, 1237, -102), .16, .38)
    elif name == "boss":
        for slot in (0, 6, 16, 22):
            mix.put(mix.music, slot * mix.step, zap(.46, 247, 249, .083, 1.5), .17, -.42)
    for section, (progression, lines, first, second, instrument, octave) in enumerate(sections):
        changes = [[pitch(note) for note in VOICINGS[label].split()] for label in progression.split()]
        for index, line in enumerate(lines):
            bar = 8 * section + index
            style = first if index < 4 else second
            mix.dynamics(bar, style)
            rhythm(mix, bar, style)
            backing(mix, bar, changes, style)
            level = .275 if instrument in ("glass", "bell") else .223
            melody(mix, bar * 16, line, instrument, level, octave, style in ("rise", "final"))
            if style in ("hook", "funk", "verse") and index % 2:
                for slot, key in zip((9, 11, 12, 14), changes[index][1:]):
                    mix.note(bar * 16 + slot, "glass", key + 12, 1.4, .11, -.42, .7)
    mix.render()
    voice.cache_clear()


def soundtrack():
    song("home", 126, [
        (QUAY, POSTMARK, "surf", "funk", "glass", 0),
        (LIFT, SKYLINE, "funk", "rise", "kite", 0),
    ])
    song("run", 174, [
        (QUAY, POSTMARK, "hook", "hook", "kite", 0),
        (LIFT, TAILWIND, "hook", "rise", "kite", 0),
        (DRIFT, CANAL, "verse", "verse", "glass", 0),
        (LIFT, SKYLINE, "half", "build", "bell", 0),
        (QUAY, POSTMARK, "rise", "hook", "kite", 0),
        (DRIFT, CANAL, "hook", "verse", "horn", 0),
        (LIFT, SKYLINE, "half", "rise", "kite", 0),
        (LIFT, TAILWIND, "final", "final", "kite", 0),
    ])
    song("boss", 186, [
        (SQUID, INK, "hook", "hook", "horn", -12),
        (SQUID, CROWN, "hook", "rise", "horn", 0),
        (SQUID, INK, "half", "build", "glass", 0),
        (SQUID, UNDERTOW, "final", "final", "horn", 0),
    ])


def pip(duration, start, end, curl):
    def syllable(time):
        part = time / duration
        phase = tau * time * (start + (end - start) * part / 2)
        phase += 2 * duration * curl * (1 - cos(part * tau / 2)) + .46 * sin(tau * 22 * time)
        vowel = sin(phase + .71 * sin(2 * phase)) + .32 * sin(2.01 * phase)
        trill = .85 + .15 * sin(tau * time * 41)
        return vowel * trill * envelope(time, .009, duration * .66, duration * .34)

    return signal(duration, syllable)


def zap(duration, base, bend, sweep, grit):
    def sample(time):
        phase = slide(time, base, bend, sweep)
        warp = grit * sin(.51 * phase) * exp(-time * 12)
        body = sin(phase + warp) + .32 * sin(phase * 2.011 + warp)
        return tanh(body * 1.54) * exp(-3 * time / duration) * envelope(time, .001, duration * .6, duration * .4)

    return signal(duration, sample)


class Cue:
    def __init__(self, name, duration):
        self.name = name
        self.samples = silence(round(duration * RATE))

    def layer(self, time, wave, level):
        add(self.samples, round(time * RATE), wave, level)

    def notes(self, time, kind, notes, step, gate, level):
        for index, key in enumerate(notes.split()):
            if key != ".":
                wave = voice(kind, pitch(key), gate)
                self.layer(time + step * index, wave, level)
                self.layer(time + step * index + .093, wave, level * .17)

    def crack(self, duration, amount):
        self.layer(0, hiss(duration, 5 / duration, .13, .98, 18), amount)
        self.layer(.004, thump(duration, 379, 1444, .004, 9 / duration), .53 * amount)
        self.layer(.011, hiss(duration, 6 / duration, .018, .51, 54), .92 * amount)

    def chips(self, count, spread, freq, level):
        rng = random.Random(count)
        for _ in range(count):
            offset = rng.random()
            rate = freq * rng.uniform(.57, 1.38)
            wave = zap(.076, rate, -.55 * rate, .018, .86)
            self.layer(.016 + spread * offset, wave, level * (1 - offset * .81))

    def save(self):
        dc = 0
        for frame, sample in enumerate(self.samples):
            dc += .005 * (sample - dc)
            tail = min(1, (len(self.samples) - frame) / (.034 * RATE))
            self.samples[frame] = .78 * tanh(1.58 * (sample - dc)) * tail
        encode(self.name, self.samples)


def effects():
    tap = Cue("tap", .123)
    tap.layer(0, zap(.058, 648, -365, .006, .44), .64)
    tap.layer(.025, zap(.095, 1234, -491, .005, .19), .43)
    tap.layer(0, DRUMS["chick"], .42)
    tap.save()

    start = Cue("start", .57)
    start.layer(0, DRUMS["kick"], .7)
    start.layer(.018, hiss(.24, 12, .31, .93, 22, .069), .59)
    start.notes(.008, "glass", "D5 F#5 A5 D6", .063, .19, .59)
    start.layer(.19, zap(.25, 297, -140, .043, .76), .41)
    start.save()

    fire = Cue("fire", .219)
    fire.crack(.093, 1.1)
    fire.layer(.002, thump(.18, 73, 211, .018, 16, 2.85), .92)
    fire.layer(.008, zap(.127, 183, 1144, .022, 1.91), .66)
    fire.layer(.031, hiss(.18, 22, .22, .73), .78)
    fire.layer(.044, zap(.117, 1664, -1250, .049, .31), .22)
    fire.chips(7, .124, 2469, .16)
    fire.save()

    hit = Cue("hit", .142)
    hit.layer(0, thump(.104, 281, 692, .004, 41, 3.6), .8)
    hit.crack(.08, .93)
    hit.layer(.012, zap(.095, 1354, 1621, .012, 2.7), .6)
    hit.layer(.05, DRUMS["rim"], .27)
    hit.save()

    critical = Cue("critical", .33)
    critical.crack(.142, .97)
    critical.layer(0, thump(.143, 136, 951, .008, 23), .87)
    critical.layer(.009, zap(.112, 1491, 1149, .014, 2.31), .54)
    critical.notes(.025, "bell", "A5 D6", .058, .11, .5)
    critical.chips(9, .16, 3220, .15)
    critical.save()

    broken = Cue("break", .51)
    broken.crack(.20, 1.36)
    broken.layer(.006, thump(.355, 45, 177, .032, 11, 2.9), 1)
    broken.layer(.027, zap(.26, 86, 631, .04, 5.5), .49)
    broken.layer(.039, hiss(.45, 9, .028, .58, 53), 1.2)
    broken.chips(26, .36, 1996, .32)
    broken.save()

    dash = Cue("dash", .39)
    dash.layer(0, hiss(.32, 11, .045, .64, 17, .06), 1.9)
    dash.layer(.016, zap(.27, 102, 680, .054, 1.41), .58)
    dash.layer(.028, hiss(.21, 12, .32, 1, 3, .09), 1.25)
    dash.layer(.063, thump(.21, 62, 115, .039, 13), .85)
    dash.layer(.15, hiss(.24, 17, .17, .59, 28, .024), .78)
    dash.chips(17, .21, 1780, .14)
    dash.save()

    pulse = Cue("pulse", .77)
    pulse.layer(0, zap(.19, 1238, -1040, .064, 1.71), .71)
    pulse.layer(.035, hiss(.45, 7, .084, .85, 11, .084), 1.4)
    pulse.layer(.077, thump(.51, 52, 267, .042, 7, 2.7), 1.14)
    pulse.layer(.098, zap(.52, 157, 699, .096, 2.85), .51)
    pulse.notes(.09, "glass", "D4 A4 D5 E5 A5", .039, .33, .32)
    pulse.chips(34, .59, 2440, .14)
    pulse.save()

    hurt = Cue("hurt", .36)
    hurt.crack(.17, .92)
    hurt.layer(0, thump(.30, 51, 137, .019, 11, 3), .84)
    for offset, freq in ((0, 239), (.064, 184), (.113, 113)):
        hurt.layer(offset, zap(.204, freq, 144, .031, 3.7), .64)
    hurt.layer(.106, hiss(.24, 14, .072, .58), .85)
    hurt.save()

    heal = Cue("heal", .54)
    heal.notes(0, "glass", "F#5 A5 B5 D6", .065, .18, .47)
    heal.layer(.001, zap(.23, 433, -221, .06, .62), .54)
    heal.layer(.19, hiss(.21, 16, .43, 1, 7), .43)
    heal.save()

    talk = Cue("talk", .394)
    talk.layer(0, pip(.096, 632, 965, 200), .68)
    talk.layer(.112, pip(.058, 761, 532, -79), .64)
    talk.layer(.188, pip(.17, 740, 1254, -148), .66)
    talk.layer(.31, zap(.084, 2336, -610, .015, .17), .17)
    talk.save()

    alert = Cue("alert", .402)
    for offset in (0, .147):
        alert.layer(offset, zap(.171, 781, -298, .017, .62), .49)
        alert.layer(offset + .027, zap(.133, 1064, -201, .016, .73), .32)
    alert.layer(0, DRUMS["clap"], .38)
    alert.save()

    clear = Cue("clear", 1.22)
    clear.layer(.026, DRUMS["clap"], .56)
    clear.notes(.033, "kite", "D5 F#5 A5 . B5", .106, .089, .46)
    clear.notes(.033, "glass", "D6 F#6 A6 . B6", .106, .15, .158)
    clear.notes(.56, "bell", "A5 D6", .089, .24, .51)
    clear.notes(.65, "keys", "D4 F#4 A4 E5", .012, .29, .26)
    clear.layer(.65, DRUMS["kick"], .72)
    clear.layer(.65, DRUMS["crash"], .49)
    clear.save()

    win = Cue("win", 2.65)
    beat = .32
    for step, label in enumerate(("G", "A", "F#m", "Bm", "G", "A", "D")):
        root, *chord = VOICINGS[label].split()
        length = .17 if step < 6 else .56
        win.notes(step * beat, "bass", root, 0, length, .56)
        win.notes(step * beat, "keys", " ".join(chord), .007, length, .178)
        win.layer(step * beat, DRUMS["snare" if step % 2 else "kick"], .59)
        win.layer(step * beat + .15, DRUMS["open"], .33)
    win.notes(0, "horn", "D5 . . F#5 . . A5 . . . B5 . A5 . F#5 .", .08, .15, .51)
    win.notes(.96, "glass", "D6 C#6 B5 A5", .08, .13, .39)
    win.notes(1.28, "kite", "B5 A5 E5 A5", .16, .125, .47)
    win.notes(1.92, "horn", "D5 A5 D6", .017, .41, .36)
    win.layer(1.92, DRUMS["crash"], .67)
    win.layer(2.16, pip(.092, 788, 1150, 210), .43)
    win.layer(2.28, pip(.23, 940, 1460, 176), .46)
    win.save()

    lose = Cue("lose", 1.59)
    lose.layer(0, DRUMS["tom"], .71)
    lose.notes(.014, "keys", "D5 C#5 B4 F#4", .212, .19, .49)
    lose.notes(.014, "bass", "B1 A1 G1 F#1", .212, .18, .51)
    lose.notes(.85, "keys", "B3 D4 F#4 C#5", .012, .57, .28)
    lose.layer(.854, pip(.174, 761, 598, 41), .47)
    lose.layer(1.06, pip(.39, 538, 259, -32), .43)
    lose.save()


if __name__ == "__main__":
    SOUND.mkdir(parents=True, exist_ok=True)
    effects()
    soundtrack()
