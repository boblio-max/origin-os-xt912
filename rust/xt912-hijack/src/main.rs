//! no_std ARMv7 ptrace 2nd-init hijack for Motorola XT912 (Origin OS low-level layer).
//!
//! Based on Skrilax_CZ's 2nd-init technique (GPLv2): attach to PID 1 (stock ramdisk
//! /init), inject argv/envp into a free anonymous mapping, set PC to the in-image
//! execve syscall stub, and detach. PID 1 then re-executes `/init` from the
//! rootfs (which is remountable rw in RAM) — our Origin OS switch_root payload.
//!
//! No disk partition or signed boot.img is written; a reboot restores stock Android
//! completely. `--dry-run` (default) only reads /proc/1 and locates the execve stub.

#![no_std]
#![no_main]
#![allow(dead_code)]

use core::arch::global_asm;
use core::panic::PanicInfo;

const SYS_EXIT: usize = 1;
const SYS_READ: usize = 3;
const SYS_WRITE: usize = 4;
const SYS_OPEN: usize = 5;
const SYS_CLOSE: usize = 6;
const SYS_PTRACE: usize = 26;

const PTRACE_PEEKDATA: usize = 2;
const PTRACE_POKEDATA: usize = 5;
const PTRACE_GETREGS: usize = 12;
const PTRACE_SETREGS: usize = 13;
const PTRACE_ATTACH: usize = 16;
const PTRACE_DETACH: usize = 17;

const O_RDONLY: usize = 0;
const O_WRONLY: usize = 1;
const O_CREAT: usize = 64;
const O_TRUNC: usize = 512;

// Linux ARM pt_regs: 18 u32 words; pc is index 15.
#[repr(C)]
#[derive(Copy, Clone)]
struct PtRegs {
    uregs: [u32; 18],
}

// execve stub in XT912 Gingerbread 2.3.5 stock /init (STMFD/MOV/SVC/LDMFD),
// confirmed live at 0x000081a0.
const EXECVE_SIG: [u8; 16] = [
    0x90, 0x00, 0x2D, 0xE9, 0x0B, 0x70, 0xA0, 0xE3,
    0x00, 0x00, 0x00, 0xEF, 0x90, 0x00, 0xBD, 0xE8,
];

// AAPCS-compliant ARM EABI syscall stub: saves/restores r7 (callee-saved),
// avoiding Rust inline-asm's frame-pointer restriction on r7.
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
    unsafe { syscall4(SYS_WRITE, 1, s.as_ptr() as usize, s.len(), 0); }
}

fn put_hex(v: u32) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut buf = [0u8; 10];
    buf[0] = b'0';
    buf[1] = b'x';
    for i in 0..8 {
        buf[2 + i] = HEX[((v >> (28 - i * 4)) & 0xf) as usize];
    }
    unsafe { syscall4(SYS_WRITE, 1, buf.as_ptr() as usize, buf.len(), 0); }
}

fn cstr(path: &str) -> Option<[u8; 128]> {
    let mut b = [0u8; 128];
    if path.len() + 1 > b.len() { return None; }
    b[..path.len()].copy_from_slice(path.as_bytes());
    Some(b)
}

fn read_file(path: &str, out: &mut [u8]) -> Option<usize> {
    let p = cstr(path)?;
    let fd = unsafe { syscall3(SYS_OPEN, p.as_ptr() as usize, O_RDONLY, 0) };
    if fd < 0 { return None; }
    let n = unsafe { syscall3(SYS_READ, fd as usize, out.as_mut_ptr() as usize, out.len()) };
    unsafe { syscall1(SYS_CLOSE, fd as usize); }
    if n < 0 { return None; }
    Some(n as usize)
}

fn write_file(path: &str, data: &[u8], mode: usize) -> bool {
    let Some(p) = cstr(path) else { return false };
    let fd = unsafe { syscall4(SYS_OPEN, p.as_ptr() as usize, O_WRONLY | O_CREAT | O_TRUNC, mode, 0) };
    if fd < 0 { return false; }
    let mut off = 0usize;
    while off < data.len() {
        let n = unsafe {
            syscall4(SYS_WRITE, fd as usize, data[off..].as_ptr() as usize, data.len() - off, 0)
        };
        if n <= 0 { unsafe { syscall1(SYS_CLOSE, fd as usize) }; return false; }
        off += n as usize;
    }
    unsafe { syscall1(SYS_CLOSE, fd as usize) == 0 }
}

static mut MAPS: [u8; 32 * 1024] = [0u8; 32 * 1024];
static mut ENV: [u8; 8 * 1024] = [0u8; 8 * 1024];
static mut INJECT: [u8; 2048] = [0u8; 2048];
static mut PAYLOAD: [u8; 64 * 1024] = [0u8; 64 * 1024];

fn parse_hex(s: &[u8]) -> Option<u32> {
    let mut v: u32 = 0;
    for &b in s {
        let d = match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' => b - b'a' + 10,
            b'A'..=b'F' => b - b'A' + 10,
            _ => return None,
        };
        v = (v << 4) | d as u32;
    }
    Some(v)
}

