// main.rs
// Date: Mon Dec 14 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Box Smart Pointer
// Goal: ...
// Dependency: ...

// Kernel Version: 7.3.7-300.fc45.x86_64

// rustc 1.102.0-nightly (a27f10be2 2026-12-13)
// binary: rustc
// commit-hash: a27f10be2667d9e20097e243fd5e9c25c6b5c7fe
// commit-date: 2026-12-13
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

fn main() {
    println!("\n");

    let number_one = Box::new(139);
    let number_two = Box::new(793);

    let result_one = *number_one - *number_two;
    println!("value of result_one is: {result_one}");

    let result_two = Box::new(*number_one + *number_two);
    println!("value of result_two is: {}", *result_two);

    println!("\nThe End ...\n");
}
