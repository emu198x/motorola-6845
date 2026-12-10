# motorola-6845

The Motorola 6845 CRT controller (CRTC), as a Rust crate you can use on its
own.

| Crate | Registry |
|---|---|
| [`emu198x-motorola-6845`](https://github.com/emu198x/motorola-6845/tree/main/crates/emu198x-motorola-6845) | [crates.io](https://crates.io/crates/emu198x-motorola-6845) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The BBC Micro, the Amstrad CPC and the Commodore
PET use it.

## What it models

The 6845 draws no pixels. It produces timing signals and addresses for
other hardware to draw from, and the crate models those.

- **Registers:** R0 to R17, with each part's write masks and read-back rules.
- **Addresses:** the memory address (MA0 to MA13) and raster address (RA0 to
  RA4), including the alternate-line scan of interlace sync and video mode.
- **Sync and display:** horizontal and vertical sync pulses, display enable,
  and the vertical adjust period.
- **Cursor:** its position and raster shape, and the steady, hidden, 16-field
  and 32-field blink modes.
- **Light pen:** the registers, which software cannot write.

The caller ticks it once per character clock, at 1 or 2 MHz depending on the
machine, and reads the outputs.

Two parts are modelled, chosen with `set_variant`. `Mc6845` covers the
MC6845 and UM6845R, which the CPC community calls types 2 and 1. `Hd6845s`
covers the HD6845S, also sold as UM6845, which is CPC type 0. They differ in
register read-back, cursor shape, sync width and write masks. `Mc6845` is
the default. I have not checked other variants.

## Using it

```rust
use emu198x_motorola_6845::{Crtc6845, Crtc6845Variant};

let mut crtc = Crtc6845::new();
crtc.set_variant(Crtc6845Variant::Hd6845s);
// Horizontal total R0 = 63: a line is 64 characters.
crtc.write_address(0);
crtc.write_data(63);
let frame_started = crtc.tick();
let address = crtc.memory_address();
```

The [API documentation](https://docs.rs/emu198x-motorola-6845) is on docs.rs.

## How it is checked

The two integration test files in
[`tests/`](https://github.com/emu198x/motorola-6845/tree/main/crates/emu198x-motorola-6845/tests)
carry header comments naming their sources. The unit tests in
[`src/lib.rs`](https://github.com/emu198x/motorola-6845/blob/main/crates/emu198x-motorola-6845/src/lib.rs)
mostly do not. MAME, b-em, jsbeeb and Arnold are emulators, which are
implementations, not measurements of hardware.

| Area | Checked against |
|---|---|
| Register widths and write permissions | Motorola's 1977 MC6845 data sheet, Table 2, and Hitachi's U70-A data book (1987) |
| Sync pulse lengths, measured at the pins | Motorola's 1977 data sheet and Hitachi's U70-A data book |
| Which registers read back on each part | Arnold's read tables, per part, as a source comment says |
| Interlace raster addresses and field length | The *BBC Micro Advanced User Guide* figure 18.2c, and b-em |
| Vertical sync position | MAME's `mc6845.cpp` |
| Cursor blink | The Motorola data sheet and the *Advanced User Guide*; b-em and jsbeeb gate the same way |
| Everything else in `src/lib.rs` | No source named in the tests |

No test here compares the crate with a recording from a real 6845.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Amotorola-6845),
where this chip's issues carry the `chip:motorola-6845` label. This list was
last checked against it on 10 December 2026.

- **Both parts share one interlaced row-end rule.** The manufacturers' data
  sheets program interlaced vertical timing differently, and the chip
  ignores that.
  ([emu198x#166](https://github.com/emu198x/emu198x/issues/166))

## Uncertainties

These are places where I don't know that the crate is right.

- **A zero horizontal sync width.** The Motorola data sheet says zero
  suppresses HSYNC. The HD6845S data sheet calls zero unprogrammable. The
  crate suppresses HSYNC for both parts and treats the HD6845S case as an
  unsupported setting.
- **A vertical sync position of row 0.** The pulse never fires, because the
  frame-restart paths return without testing it. The source says no machine
  here sets R7 to 0, so it is left alone.

## Not modelled

- **Half-line vertical sync displacement in interlace.** The chip alternates
  fields and drives the right raster addresses, but does not displace VSYNC
  by half a line.
  ([emu198x#166](https://github.com/emu198x/emu198x/issues/166))
- **HD6845S display and cursor skew.** The chip has no timed skew. The BBC
  Micro applies R8 cursor skew in its own machine code, so a chip-level
  correction has to avoid applying it twice.
  ([emu198x#166](https://github.com/emu198x/emu198x/issues/166))

## Notes

- [Registers, timing and the evidence behind them](https://github.com/emu198x/motorola-6845/blob/main/notes/6845.md):
  the 6845 and HD6845S register map, the sources, and what the crate does
  and does not implement.

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use this crate on its own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which chip is at fault before filing.

The most useful reports name the machine and the 6845 part number, include
the register values you programmed, and say what real hardware does and how
you know: a data sheet page, a recording, or a test program.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

The crate is versioned on its own and bumps only when it changes; see the
[changelog](https://github.com/emu198x/motorola-6845/blob/main/crates/emu198x-motorola-6845/CHANGELOG.md). Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
