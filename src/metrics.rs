#[repr(C)]
#[derive(Default)]
struct FileTime {
    low: u32,
    high: u32,
}

impl FileTime {
    fn ticks(self) -> u64 {
        (u64::from(self.high) << 32) | u64::from(self.low)
    }
}

#[repr(C)]
#[derive(Default)]
struct MemoryStatusEx {
    length: u32,
    memory_load: u32,
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
    total_virtual: u64,
    avail_virtual: u64,
    avail_extended_virtual: u64,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetSystemTimes(idle: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> i32;
    fn GlobalMemoryStatusEx(status: *mut MemoryStatusEx) -> i32;
}

#[derive(Clone, Copy)]
struct Times {
    idle: u64,
    kernel: u64,
    user: u64,
}

static mut PREVIOUS: Option<Times> = None;

fn busy(previous: Times, current: Times) -> Option<u8> {
    let idle = current.idle.checked_sub(previous.idle)?;
    let kernel = current.kernel.checked_sub(previous.kernel)?;
    let user = current.user.checked_sub(previous.user)?;
    // Windows includes idle time in kernel time.
    let active = u128::from(kernel.checked_sub(idle)?) + u128::from(user);
    let total = u128::from(kernel) + u128::from(user);
    (active * 100).checked_div(total).map(|p| p as u8)
}

fn ram(load: u32) -> Option<u8> {
    (load <= 100).then_some(load as u8)
}

/// Returns CPU busy and physical memory usage as whole percentages.
/// CPU needs two successful readings. Invalid intervals yield None.
///
/// # Safety
/// Call only from a single owner thread, without reentrancy.
pub unsafe fn sample() -> (Option<u8>, Option<u8>) {
    let mut idle = FileTime::default();
    let mut kernel = FileTime::default();
    let mut user = FileTime::default();
    let cpu = if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0 {
        let current = Times {
            idle: idle.ticks(),
            kernel: kernel.ticks(),
            user: user.ticks(),
        };
        // Single-owner contract protects both accesses.
        let previous = unsafe { PREVIOUS };
        unsafe { PREVIOUS = Some(current) };
        previous.and_then(|old| busy(old, current))
    } else {
        None
    };

    let mut status = MemoryStatusEx {
        length: core::mem::size_of::<MemoryStatusEx>() as u32,
        ..MemoryStatusEx::default()
    };
    let memory = if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 {
        ram(status.memory_load)
    } else {
        None
    };
    (cpu, memory)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: Times = Times { idle: 10, kernel: 20, user: 30 };

    #[test]
    fn uses_deltas_and_counts_idle_once() {
        assert_eq!(busy(BASE, Times { idle: 13, kernel: 24, user: 36 }), Some(70));
        assert_eq!(busy(BASE, Times { idle: 14, kernel: 24, ..BASE }), Some(0));
        assert_eq!(busy(BASE, Times { user: 31, ..BASE }), Some(100));
    }

    #[test]
    fn rejects_empty_regressing_or_inconsistent_intervals() {
        assert_eq!(busy(BASE, BASE), None);
        assert_eq!(busy(BASE, Times { idle: 9, ..BASE }), None);
        assert_eq!(busy(BASE, Times { kernel: 19, ..BASE }), None);
        assert_eq!(busy(BASE, Times { user: 29, ..BASE }), None);
        assert_eq!(busy(BASE, Times { idle: 11, user: 32, ..BASE }), None);
    }

    #[test]
    fn wide_counters_do_not_overflow() {
        let zero = Times { idle: 0, kernel: 0, user: 0 };
        let max = Times { idle: u64::MAX, kernel: u64::MAX, user: u64::MAX };
        assert_eq!(busy(zero, max), Some(50));
    }

    #[test]
    fn windows_layout_and_load() {
        assert_eq!(core::mem::size_of::<FileTime>(), 8);
        assert_eq!(core::mem::size_of::<MemoryStatusEx>(), 64);
        assert_eq!(FileTime { low: 3, high: 1 }.ticks(), (1u64 << 32) + 3);
        assert_eq!(ram(100), Some(100));
        assert_eq!(ram(256), None);
    }
}
