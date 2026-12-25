mod cli;

use std::ops::Add;

use cli::Command;

fn main() {
    // let todo = match Todo::new() {
    //     Ok(t) => t,
    //     Err(e) => {
    //         eprint!("Error while initializing: {}", e);
    //         process::exit(1);
    //     }
    // };

    let command = match cli::run() {
        Ok(c) => c,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    };

    match command {
        Command::Add(task) => println!("{task}"),
        _ => println!("placeholder"),
    }
}
