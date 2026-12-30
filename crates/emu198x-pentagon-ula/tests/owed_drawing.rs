//! Leaving drawing owed must never show: the same pins give the same clock and
//! interrupt on every half-cycle, and the same picture and saved state once
//! settled, wherever the settling falls.

use emu198x_bus_sinclair_zx_spectrum::timing::{SCREEN_HEIGHT, SCREEN_WIDTH};
use emu198x_bus_sinclair_zx_spectrum::{MemoryBus, Ula};
use emu198x_pentagon_ula::PentagonUla;

struct Ram(Vec<u8>);
impl MemoryBus for Ram {
    fn read(&self, addr: u16) -> u8 {
        self.0[usize::from(addr)]
    }
    fn write(&mut self, addr: u16, value: u8) {
        self.0[usize::from(addr)] = value;
    }
    fn is_contended(&self, addr: u16) -> bool {
        (0x4000..0x8000).contains(&addr)
    }
    fn read_screen(&self, addr: u16) -> u8 {
        self.read(addr)
    }
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % n
    }
}

#[test]
fn owed_drawing_never_shows() {
    let mut rng = Rng(0x198C_5EED);
    let mut ram = Ram((0..65536).map(|_| rng.below(256) as u8).collect());
    let (mut stepped, mut owing) = (PentagonUla::new(), PentagonUla::new());
    let size = SCREEN_WIDTH * SCREEN_HEIGHT;
    let (mut a, mut b) = (vec![0; size], vec![0; size]);
    let (mut addr, mut mreq, mut iorq, mut rfsh) = (0, false, false, false);
    for _ in 0..20_000 {
        for _ in 0..rng.below(60) {
            if rng.below(2) == 0 {
                addr = rng.below(65536) as u16;
                mreq = rng.below(2) == 0;
                iorq = !mreq && rng.below(4) == 0;
                rfsh = rng.below(8) == 0;
            }
            stepped.tick(&ram, addr, mreq, iorq, rfsh, &mut a);
            owing.tick_owing(&ram, addr, mreq, iorq, rfsh, &mut b);
            assert_eq!(stepped.cpu_clock_active(), owing.cpu_clock_active());
            assert_eq!(stepped.interrupt_active(), owing.interrupt_active());
        }
        owing.settle(&ram, &mut b);
        assert_eq!(stepped.floating_bus(), owing.floating_bus());
        assert!(
            postcard::to_allocvec(&stepped).expect("saves")
                == postcard::to_allocvec(&owing).expect("saves"),
            "saved states differ"
        );
        if rng.below(4) == 0 {
            let border = rng.below(256) as u8;
            stepped.write_fe(border);
            owing.write_fe(border);
        }
        ram.write(0x4000 + rng.below(0x1B00) as u16, rng.below(256) as u8);
    }
    assert!(a == b, "pictures differ");
}

/// Passing a stretch at once leaves the same chip as ticking it, and it goes
/// right up to the change of the interrupt line.
#[test]
fn passing_equals_ticking() {
    let mut rng = Rng(0xF1EE_5EED);
    let ram = Ram((0..65536).map(|_| rng.below(256) as u8).collect());
    let (mut stepped, mut passed) = (PentagonUla::new(), PentagonUla::new());
    let size = SCREEN_WIDTH * SCREEN_HEIGHT;
    let (mut a, mut b) = (vec![0; size], vec![0; size]);
    let mut changes = 0;
    for turn in 0..3_000 {
        let free = passed.free_half_cycles();
        let run = if rng.below(2) == 0 {
            free
        } else {
            rng.below(u64::from(free) + 1) as u32
        };
        let interrupt = stepped.interrupt_active();
        for _ in 0..run {
            stepped.tick(&ram, 0x5000, true, false, false, &mut a);
            assert_eq!(stepped.interrupt_active(), interrupt);
        }
        passed.pass(run, false);
        for _ in 0..3 {
            stepped.tick(&ram, 0x5000, false, false, false, &mut a);
            passed.tick(&ram, 0x5000, false, false, false, &mut b);
        }
        if run == free {
            assert_ne!(stepped.interrupt_active(), interrupt, "turn {turn}");
            changes += 1;
        }
        assert!(
            postcard::to_allocvec(&stepped).expect("saves")
                == postcard::to_allocvec(&passed).expect("saves"),
            "turn {turn}: saved states differ"
        );
    }
    assert!(a == b, "pictures differ");
    assert!(changes > 1_000);
}
