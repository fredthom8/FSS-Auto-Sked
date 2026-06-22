struct Shift{
    shift_name: String,
    start_time: u16,
    end_time: u16,
    shift_length:
}

struct Sequence{
    shift_type: Shift,
    seq_length: u8,
    leading_off: u8,
    trailing_off: u8,
}

struct Schedule{

}

const SHIFT_TYPES: (f64, f64, f64, f64) = (7.5, 9.375, 10.71, 12.0);