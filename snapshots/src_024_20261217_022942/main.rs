// main.rs
// Date: Thu Dec 17 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Box Smart Pointer
// Goal: implementing Drop trait
// Dependency: src/lib.rs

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

use rust_box_smart_pointer::MessageHolder;
use rust_box_smart_pointer::separator;

fn main() {
    println!("\n");

    let msg_one = MessageHolder::new_from("Zed is a fantastic editor for programming ...");
    
    let mut msg_two = MessageHolder::new();
    msg_two.set_data(String::from("An apple a day keeps the doctor away ..."));

    println!("msg_one is: {msg_one:?}");
    separator();
    println!("msg_two is: {msg_two:?}");

    println!("\nThe End ...\n");
}
