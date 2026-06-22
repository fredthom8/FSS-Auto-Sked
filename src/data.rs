struct Shift{
    shift_name: String,
    start_time: u16,
    end_time: u16,
    shift_length: f32,
}

struct Sequence{
    shift_type: ShiftType,
    seq_length: u8,
    leading_off: u8,
    trailing_off: u8,
}

struct Schedule{
    station_name: String,
    nb_fss: u8,
    nb_weeks: u8,
    shift_length: ShiftLength,
}

pub enum ShiftType{
    Day,
    Night
}

pub enum ShiftLength {
    SevenThirty,
    NineTwentyTwo,
    TenFortyTwo,
    Twelve,
}

impl ShiftLength {
    fn name(&self) -> &'static str {
        match self {
            ShiftLength::SevenThirty => "Seven hours thirty minutes",
            ShiftLength::NineTwentyTwo => "Nine hours twenty two minutes",
            ShiftLength::TenFortyTwo => "Ten hours forty two minutes",
            ShiftLength::Twelve => "Twelve hours",
        }
    }

    fn hours(&self) -> f32 {
        match self {
            ShiftLength::SevenThirty => 7.5,
            ShiftLength::NineTwentyTwo => 9.375,
            ShiftLength::TenFortyTwo => 10.71,
            ShiftLength::Twelve => 12.0,
        }
    }
}
