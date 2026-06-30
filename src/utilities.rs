use std::io;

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

pub fn get_possible_lengths(nb_weeks: u8) -> Vec<f64> {
    let total_hours= nb_weeks as f64 * 37.5;
    let mut possible_shift_lengths = Vec::new();
    //possible_shift_lengths.push(9.375);
    let min_shifts = (total_hours / 8.0).floor() as u8;
    let max_shifts= (total_hours/12.0).ceil() as u8;
    let mid_shifts = ((min_shifts + max_shifts) as f64 / 2.0).floor() as u8;
    possible_shift_lengths = vec![total_hours/(max_shifts as f64), total_hours/(mid_shifts as f64), total_hours/(min_shifts as f64), 9.375];
    possible_shift_lengths.sort_by(|a, b| a.total_cmp(b));
    possible_shift_lengths

}
