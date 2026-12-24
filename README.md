# pentagon-ula

The Pentagon 128's ULA, the video chip of the Russian Spectrum clone, as a
Rust crate you can use on its own.

| Crate | Registry |
|---|---|
| [`emu198x-pentagon-ula`](https://github.com/emu198x/pentagon-ula/tree/main/crates/emu198x-pentagon-ula) | [crates.io](https://crates.io/crates/emu198x-pentagon-ula) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The Pentagon 128 uses it.

## What it models

The Pentagon's ULA never gates the CPU clock, so there is no memory, I/O or
internal-op contention and no snow effect. The crate runs the 48K's 3.5 MHz
CPU over the Pentagon's own frame: 224 T-states a line and 320 lines, 71,680
T-states in all, which refreshes at 48.83 Hz.

It implements the `Ula` trait from `emu198x-bus-sinclair-zx-spectrum` over
the shared video engine in `emu198x-sinclair-zx-spectrum-ula`, and adds the
variant's own timing and port decoding. The machine ticks it every half-cycle
before the CPU and reads its pins between ticks. It renders palette indices;
RGBA conversion is a separate stage.

It models one Pentagon ULA. The source says Pentagon revisions vary in what
an unattached-port read returns, but the crate has no per-revision
behaviour, and I have not checked which revisions differ.

## Using it

```rust
use emu198x_bus_sinclair_zx_spectrum::Ula;
use emu198x_pentagon_ula::PentagonUla;

let ula = PentagonUla::new();
assert!(ula.cpu_clock_active());
assert_eq!(ula.frame_timing().tstates_per_frame, 71_680);
```

The [API documentation](https://docs.rs/emu198x-pentagon-ula) is on docs.rs.

### Save states

Version 0.2 preserves the video engine's pending fetches, border output
latch, VidEN and falling-edge phase and address in serialized state. Its
positional binary layout differs from 0.1. Callers must version their
enclosing save format and reject older payloads before decoding; missing
pipeline state cannot be recovered exactly. The Rust stepping API and
hardware algorithms are unchanged. After a restore the owner must call
`reattach_config` to reinstall the immutable timing configuration.

## How it is checked

The crate has unit tests in its source and one test file,
[`tests/no_contention.rs`](https://github.com/emu198x/pentagon-ula/blob/main/crates/emu198x-pentagon-ula/tests/no_contention.rs).
None of them names a hardware source or a reference emulator.

| Area | Checked against |
|---|---|
| Frame timing constants: 3.5 MHz CPU, 224 T-states a line, 320 lines, 71,680 a frame, empty contention pattern | The constants the crate itself declares; no source named |
| The CPU clock is live for two whole frames | A contract the test pins; no source named |

No test here compares the crate with a recording from a real Pentagon.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Apentagon-ula),
where this chip's issues carry the `chip:pentagon-ula` label. This list was
last checked against it on 10 December 2026.

No accuracy bugs are open against this chip.

## Uncertainties

These are places where I don't know that the crate is right.

- **What an unattached-port read returns.** The crate returns `$FF`. The
  source comment says Pentagon revisions vary and that most emulators settle
  on `$FF`. I have no measurement to say which revision this matches.
- **The tape input, bit 6 of port $FE.** With no tape signal, bit 6 reads
  back the last speaker bit written, as on an Issue 3 48K. I hold no
  primary source for the Pentagon's tape input. FUSE and ZEsarUX both give
  it that read-back, so the crate follows them.
- **Contention leaking in from the shared engine.** The no-contention test
  does not guard against it. Its header says so: removing the guard and
  making the clock query read the engine leaves the test green. A real
  guard would have to drive a whole machine and compare instruction
  timings.

## Not modelled

Nothing is recorded as deliberately left out.

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use this crate on its own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which chip is at fault before filing.

The most useful reports name the Pentagon model and revision, include the
program or timing sequence, and say what real hardware does and how you
know: a manual page, a recording, or a measurement.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

The crate is versioned on its own and bumps only when it changes; see the
[changelog](https://github.com/emu198x/pentagon-ula/blob/main/crates/emu198x-pentagon-ula/CHANGELOG.md).
Releases go through release-plz: merging its release pull request tags the
crate and publishes it.

Licensed under MIT or Apache-2.0, whichever you prefer. The repository's
`docs/provenance.md` says how we checked the code.
