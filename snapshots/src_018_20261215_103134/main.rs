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

fn main() {
    println!("\n");

    let message_one = Message::Quit;
    let message_two = Message::Move { x: 397, y: 791 };
    let message_three = Message::Write(String::from("I am a Rust Developer ..."));
    let message_four = Message::ChangeColor(91, 79, 37);

    match message_one {
        Message::Quit => println!("value of Quit is: {message_one:?}"),
        Message::Write(..) => println!("value of Write is: {message_one:?}"),
        Message::Move { .. } => println!("value of Move is: {message_one:?}"),
        Message::ChangeColor(..) => println!("value of ChangeColor is: {message_one:?}"),
    }

    println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");

    match message_two {
        Message::Quit => println!("value of Quit is: {message_two:?}"),
        Message::Write(..) => println!("value of Write is: {message_two:?}"),
        Message::Move { .. } => println!("value of Move is: {message_two:?}"),
        Message::ChangeColor(..) => println!("value of ChangeColor is: {message_two:?}"),
    }

    println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");

    match message_three {
        Message::Quit => println!("value of Quit is: {message_three:?}"),
        Message::Write(..) => println!("value of Write is: {message_three:?}"),
        Message::Move { .. } => println!("value of Move is: {message_three:?}"),
        Message::ChangeColor(..) => println!("value of ChangeColor is: {message_three:?}"),
    }

    println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");

    match message_four {
        Message::Quit => println!("value of Quit is: {message_four:?}"),
        Message::Write(..) => println!("value of Write is: {message_four:?}"),
        Message::Move { .. } => println!("value of Move is: {message_four:?}"),
        Message::ChangeColor(..) => println!("value of ChangeColor is: {message_four:?}"),
    }

    println!("\nThe End ...\n");
}

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}
