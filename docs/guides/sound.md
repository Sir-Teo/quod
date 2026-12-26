# Music and sound

For everybody who plays, sings, tunes, mixes or only wants to hear what 440 Hz is. Chords, scales, keys, transposing, tempo, and sounds that you can hear, look at and save.

## A chord

```ask
c major chord
```

The answer shows the keys on a piano, where the fingers go on a guitar, and a button to hear it. Nothing plays before you press the button.

```ask
what chord is C E G
```

```ask
guitar chord F
```

- ChordNotes
- ChordFromNotes
- GuitarChord
- PlayChord

## Scales and keys

```ask
notes in d minor
```

```ask
chords in the key of g
```

```ask
circle of fifths
```

- ScaleNotes
- ChordsInKey
- RelativeKey
- KeySignature
- CircleOfFifths

## Another key

```ask
transpose c g am f up 2
```

```ask
capo 3 g d em c
```

C sharp and D flat are the same key of a piano and two names. Here a note gets the name that its scale needs, so that every letter comes once. The German H is understood as B.

- TransposeChords
- TransposeNotes
- CapoChords
- KeyOfChords
- SoundingNote

## A note and its frequency

```ask
frequency of middle c
```

```ask
what note is 450 hz
```

All of this is for equal temperament and an A of 440 Hz, unless you say another one: `frequency of a4 at 442 hz`.

- NoteFrequency
- NearestNote
- StringTuning
- Overtones
- TuningSystems

## Tempo

```ask
tempo 120 delay
```

```ask
bpm 128 length of 32 bars
```

- DelayTimes
- BarsDuration
- TempoMeaning
- Metronome

## Tones that you can hear

```ask
play 440 hz
```

```ask
play 440 hz and 442 hz together
```

Two tones that are nearly the same swing: louder and softer, here twice a second.

```quod
Play[Sin[2 Pi 440 t] + Sin[2 Pi 660 t]/2, {t, 0, 2}]
```

A sound is a value like any other. It can be mixed, cut, repeated, drawn and saved as a WAV file, and `SoundSamples` hands it to everything that works with [signals](guide:signals).

- Tone
- TonesTogether
- Noise
- ToneSweep
- Play
- AudioJoin
- AudioOverlay
- AudioFade
- SaveSound

Begin quietly. A very high or very low tone is hard to hear and can be too loud for the ears all the same.

## Not there yet

- Notes on a staff. The keys of a piano are drawn.
- MIDI files.
- Chords in another tuning than the equal one.
