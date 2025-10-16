
mod lib;
fn main() {
    let message = lib::ReadFile("src/transactions.txt".to_string());
    let parts = message.split("==================");
    let mut count = 0;
    for part in parts {
        count += 1;
        lib::WriteFile(format!("files/part-{}.txt",count), part.to_string());
    }
    println!("{}", message);
}