/// Returns (image_base, image_size, first_free_anon_addr) from /proc/1/maps.
fn pid1_maps() -> Option<(u32, u32, u32)> {
    let n = read_file("/proc/1/maps", unsafe { &mut *core::ptr::addr_of_mut!(MAPS) })?;
    let data = &unsafe { &*core::ptr::addr_of!(MAPS) }[..n];
    let mut base = 0u32;
    let mut size = 0u32;
    let mut free = 0u32;
    for line in data.split(|&b| b == b'\n') {
        let mut parts = line.split(|&b| b == b' ').filter(|p| !p.is_empty());
        let Some(range) = parts.next() else { continue };
        let mut r = range.split(|&b| b == b'-');
        let (Some(lo), Some(hi)) = (r.next(), r.next()) else { continue };
        let (Some(a), Some(b)) = (parse_hex(lo), parse_hex(hi)) else { continue };
        let perms = parts.next().unwrap_or(b"");
        let _offset = parts.next().unwrap_or(b"");
        let _dev = parts.next().unwrap_or(b"");
        let inode = parts.next().unwrap_or(b"");
        let path = parts.next().unwrap_or(b"");
        if base == 0 && path == b"/init" && perms.starts_with(b"r-x") {
            base = a;
            size = b - a;
        }
        if free == 0 && _dev == b"00:00" && inode == b"0" && perms.starts_with(b"rw-") {
            // Anonymous rw- mapping; its top is unused (heap/stack sit lower).
            free = b.saturating_sub(2048);
        }
    }
    if base != 0 && size != 0 && free != 0 { Some((base, size, free)) } else { None }
}

unsafe fn ptrace(request: usize, pid: usize, addr: usize, data: usize) -> isize {
    syscall4(SYS_PTRACE, request, pid, addr, data)
}

/// ARM ptrace quirk: PTRACE_PEEKDATA writes the word to `data` pointer and returns 0.
unsafe fn peek_word(addr: u32) -> Option<u32> {
    let mut word: u32 = 0;
    let ret = ptrace(PTRACE_PEEKDATA, 1, addr as usize, (&raw mut word as *mut u32) as usize);
    if ret == 0 { Some(word) } else { None }
}

unsafe fn poke_word(addr: u32, word: u32) -> bool {
    ptrace(PTRACE_POKEDATA, 1, addr as usize, word as usize) == 0
}

fn find_execve(base: u32, size: u32) -> Option<u32> {
    let sig_words: [u32; 4] = [
        u32::from_le_bytes(EXECVE_SIG[0..4].try_into().unwrap()),
        u32::from_le_bytes(EXECVE_SIG[4..8].try_into().unwrap()),
        u32::from_le_bytes(EXECVE_SIG[8..12].try_into().unwrap()),
        u32::from_le_bytes(EXECVE_SIG[12..16].try_into().unwrap()),
    ];
    let mut off = 0u32;
    while off + 16 <= size {
        let mut ok = true;
        for (i, want) in sig_words.iter().enumerate() {
            match unsafe { peek_word(base + off + (i * 4) as u32) } {
                Some(w) if w == *want => {}
                _ => { ok = false; break; }
            }
        }
        if ok { return Some(base + off); }
        off += 4;
    }
    None
}

fn wait_tracing_stop() -> bool {
    let mut st = [0u8; 512];
    for _ in 0..2000 {
        if let Some(n) = read_file("/proc/1/status", &mut st) {
            if st[..n]
                .split(|&b| b == b'\n')
                .any(|line| line.starts_with(b"State:\tt (tracing stop)"))
            {
                return true;
            }
        }
    }
    false
}

fn main() {
    puts("Origin OS 2nd-init hijack (ARMv7, no_std, ptrace PID 1)\n");
    let (base, size, free) = match pid1_maps() {
        Some(v) => v,
        None => { puts("ERROR: could not parse /proc/1/maps\n"); return; }
    };
    puts("/init base="); put_hex(base);
    puts(" size="); put_hex(size);
    puts(" free="); put_hex(free);
    puts("\n");

    let env_len = match read_file("/proc/1/environ", unsafe { &mut *core::ptr::addr_of_mut!(ENV) }) {
        Some(n) => n,
        None => { puts("ERROR: could not read /proc/1/environ\n"); return; }
    };

    puts("attaching to PID 1...\n");
    if unsafe { ptrace(PTRACE_ATTACH, 1, 0, 0) } != 0 {
        puts("ERROR: PTRACE_ATTACH failed\n");
        return;
    }
    if !wait_tracing_stop() {
        puts("ERROR: PID 1 did not enter tracing stop\n");
        unsafe { ptrace(PTRACE_DETACH, 1, 0, 0); }
        return;
    }
    let Some(execve) = find_execve(base, size) else {
        puts("ERROR: execve stub not found\n");
        unsafe { ptrace(PTRACE_DETACH, 1, 0, 0); }
        return;
    };
    puts("execve stub at "); put_hex(execve);
    puts(" environ="); put_hex(env_len as u32);
    puts("\nOK: 2nd-init viable; dry-run only, PID 1 detached unchanged\n");
    unsafe { ptrace(PTRACE_DETACH, 1, 0, 0); }
}

#[no_mangle]
pub extern "C" fn memcmp(a: *const u8, b: *const u8, n: usize) -> i32 {
    for i in 0..n {
        let x = unsafe { *a.add(i) };
        let y = unsafe { *b.add(i) };
        if x != y { return x as i32 - y as i32; }
    }
    0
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
    unsafe { syscall1(SYS_EXIT, 1); }
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    main();
    unsafe { syscall1(SYS_EXIT, 0); }
    loop {}
}
