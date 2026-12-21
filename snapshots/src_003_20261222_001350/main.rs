// main.rs
// Date: Tue Dec 22 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning RefCell smart pointer
// Goal: ...
// Dependency: ...

// Kernel Version: 7.3.7-300.fc45.x86_64

// rustc 1.103.0-nightly (47a8f579a 2026-12-20)
// binary: rustc
// commit-hash: 47a8f579a69d8698076118bb70e11452ce91d6b3
// commit-date: 2026-12-20
// host: x86_64-unknown-linux-gnu
// release: 1.103.0-nightly
// LLVM version: 23.1.8
//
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
use rust_refcell_smart_pointer::Guess;
use rust_refcell_smart_pointer::TheGame;

fn main() {
    println!("\n");

    let chk_num = CheckNumber {};

    let my_game = TheGame::new(&chk_num);

    for item in 1..=15 {
        let result = my_game.user_number(random_range(0..=100));
        println!("{item:2} -> {result}");
        if result.contains("true") {
            break;
        }
    }
    println!("\n -> Selected number is: {}", my_game.selected_number());

    println!("\nThe End ...\n");
}

struct CheckNumber;

impl Guess for CheckNumber {
    fn check_number(&self, slc_num: u64, usr_num: u64) -> String {
        match usr_num.cmp(&slc_num) {
            std::cmp::Ordering::Equal => format!("Your number is true '{usr_num:3}' ..."),
            std::cmp::Ordering::Less => {
                format!("Your number '{usr_num:3}' is less than selected number ...")
            }
            std::cmp::Ordering::Greater => {
                format!("Your number '{usr_num:3}' is greater than select number ...")
            }
        }
    }
}
