// Host fixture for result routing only. Supply the expected arithmetic result.
struct u5(u8);
impl u5 {
    fn new(n: u8) -> Self {
        Self(n)
    }
    fn value(self) -> u8 {
        self.0
    }
}
struct Vector(u16);
impl Vector {
    fn new_with_broadcast_16(n: u16) -> Self {
        Self(n)
    }
}
struct SPMEM;
static mut MEM: [u32; 2048] = [0; 2048];
static mut EXPECT: u16 = 0;
static mut FAULT: usize = 0;
impl SPMEM {
    fn write(addr: usize, n: u32) {
        unsafe { MEM[addr / 4] = n }
    }
    fn read(addr: usize) -> u32 {
        unsafe { MEM[addr / 4] }
    }
    fn write_vector_into_dmem(addr: usize, v: &Vector) {
        for i in 0..4 {
            Self::write(addr + i * 4, v.0 as u32 * 65537)
        }
    }
}
fn soft_assert_eq2(a: u16, b: u16, msg: impl FnOnce() -> String) -> Result<(), String> {
    if a == b {
        Ok(())
    } else {
        Err(msg())
    }
}
struct RSP;
impl RSP {
    fn run_and_wait(pc: usize) {
        assert_eq!(pc, 0);
        let words: [u32; 11] = std::array::from_fn(|i| SPMEM::read(4096 + 4 * i));
        let fault = unsafe { FAULT };
        if fault == 0 {
            println!("IMEM {words:08x?}");
        }
        assert_eq!(words[0], 0xc8002000);
        assert_eq!(words[10], 13);
        let expected = unsafe { EXPECT };
        assert_eq!(
            words[1],
            0x4b000840
                | match expected {
                    0xfffa => 48,
                    0xffff => 49,
                    0xfe5b => 52,
                    0xfffe => 53,
                    _ => panic!(),
                }
        );
        let mut regs: [u16; 32] = std::array::from_fn(|i| 0xaa00 + i as u16);
        for (i, w) in words[2..6].iter().copied().enumerate() {
            assert_eq!(w & !(31 << 6), if i < 2 { 0x4b000032 } else { 0x4b000036 });
            let vd = ((w >> 6) & 31) as usize;
            assert_eq!(vd, i + 2);
            if fault != 9 + i {
                regs[vd] = expected ^ u16::from(fault == 1 + i);
            }
        }
        for (i, w) in words[6..10].iter().copied().enumerate() {
            assert_eq!(w & 0xffe0ff80, 0xe8002000);
            let addr = (w as usize & 127) * 16;
            assert_eq!(addr, 256 + i * 16);
            if fault != 5 + i {
                SPMEM::write(addr, (regs[((w >> 16) & 31) as usize] as u32) << 16);
            }
        }
    }
}
fn exercise(expected: u16, run: impl Fn() -> Result<(), String>) {
    let original = std::env::args().nth(1).unwrap() == "original";
    let labels = [
        "VRCPH should write upper value (first time)",
        "VRCPH should write upper value (second time)",
        "VRSQH should write upper value (first time)",
        "VRSQH should write upper value (second time)",
    ];
    for f in (0..=12).chain([0]) {
        unsafe {
            EXPECT = expected;
            FAULT = f;
            MEM = [0; 2048];
        }
        for i in 0..4 {
            SPMEM::write(256 + 16 * i, 0xbb000000 + ((i as u32) << 16));
        }
        let result = run().err();
        let observed = (0..4)
            .map(|i| SPMEM::read(256 + 16 * i) >> 16)
            .collect::<Vec<_>>();
        println!("expected={expected:x} fault={f} words={observed:x?} first={result:?}");
        let want = match f {
            0 => None,
            5..=8 => Some(f - 5),
            _ if original => [Some(0), Some(2), Some(3), None][(f - 1) % 4],
            _ => Some((f - 1) % 4),
        };
        assert_eq!(result.as_deref(), want.map(|i| labels[i]));
    }
}
