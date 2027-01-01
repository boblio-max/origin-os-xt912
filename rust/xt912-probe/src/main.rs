//! no_std ARMv7 Linux syscall probe for Motorola XT912 (Origin OS low-level layer).
//!
//! Pure Rust, no libc, no allocator, statically linkable. Runs on stock Android 2.3.5
//! (armv7-linux-androideabi) and on Debian armhf (armv7-unknown-linux-musleabihf).
//! Non-destructive: only reads /proc and /sys and probes kexec_load with zero segments.

#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

const SYS_EXIT: usize = 1;
const SYS_READ: usize = 3;
const SYS_WRITE: usize = 4;
const SYS_OPEN: usize = 5;
const SYS_CLOSE: usize = 6;
const SYS_KEXEC_LOAD: usize = 347; // ARM EABI __NR_kexec_load
const O_RDONLY: usize = 0;

// AAPCS-compliant ARM EABI syscall stub: saves/restores r7 (callee-saved).
global_asm!(
    ".section .text.arm_syscall4,\"ax\",%progbits",
    ".arm",
    ".syntax unified",
    ".global arm_syscall4",
    ".type arm_syscall4, %function",
    "arm_syscall4:",
    "mov r12, sp",
    "push {{r4, r5, r6, r7, r8, r9, r10, r11, lr}}",
    "mov r7, r0",
    "mov r0, r1",
    "mov r1, r2",
    "mov r2, r3",
    "ldr r3, [r12]",
    "svc #0",
    "pop {{r4, r5, r6, r7, r8, r9, r10, r11, pc}}",
    ".size arm_syscall4, .-arm_syscall4",
);

extern "C" {
    fn arm_syscall4(n: usize, a1: usize, a2: usize, a3: usize, a4: usize) -> isize;
}

#[inline(always)]
unsafe fn syscall1(n: usize, a1: usize) -> isize {
    arm_syscall4(n, a1, 0, 0, 0)
}

#[inline(always)]
unsafe fn syscall3(n: usize, a1: usize, a2: usize, a3: usize) -> isize {
    arm_syscall4(n, a1, a2, a3, 0)
}

#[inline(always)]
unsafe fn syscall4(n: usize, a1: usize, a2: usize, a3: usize, a4: usize) -> isize {
    arm_syscall4(n, a1, a2, a3, a4)
}

fn puts(s: &str) {
    unsafe {
        syscall4(SYS_WRITE, 1, s.as_ptr() as usize, s.len(), 0);
    }
}

fn starts_with(line: &[u8], prefix: &[u8]) -> bool {
    line.len() >= prefix.len() && &line[..prefix.len()] == prefix
}

fn contains(line: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    for i in 0..=line.len().saturating_sub(needle.len()) {
        if &line[i..i + needle.len()] == needle {
            return true;
        }
    }
    false
}

static mut BUF: [u8; 16 * 1024] = [0u8; 16 * 1024];

/// Reads a /proc or /sys file and prints lines matching any prefix (or all if prefixes empty).
fn print_lines(path: &str, prefixes: &[&[u8]]) {
    let mut cpath = [0u8; 128];
    if path.len() + 1 > cpath.len() {
        return;
    }
    cpath[..path.len()].copy_from_slice(path.as_bytes());
    let fd = unsafe { syscall3(SYS_OPEN, cpath.as_ptr() as usize, O_RDONLY, 0) };
    if fd < 0 {
        puts("[skip] ");
        puts(path);
        puts("\n");
        return;
    }
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
    let n = unsafe { syscall3(SYS_READ, fd as usize, buf.as_mut_ptr() as usize, buf.len()) };
    unsafe {
        syscall1(SYS_CLOSE, fd as usize);
    }
    if n <= 0 {
        return;
    }
    let mut start = 0usize;
    let data = &buf[..n as usize];
    for i in 0..data.len() {
        if data[i] == b'\n' {
            let line = &data[start..i];
            let ok = prefixes.is_empty() || prefixes.iter().any(|p| starts_with(line, p));
            if ok && !line.is_empty() {
                unsafe {
                    syscall4(SYS_WRITE, 1, line.as_ptr() as usize, line.len(), 0);
                    syscall4(SYS_WRITE, 1, "\n".as_ptr() as usize, 1, 0);
                }
            }
            start = i + 1;
        }
    }
}

fn print_tag(tag: &str) {
    puts("=== ");
    puts(tag);
    puts(" ===\n");
}

fn probe() {
    puts("Origin OS Rust low-level probe (ARMv7, no_std, no libc)\n");

    print_tag("kernel");
    print_lines("/proc/version", &[]);
    print_lines("/proc/cmdline", &[]);

    print_tag("cpu");
    print_lines(
        "/proc/cpuinfo",
        &[b"Processor", b"Hardware", b"CPU architecture", b"Features"],
    );

    print_tag("battery");
    print_lines("/sys/class/power_supply/battery/capacity", &[]);

    print_tag("mounts (stock partitions)");
    print_lines("/proc/mounts", &[b"/dev/block/"]);

    // Non-destructive kexec capability check: kexec_load(entry=0, nr_segments=0, ...)
    // returns -EINVAL (22) if syscall exists, -ENOSYS (38) if kernel lacks kexec.
    print_tag("kexec capability");
    let r = unsafe { syscall4(SYS_KEXEC_LOAD, 0, 0, 0, 0) };
    if r == -38 {
        puts("kexec_load: ENOSYS (stock kernel has NO kexec -> dual-boot needs another path)\n");
    } else if r < 0 {
        puts("kexec_load: present, errno=");
        let mut e = (-r) as u32;
        let mut digits = [0u8; 10];
        let mut k = 10;
        loop {
            k -= 1;
            digits[k] = b'0' + (e % 10) as u8;
            e /= 10;
            if e == 0 {
                break;
            }
        }
        unsafe {
            syscall4(SYS_WRITE, 1, digits[k..].as_ptr() as usize, 10 - k, 0);
        }
        puts(" (EINVAL=22 expected for zero segments)\n");
    } else {
        puts("kexec_load: unexpected success\n");
    }

    print_tag("origin boot flag");
    print_lines("/proc/sys/kernel/kexec_load_disabled", &[]);
    print_lines("/data/local/tmp/origin-boot-mode", &[]);

    // Silence unused warning for helper used by future boot-selector features.
    let _ = contains(b"", b"");
}

#[no_mangle]
pub extern "C" fn memcmp(a: *const u8, b: *const u8, n: usize) -> i32 {
    for i in 0..n {
        let x = unsafe { *a.add(i) };
        let y = unsafe { *b.add(i) };
        if x != y {
            return x as i32 - y as i32;
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn bcmp(a: *const u8, b: *const u8, n: usize) -> i32 {
    memcmp(a, b, n)
}

#[no_mangle]
pub extern "C" fn memcpy(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    for i in 0..n {
        unsafe { *dst.add(i) = *src.add(i) };
    }
    dst
}

#[no_mangle]
pub extern "C" fn memset(dst: *mut u8, c: i32, n: usize) -> *mut u8 {
    for i in 0..n {
        unsafe { *dst.add(i) = c as u8 };
    }
    dst
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    unsafe {
        syscall1(SYS_EXIT, 1);
    }
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    probe();
    unsafe { syscall1(SYS_EXIT, 0); }
    loop {}
}
