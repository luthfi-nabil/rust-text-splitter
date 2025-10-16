use std::fs;
use std::error::Error;
use std::fs::File;
use std::io::prelude::*;
pub fn ReadFile(filename: String) -> String{
    let message: String = fs::read_to_string(filename).expect("Error reading file");
    message
}

pub fn WriteFile(location: String, text: String){
    let mut file = File::create(location).expect("Could not create file");
    file.write_all(text.as_bytes()).expect("Could not write to file");
}