// main.rs
// Date: Tue Dec 15 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Box Smart Pointer
// Goal: ...
// Dependency: ...

// Kernel Version: 7.3.7-300.fc45.x86_64

// rustc 1.102.0-nightly (995a63205 2026-12-14)
// binary: rustc
// commit-hash: 995a63205eff9820d50bcdd66137a222c8f67cc2
// commit-date: 2026-12-14
// host: x86_64-unknown-linux-gnu
// release: 1.102.0-nightly
// LLVM version: 23.1.7

// cargo 1.102.0-nightly (7eba9fe95 2026-12-11)
// release: 1.102.0-nightly
// commit-hash: 7eba9fe95aa9abbde5f1b15cdb27cc7e7e8d6e4e
// commit-date: 2026-12-11
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

use std::ops::Deref;

fn main() {
    println!("\n");

    let mb_one = MyBox::new(791);
    let mb_two = MyBox::new(197);

    println!("value of mb is: {}", *mb_one);
    println!("value of mb is: {}", *mb_two);

    let result = *mb_one + *mb_two;
    println!("value of result is: {result}");

    println!("\nThe End ...\n");
}

struct MyBox<T>(T);

impl<T> MyBox<T> {
    #[must_use]
    const fn new(value: T) -> Self {
        Self(value)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
