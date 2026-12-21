// lib.rs
// Date: Tue Dec 22 2026
// Educational and Practice Rust Programming Language Code

// Dependency: ...

// Kernel Version: 7.3.7-300.fc45.x86_64

// rustc 1.103.0-nightly (47a8f579a 2026-12-20)
// binary: rustc
// commit-hash: 47a8f579a69d8698076118bb70e11452ce91d6b3
// commit-date: 2026-12-20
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

use rand::random_range;

// define a trait
pub trait Guess {
    fn check_number(&self, slc_num: u64, usr_num: u64) -> String;
}

#[derive(Debug)]
pub struct TheGame<'a, T> {
    guess: &'a T,
    selected_number: u64,
}

impl<'a, T: Guess> TheGame<'a, T> {
    #[must_use]
    pub fn new(guess: &'a T) -> Self {
        Self {
            guess,
            selected_number: random_range(0..=100),
        }
    }

    #[must_use]
    pub fn user_number(&self, usr_num: u64) -> String {
        let slc_num = self.selected_number;
        self.guess.check_number(slc_num, usr_num)
    }

    #[must_use]
    pub const fn selected_number(&self) -> u64 {
        self.selected_number
    }
}

