mod uncached_memory {
    pub struct UncachedHeapMemory<T>(Box<[T]>);
    impl UncachedHeapMemory<u32> {
        pub fn new_with_align(n: usize, _: usize) -> Self {
            Self(vec![0; n].into_boxed_slice())
        }
        pub fn as_ptr(&mut self) -> *mut u32 {
            self.0.as_mut_ptr()
        }
        pub fn read(&self, i: usize) -> u32 {
            self.0[i]
        }
        pub fn write(&mut self, i: usize, v: u32) {
            self.0[i] = v
        }
    }
}
struct SPMEM;
static mut MEM: [u32; 2048] = [0; 2048];
static mut FAULT: usize = 0;
impl SPMEM {
    fn write(i: usize, n: u32) {
        unsafe { MEM[i / 4] = n }
    }
    fn read(i: usize) -> u32 {
        unsafe { MEM[i / 4] }
    }
}
fn soft_assert_eq2(a: u32, b: u32, msg: impl FnOnce() -> String) -> Result<(), String> {
    if a == b {
        Ok(())
    } else {
        Err(msg())
    }
}
struct RSP;
impl RSP {
    fn wait_until_dma_completed() {}
    fn start_dma_cpu_to_sp(p: *const u8, b: u32, l: u32) {
        Self::transfer(p as *mut u32, b, l, true)
    }
    unsafe fn start_dma_sp_to_cpu(b: u32, p: *mut u8, l: u32) {
        Self::transfer(p.cast(), b, l, false)
    }
    fn transfer(p: *mut u32, b: u32, l: u32, incoming: bool) {
        assert_eq!(l, 0x80300f);
        let f = unsafe { FAULT };
        let size = ((l as usize & 4095) + 8) & !7;
        let pitch = size + if f == 6 { 0 } else { (l >> 20) as usize };
        for row in 0..=((l as usize >> 12) & 255) {
            if f == row + 1 {
                continue;
            }
            let index = if f == 5 && row < 2 { 1 - row } else { row };
            for off in (0..size).step_by(4) {
                let sp = b as usize + row * size + off;
                let i = (index * pitch + off) / 4;
                assert!(i < 28);
                let bit = u32::from(f == 7 && row == 3 && off == 12);
                unsafe {
                    if incoming {
                        SPMEM::write(sp, p.add(i).read() ^ bit);
                    } else {
                        p.add(i).write(SPMEM::read(sp) ^ bit);
                    }
                }
            }
        }
        match f {
            8 if incoming => SPMEM::write(b as usize + 64, 0),
            8 => unsafe { p.add(22).write(0) },
            9 => SPMEM::write(b as usize ^ 4096, 0),
            10 => unsafe { p.add(4).write(0) },
            _ => (),
        }
    }
}
fn main() {
    for bank in [0, 4096] {
        for incoming in [true, false] {
            for f in (0..=10).chain([0]) {
                unsafe {
                    FAULT = f;
                }
                let err = check_distinct_rows(bank, incoming).err();
                println!("bank={bank:x} incoming={incoming} fault={f} {err:?}");
                let want = match f {
                    0 => None,
                    9 => Some("other bank word 4".to_owned()),
                    10 => Some("RDRAM word 8".to_owned()),
                    _ if incoming => {
                        Some(format!("SP word {}", [0, 4, 8, 12, 16, 4, 8, 19, 20][f]))
                    }
                    _ => Some(format!(
                        "RDRAM word {}",
                        [0, 4, 10, 16, 22, 4, 8, 25, 26][f]
                    )),
                };
                assert_eq!(err, want);
            }
        }
    }
}
