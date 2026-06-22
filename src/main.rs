mod utilities;
mod data;

use std::io;
use std::io::Write;

fn main() {
    println!("Welcome to the ATSAC autosked tool.");

    let mut nb_fss_temp: u8;
    loop {
        print!("Enter how many FSS on the schedule excluding the Team Supervisor: ");
        io::stdout().flush().unwrap();
        nb_fss_temp = utilities::read_int_u8();
        if nb_fss_temp < 5 || nb_fss_temp > 16
        {
            println!("The number of FSS must be between 5 and 16.");
            continue;
        }
        break;
    }

    let sked = data::Schedule{
        station_name: String::new(),
        nb_fss: nb_fss_temp,
        nb_weeks: utilities::get_nb_weeks(nb_fss_temp),
        shift_length: utilities::get_shift_length(),
    };


    println!("The schedule will be built over {} weeks.", sked.nb_weeks);
}

