mod utilities;
mod data_types;

use std::io;
use std::io::Write;

fn main() {
    println!("Welcome to the ATSAC autosked tool.");

    let mut nb_fss_temp: u8;
    loop {
        print!("Enter how many FSS on the schedule excluding the Team Supervisor: ");
        io::stdout().flush().unwrap();
        nb_fss_temp = utilities::read_int_i8();
        if nb_fss_temp < 5 || nb_fss_temp > 16
        {
            println!("The number of FSS must be between 5 and 16.");
            continue;
        }
        break;
    }

    let nb_fss :u8 = nb_fss_temp;
    let nb_weeks: u8 = utilities::get_nb_weeks(nb_fss);

    println!("The schedule will be built over {} weeks.", nb_weeks);
}

