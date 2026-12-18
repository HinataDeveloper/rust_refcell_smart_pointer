// main.rs
// Date: Fri Dec 18 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning RefCell smart pointer
// Goal: Using RefCell and take() method
// Dependency: ...

// Kernel Version: 7.3.7-300.fc45.x86_64

// rustc 1.102.0-nightly (781473635 2026-12-17)
// binary: rustc
// commit-hash: 78147363537551730187a46a130ed2bc2b08a8bd
// commit-date: 2026-12-17
// host: x86_64-unknown-linux-gnu
// release: 1.102.0-nightly
// LLVM version: 23.1.8

// cargo 1.102.0-nightly (7eba9fe95 2026-12-11)
// release: 1.102.0-nightly
// commit-hash: 7eba9fe95aa9abbde5f1b15cdb27cc7e7e8d6e4e
// commit-date: 2026-12-11
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

use std::cell::RefCell;

fn main() {
    println!("\n");

    let val_one = RefCell::new(110);
    let val_two = RefCell::new(997);

    let result = val_one.take() + val_two.take();
    println!("value of result is: {result}");

    println!("\nThe End ...\n");
}
