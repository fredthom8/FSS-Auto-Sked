pub struct Shift{
    shift_name: String,
    start_time: u16,
    end_time: u16,
}

pub struct Sequence{
    shift_type: ShiftType,
    seq_length: u8,
    leading_off: u8,
    trailing_off: u8,
}

pub struct Schedule{
    pub station_name: String,
    pub nb_fss: u8,
    pub nb_weeks: u8,
    pub shift_length: f32
}

pub enum ShiftType{
    Day,
    Night
}