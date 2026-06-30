mod utilities;
mod data;

use std::io;
use std::io::Write;

fn main() {
    println!("Welcome to the ATSAC autosked tool.");

    let nb_fss = loop {
        print!("Enter how many FSS on the schedule excluding the Team Supervisor: ");
        io::stdout().flush().unwrap();

        let value = utilities::read_int_u8();

        if (5..=16).contains(&value) {
            break value;
        }

        println!("The number of FSS must be between 5 and 16.");
    };

    let nb_weeks: u8 = utilities::get_nb_weeks(nb_fss);
    println!("The schedule will be built over {} weeks.", nb_weeks);

    let works_nights = loop {
        print!("Do you work nights? (1: YES / 0: NO): ");
        io::stdout().flush().unwrap();

        match utilities::read_int_u8() {
            1 => break true,
            0 => break false,
            _ => println!("The answer must be 1 or 0"),
        }
    };

    let possible_shift_lengths = utilities::get_possible_lengths(nb_weeks);
    print!("The possible shift lengths are: ");
    for shift_length in possible_shift_lengths{
        let hours = shift_length.floor() as u32;
        let minutes = ((shift_length - hours as f64) * 60.0).floor() as u32;
        print!("{:.3} ({}h{:02}m) ", shift_length, hours, minutes);
    }
}

