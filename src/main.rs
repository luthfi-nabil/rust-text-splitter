
mod lib;
use std::env;
fn main() {
    let args: Vec<String> = env::args().collect();
    let message = lib::ReadFile(args[0].to_string());
    let parts = message.split("==================");
    let mut count = 0;
    for part in parts {
        count += 1;
        lib::WriteFile(format!("files/part-{}.txt",count), part.to_string());
    }
    println!("{}", message);
}
