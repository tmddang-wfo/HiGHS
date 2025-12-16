#![allow(non_snake_case)]

#[derive(Debug)]
pub struct Staff {
    pub id: usize,
    pub agency: usize,
    pub group: usize,
}

#[derive(Debug)]
pub struct Day {
    pub order: usize,
    pub id: usize,
    pub day_type: usize,
    pub morning_cov: usize,
    pub afternoon_cov: usize,
}

#[derive(Debug)]
pub struct Shift {
    pub id: usize,
    pub shift_type : usize,
    pub shift_duration: usize,
}

#[derive(Clone, Debug)]
pub struct Solution {
    pub staffs_schedule: Vec<Vec<usize>>,
    pub dummy_assignment: Vec<Vec<usize>>,
    pub actual_wh: Vec<usize>,
    pub obj_value: i32
}

#[derive(Debug)]
pub struct Dummy {
    pub id: usize,
    pub agency: usize,
}