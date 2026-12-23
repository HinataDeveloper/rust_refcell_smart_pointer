// main.rs
// Date: Wed Dec 23 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning RefCell smart pointer
// Goal: ...
// Dependency: ...

// Kernel Version: 7.3.10-300.fc45.x86_64

// rustc 1.103.0-nightly (7e1da703d 2026-12-22)
// binary: rustc
// commit-hash: 7e1da703d5746375a7ec01669c778dc0e2246c35
// commit-date: 2026-12-22
// host: x86_64-unknown-linux-gnu
// release: 1.103.0-nightly
// LLVM version: 23.1.8

// cargo 1.103.0-nightly (27b02cce6 2026-12-18)
// release: 1.103.0-nightly
// commit-hash: 27b02cce6f8ff92dbf8656e555562a9f7af4c850
// commit-date: 2026-12-18
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

use std::cell::RefCell;

use rust_refcell_smart_pointer::LimitTracker;
use rust_refcell_smart_pointer::Messenger;

fn main() {
    println!("\n");
    let my_messenger = MyMessenger::new();
    let mut limit_tracker = LimitTracker::new(&my_messenger, 100);

    limit_tracker.set_value(100);

    let sm = my_messenger
        .sent_messange
        .borrow()
        .first()
        .map_or_else(String::new, std::borrow::ToOwned::to_owned);
    println!("sent message is: {sm}");

    println!("\nThe End ...\n");
}

struct MyMessenger {
    sent_messange: RefCell<Vec<String>>,
}

impl MyMessenger {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            sent_messange: RefCell::new(vec![]),
        }
    }
}

impl Messenger for MyMessenger {
    fn send(&self, msg: &str) {
        self.sent_messange.borrow_mut().push(String::from(msg));
    }
}
