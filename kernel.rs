#![no_std]
#![no_main]
use core::arch::{asm, global_asm};
use core::panic::PanicInfo;
use core::ptr::write_volatile;

// QEMU's Multiboot loader enters 32-bit protected mode. Supply our own stack.
global_asm!(r#"
.section .multiboot,"a"
.balign 4
.long 0x1badb002
.long 0
.long 0xe4524ffe
.section .bss
.balign 16
stack_base:
.skip 16384
stack_top:
.section .text.boot,"ax"
.global _start
_start:
    cli
    cld
    lea esp, [stack_top]
    mov eax, cr0
    and eax, 0xfffffffb
    or eax, 2
    mov cr0, eax
    mov eax, cr4
    or eax, 0x600
    mov cr4, eax
    call kernel
1:  hlt
    jmp 1b
"#);

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop { unsafe { asm!("hlt"); } }
}

unsafe fn input(port: u16) -> u8 {
    let value: u8;
    asm!("in al, dx", in("dx") port, out("al") value, options(nomem, nostack));
    value
}

unsafe fn emit(pos: &mut usize, ch: u8) {
    let cell = (0xb8000 as *mut u16).add(*pos);
    write_volatile(cell, 0x0b00 | ch as u16);
    asm!("out dx, al", in("dx") 0xe9u16, in("al") ch, options(nomem, nostack));
    *pos = (*pos + 1) % 2000;
}

#[no_mangle]
pub unsafe extern "C" fn kernel() -> ! {
    let mut pos = 0;
    for &c in b"RUST READY > " {
        emit(&mut pos, c);
    }
    // PC/AT scan set 1. Skip key releases and unsupported scan codes.
    loop {
        if input(0x64) & 1 == 0 { continue; }
        let ch = match input(0x60) {
            n @ 0x10..=0x19 => b"qwertyuiop"[(n-0x10) as usize],
            n @ 0x1e..=0x26 => b"asdfghjkl"[(n-0x1e) as usize],
            n @ 0x2c..=0x32 => b"zxcvbnm"[(n-0x2c) as usize],
            0x39 => b' ',
            _ => continue,
        };
        emit(&mut pos, ch);
    }
}
