// main.rs
// Date: Sat Dec 26 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning RefCell smart pointer
// Goal: ...
// Dependency: ...

// Kernel Version: 7.3.11-300.fc45.x86_64

// rustc 1.103.0-nightly (6f5af70d5 2026-12-25)
// binary: rustc
// commit-hash: 6f5af70d544a37fcfaffeca6e18b7dd13ba9deaf
// commit-date: 2026-12-25
// host: x86_64-unknown-linux-gnu
// release: 1.103.0-nightly
// LLVM version: 23.1.8

// cargo 1.103.0-nightly (09f5d233d 2026-12-22)
// release: 1.103.0-nightly
// commit-hash: 09f5d233d6a3eca7f7eeae6b6d637bf81bc3c00d
// commit-date: 2026-12-22
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

use std::cell::{Ref, RefCell, RefMut};

fn main() {
    println!("\n");

    let message = RefCell::new(String::from("Rust is a fantastic language ..."));
    println!("content of message is: {}", message.borrow());
    println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");

    {
        let msg_brw_one: Ref<'_, String> = message.borrow();
        let msg_brw_two: Ref<'_, String> = message.borrow();
        let msg_brw_three: Ref<'_, String> = message.borrow();

        println!("content of msg_brw_one is: {msg_brw_one}");
        println!("content of msg_brw_two is: {msg_brw_two}");
        println!("content of msg_brw_three is: {msg_brw_three}");
        println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");
    }

    (*message.borrow_mut()).push_str(" off course and Zig");
    println!("content of message is: {}", message.borrow());
    println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");

    println!("\nThe End ...\n");
}
