// lib.rs
// Date: Wed Dec 23 2026
// Educational and Practice Rust Programming Language Code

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

pub trait Messenger {
    fn send(&self, msg: &str);
}

#[derive(Debug)]
pub struct LimitTracker<'a, T> {
    messenger: &'a T,
    value: usize,
    max: usize,
}

impl<'a, T: Messenger> LimitTracker<'a, T> {
    #[must_use]
    pub const fn new(messenger: &'a T, max: usize) -> Self {
        Self {
            messenger,
            value: 0,
            max,
        }
    }

    pub fn set_value(&mut self, value: usize) {
        self.value = value;

        match value {
            v if v > 0 && v <= 100 => {
                #[allow(clippy::cast_precision_loss)]
                let percentage_of_max = self.value as f64 / self.max as f64;
                match percentage_of_max {
                    p if p >= 1.0 => self.messenger.send("Error: You are over your quota ..."),
                    p if p >= 0.9 => self
                        .messenger
                        .send("Urgent Warning: You've used up over %90 of your quota ..."),
                    p if p >= 0.75 => self
                        .messenger
                        .send("Warning: You've used up over %75 of your quota ..."),
                    p if p < 0.75 => self
                        .messenger
                        .send("You've used up less than %75 of your quota ..."),
                    _ => self.messenger.send("Invalud value ..."),
                }
            }
            _ => self
                .messenger
                .send("This value has non of scense for me ..."),
        }
    }
}
