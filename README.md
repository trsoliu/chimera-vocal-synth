# CHIMERA

A physical-modeling voice synthesizer in the browser. Every sound comes from a simulated
airway (lungs, vocal folds or syrinx, a branched vocal tract, lips, nose), not from samples.
The engine is Rust, compiled to WebAssembly for an AudioWorklet; the same code runs natively
for tests and the `chimera` CLI.

## What it does

- **Play**: drag the tongue, lips and jaw in a live cutaway of the head; vowel pad, encoders,
  computer keyboard and Web MIDI.
- **Speak**: English text (CMUdict with a letter-to-sound fallback), Mandarin (characters or
  pinyin, with lexical tones and tone sandhi) or IPA, turned into gestures and prosody, with the
  gestural score and a consonant chart on screen.
- **Sing**: piano roll with lyrics per note (English, or Mandarin one character per note);
  consonants land before the beat.
- **Beatbox**: pads and a step sequencer, every drum an articulatory gesture.
- **Bestiary**: songbird (two-voice syrinx), seal, alligator and elephant.
- **Duet** (`?show=<id>`): two 3D heads replay a pre-rendered song.

Male, female and child bodies blend continuously. Everything on screen animates from live
engine state: pressure in the airway, airflow, the vocal folds, spectra and formants.

## Run it

Needs Rust with the `wasm32-unknown-unknown` target, and Bun.

```sh
bun install
bun run dev        # builds the wasm, then Vite on 127.0.0.1:5317
bun run test       # wasm build, cargo test --workspace, bun test tests
```

The AudioWorklet needs a secure context, so open it on localhost or over HTTPS (for example
`tailscale serve`). Vercel builds it with `vercel.json`.

Offline renders and measurement:

```sh
cargo run --release -p chimera-cli -- render speech|text|mandarin|song|notes|beatbox|creature|vowels …
cargo run --release -p chimera-cli -- diagnose       # nasal leakage, formants, bandwidths, pitch
cargo run --release -p chimera-cli -- compare csd    # against a real singer (docs/csd-comparison.md)
cargo run --release -p chimera-cli -- compare tsp    # against 23 real speakers (docs/speech-comparison.md)
bun tools/spectrogram.ts in.wav out.png
```

Mandarin text can also use a local physical-timbre profile.

```sh
cargo run --release -p chimera-cli -- render mandarin out/mandarin "早上好。" male --timbre .private/timbre.json
```

The JSON object uses the fields of [`PhysicalTimbre`](crates/chimera/src/voice/timbre.rs).
An empty object uses the body's normal settings. The controls adjust vocal-fold opening and
closure, vocal tract dimensions and cross sections, and acoustic losses. The same settings
apply to every sentence.

The nasal tube uses `nasal_length_ratio` and `nasal_area_ratio`.
`velum_port_area_ratio` scales the acoustic opening for a given velum pose.
All three use `1.0` as the body's baseline.

`tract_section_area_ratios` has five values at the glottis, mid-pharynx, velum,
mid-mouth, and lips, in that order. The engine interpolates them along the
moving airway. Each multiplier ranges from `0.60` to `1.50` and defaults to
`1.0`.

To adjust specific vowel targets, pass a second JSON file with `--vowels`. A profile such
as `{"ɛ":{"jaw_cm":0.1,"tongue_y_cm":-0.1}}` modifies the score before the articulators
move. The adjustments use the planner's existing vowel transitions.

## Docs

- [docs/architecture.md](docs/architecture.md): the acoustic model (FDTD airway, sources,
  anatomy, gestures).
- [docs/rust-engine.md](docs/rust-engine.md): the engine's real-time and determinism contract,
  and the browser boundary.
- [docs/ui-redesign.md](docs/ui-redesign.md) and [docs/mockups/](docs/mockups/): the vector
  display look.
- [docs/csd-comparison.md](docs/csd-comparison.md): scoring the voice against the Children's
  Song Dataset.
- [docs/speech-comparison.md](docs/speech-comparison.md): scoring the speech against real
  speakers, phone by phone (the TSP speech database).
- [docs/hill-climb/](docs/hill-climb/): the rules and log for tuning the voice one measured
  step at a time.

Agents: see [AGENTS.md](AGENTS.md).

## License

[MIT](LICENSE). Bundled third-party files keep their own licenses: the CMU Pronouncing
Dictionary ([public/data/CMUDICT-LICENSE.txt](public/data/CMUDICT-LICENSE.txt)), the Mandarin
pinyin data ([public/data/MANDARIN-LICENSE.txt](public/data/MANDARIN-LICENSE.txt)) and the fonts
([public/fonts/](public/fonts/)).
