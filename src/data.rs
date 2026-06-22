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
    pub shift_length: ShiftLength,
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
    pub fn name(&self) -> &'static str {
        match self {
            ShiftLength::SevenThirty => "Seven hours thirty minutes",
            ShiftLength::NineTwentyTwo => "Nine hours twenty two minutes",
            ShiftLength::TenFortyTwo => "Ten hours forty two minutes",
            ShiftLength::Twelve => "Twelve hours",
        }
    }

    pub fn hours(&self) -> f32 {
        match self {
            ShiftLength::SevenThirty => 7.5,
            ShiftLength::NineTwentyTwo => 9.375,
            ShiftLength::TenFortyTwo => 10.71,
            ShiftLength::Twelve => 12.0,
        }
    }

    pub fn all() -> Vec<ShiftLength> {
        vec![
            ShiftLength::SevenThirty,
            ShiftLength::NineTwentyTwo,
            ShiftLength::TenFortyTwo,
            ShiftLength::Twelve,
        ]
    }


}
