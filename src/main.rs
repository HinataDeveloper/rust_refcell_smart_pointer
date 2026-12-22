// main.rs
// Date: Tue Dec 22 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning RefCell smart pointer
// Goal: ...
// Dependency: ...

// Kernel Version: 7.3.7-300.fc45.x86_64

// rustc 1.103.0-nightly (bd0fb336e 2026-12-21)
// binary: rustc
// commit-hash: bd0fb336e8ff18611c2743d68fd5ae792664e3d8
// commit-date: 2026-12-21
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

fn main() {
    println!("\n");

    let raphael = Person {
        id: 20003,
        first_name: String::from("Raphael"),
        last_name: String::from("Green"),
        age: 96,
    };

    println!("raphael id: {}", raphael.id);
    println!("raphael age: {}", raphael.age);

    println!("full name is: {}", raphael.full_name());

    println!("\nThe End ...\n");
}

struct Person {
    id: u64,
    first_name: String,
    last_name: String,
    age: u32,
}

trait PersonBehavior {
    fn first_name(&self) -> &str;
    fn last_name(&self) -> &str;
    fn full_name(&self) -> String {
        let name = self.first_name();
        let family = self.last_name();
        name.to_owned() + " " + family
    }
}

impl PersonBehavior for Person {
    fn first_name(&self) -> &str {
        &self.first_name
    }

    fn last_name(&self) -> &str {
        &self.last_name
    }
}
