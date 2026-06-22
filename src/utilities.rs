use std::io;
use crate::data::ShiftLength;

pub fn read_int_u8() -> u8 {
    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input.");

        match input.trim().parse::<u8>() {
            Ok(n) => return n,
            Err(_) => println!("Please enter a valid integer.")
        }
    }
}

pub fn get_nb_weeks(nb_fss: u8) -> u8 {
    if nb_fss >= 8 {nb_fss}
    else {nb_fss * 2}
}

pub fn get_shift_length() -> ShiftLength {
    let possible_shift_length: Vec<ShiftLength> = Vec::new();
    for

    println!("The possible shift lengths are : {}", ShiftLength::Twelve.name());
    ShiftLength::Twelve
}
