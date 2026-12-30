//! Running many clocks at once has to match ticking, whatever the registers
//! hold and whenever they change.

use emu198x_motorola_6845::{Crtc6845, Crtc6845Variant};

struct Random(u32);

impl Random {
    fn below(&mut self, limit: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) % limit
    }
}

/// A value for `reg` that usually gives a picture small enough to finish.
fn value(random: &mut Random, reg: u8) -> u8 {
    if random.below(12) == 0 {
        return random.below(256) as u8;
    }
    (match reg {
        0 => 8 + random.below(60),
        1 | 2 => random.below(60),
        3 => random.below(256),
        4 | 6 | 7 => random.below(14),
        5 => random.below(4),
        8 => random.below(4),
        9 => random.below(12),
        10 => random.below(4) << 5 | random.below(6),
        11 => random.below(12),
        12 | 14 => random.below(3),
        _ => random.below(256),
    }) as u8
}

fn write(chips: [&mut Crtc6845; 2], reg: u8, value: u8) {
    for chip in chips {
        chip.write_address(reg);
        chip.write_data(value);
    }
}

#[test]
fn running_matches_ticking() {
    let (mut frames, mut vsyncs, mut hsyncs, mut cursors) = (0, 0, 0, 0);
    let (mut held, mut level) = (0, 0);
    for seed in 1..=400 {
        let mut random = Random(0x9E37_79B1_u32.wrapping_mul(seed));
        let (mut run, mut ticked) = (Crtc6845::new(), Crtc6845::new());
        if seed % 2 == 0 {
            run.set_variant(Crtc6845Variant::Hd6845s);
            ticked.set_variant(Crtc6845Variant::Hd6845s);
        }
        for reg in 0..16 {
            write([&mut run, &mut ticked], reg, value(&mut random, reg));
        }
        for step in 0..600 {
            if random.below(20) == 0 {
                let reg = random.below(16) as u8;
                write([&mut run, &mut ticked], reg, value(&mut random, reg));
            }
            let limit = [4, 40, 900][random.below(3) as usize];
            let ticks = 1 + random.below(limit);
            let unchanged = ticked.ticks_without_vertical_change();
            let vsync = ticked.vsync;
            let steady = ticked.steady_ticks();
            let (hsync, raster) = (ticked.hsync, ticked.raster_address());
            let first = ticked.next_memory_address();
            let mut display = None;
            let mut frame = false;
            for tick in 0..ticks {
                let ended = ticked.tick();
                if tick < unchanged {
                    held += 1;
                    assert!(
                        !ended && ticked.vsync == vsync,
                        "seed {seed}, step {step}: changed at {tick} of {unchanged}"
                    );
                }
                if tick < steady {
                    level += 1;
                    let enabled = ticked.display_enable;
                    assert!(
                        !ended
                            && *display.get_or_insert(enabled) == enabled
                            && (ticked.hsync, ticked.vsync, ticked.raster_address())
                                == (hsync, vsync, raster)
                            && (!enabled
                                || ticked.memory_address()
                                    == (first.wrapping_add(tick as u16) & 0x3FFF)),
                        "seed {seed}, step {step}: not steady at {tick} of {steady}"
                    );
                }
                frame |= ended;
                hsyncs += u32::from(ticked.hsync);
                vsyncs += u32::from(ticked.vsync);
                cursors += u32::from(ticked.cursor_active);
            }
            frames += u32::from(frame);
            assert_eq!(run.run(ticks), frame, "seed {seed}, step {step}: frame");
            assert_eq!(
                run.save_state(),
                ticked.save_state(),
                "seed {seed}, step {step}: state after {ticks} ticks"
            );
        }
    }
    assert!(
        frames > 1_000
            && vsyncs > 10_000
            && hsyncs > 10_000
            && cursors > 1_000
            && held > 100_000
            && level > 50_000,
        "too little happened: {frames} {vsyncs} {hsyncs} {cursors} {held} {level}"
    );
}
