mod structs;
mod utils;
mod highs_solver;

use structs::*;
use utils::*;

use calamine::{open_workbook, Data, Reader, Xlsx};
use umya_spreadsheet::{self, reader, writer};
use std::error::Error;
use crate::highs_solver::run_solver;

//Define function to read row data from excel file
fn extract_row(row: &[Data]) -> Vec<i32> {
    row.iter()
        .filter_map(|cell| match cell {
            Data::Int(i) => Some(*i as i32),
            Data::Float(f) => Some(*f as i32),
            _ => None,
        })
        .collect()
}

//Define function to read data in excel file
fn read_excel(path: &str) -> Result<(Vec<Vec<usize>>), Box<dyn Error>> {
    let mut workbook: Xlsx<_> = open_workbook(path)?;
    let sheet_name= "input_data";
    let range = workbook
        .worksheet_range(sheet_name)?;

    // Extract 4 rows at once using helper function
    let mut iter = range.rows();
    let idx_vec= extract_row(iter.next().unwrap_or(&[]));
    let type_vec= extract_row(iter.next().unwrap_or(&[]));
    let morning_vec= extract_row(iter.next().unwrap_or(&[]));
    let afternoon_vec= extract_row(iter.next().unwrap_or(&[]));

    // Construct days_info
    let mut days_info: Vec<Vec<usize>> = Vec::new();

    //Get one month data
    for k in 0..28 {
        days_info.push(vec![
            idx_vec[k] as usize,
            type_vec[k] as usize,
            morning_vec[k] as usize,
            afternoon_vec[k] as usize,
        ]);
    }
    Ok((days_info))
}

//Define function to export schedule to excel file
pub fn export_schedule(
    solution: &Solution,
    path: &str,
    week_idx: &usize,) -> Result<(), Box<dyn std::error::Error>> {
    //Open existing workbook
    let mut book = reader::xlsx::read(path)?;

    let format_sheet_name = format!("week_{}", week_idx);
    let sheet_name: &str = &format_sheet_name;

    //Get the target sheet (or create it)
    if book.get_sheet_by_name(sheet_name).is_none() {
        book.new_sheet(sheet_name);
    }
    let sheet = book.get_sheet_by_name_mut(sheet_name).unwrap();

    //Write data to excel file
    for (row_idx, row) in solution.staffs_schedule.iter().enumerate() {
        for (col_idx, value) in row.iter().enumerate() {

            let row_num = (row_idx + 1) as u32;  // Excel rows (1-based)
            let col_num = (col_idx + 1) as u32;  // Excel columns (1-based)

            sheet.get_cell_mut((col_num, row_num))   // <-- TUPLE
                .set_value_number(*value as f64);
        }
    }

    //Save back to the same file (overwrite)
    writer::xlsx::write(&book, path)?;

    println!("Export schedules to excel file!");
    Ok(())
}

//Define function to export algorithm result to excel file
pub fn export_alns_result(
    alns_result: &Vec<f64>,
    path: &str,
    week_idx: &usize,) -> Result<(), Box<dyn std::error::Error>> {
    // 1. Open existing workbook
    let mut book = reader::xlsx::read(path)?;

    let format_sheet_name = format!("week_{}", week_idx);
    let sheet_name: &str = &format_sheet_name;

    // 2. Get the target sheet (or create it)
    if book.get_sheet_by_name(sheet_name).is_none() {
        book.new_sheet(sheet_name);
    }
    let sheet = book.get_sheet_by_name_mut(sheet_name).unwrap();

    // 3. Write data
    for (row_idx, value) in alns_result.iter().enumerate() {
        let row_num = (row_idx + 1) as u32;
        let col_num = 1; // write all results in column A

        sheet
            .get_cell_mut((col_num, row_num))
            .set_value_number(*value);
    }

    // 4. Save back to the same file (overwrite)
    writer::xlsx::write(&book, path)?;

    println!("Export result to excel file!");
    Ok(())
}
fn main() {
    //Input data directory
    let import_path = "C:/Users/trinh/RustroverProjects/ExcelReader/monthly_data.xlsx";
    let monthly_data = read_excel(&import_path).unwrap();

    //Export result directory
    let schedule_export_path = "C:/Users/trinh/RustroverProjects/ANLS/schedule_result.xlsx";
    let result_export_path = "C:/Users/trinh/RustroverProjects/ANLS/alns_result.xlsx";

    //Create weekly data based on input monthly data
    let mut weeks: Vec<Vec<Day>> = Vec::new();
    let mut first_day: usize = 0;
    let mut last_day: usize = DAY_NUM;

    for w in 0..WEEK_NUM {
        let mut days_info: Vec<Vec<usize>> = Vec::new();
        for k in first_day..last_day {
            days_info.push(monthly_data[k].to_vec());
        }

        //Define days structure
        let days: Vec<Day> = (0..DAY_NUM).map(|i| Day{
            id: i,
            order: days_info[i][0],
            day_type: days_info[i][1],
            morning_cov: days_info[i][2],
            afternoon_cov: days_info[i][3],
        }).collect();

        weeks.push(days);

        first_day += DAY_NUM;
        last_day += DAY_NUM;
    }

    //Define staffs info
    let staffs_info: Vec<Vec<usize>> = vec![
        vec![0, 0, 1], //Staff 1, AG1, Fixed shifts
        vec![1, 0, 2], //Staff 2, AG1, Off on PH
        vec![2, 0, 2], //Staff 3, AG1, Off on PH
        vec![3, 0, 2], //Staff 4, AG1, Off on PH
        vec![4, 2, 0], //Staff 5, AG3, N/A
        vec![5, 2, 1], //Staff 6, AG3, Fixed shifts
        vec![6, 1, 0], //Staff 7, AG2, N/A
        vec![7, 1, 0], //Staff 8, AG2, N/A
        vec![8, 1, 2], //Staff 9, AG2, Off on PH
    ];

    //Define staffs struct
    let staffs: Vec<Staff> = (0..staffs_info.len()).map(|i| Staff{
        id: i,
        agency: staffs_info[i][1],
        group: staffs_info[i][2],
    }).collect();

    //Define dummy info
    let dummy_info: Vec<Vec<usize>> = vec![
        vec![0, 0], //Dummy 1, Agency 1
        vec![1, 1], //Dummy 2, Agency 2
        vec![2, 2], //Dummy 3, Agency 3
    ];

    //Define dummy struct
    let dummy: Vec<Dummy> = (0..3).map(|i| Dummy{
        id: i,
        agency: dummy_info[i][1],
    }).collect();

    //Define shift info
    let shifts_info: Vec<Vec<usize>> = vec![
        vec![0, 0, 8], //Morning shift M1
        vec![1, 0, 7], //Morning shift M2
        vec![2, 0, 4], //Morning shift M3
        vec![3, 1, 8], //Afternoon shift A1
        vec![4, 1, 7], //Afternoon shift A2
        vec![5, 2, 0], //Day off DO (other shift)
        vec![6, 2, 8], //Public holiday PH (other shift)

    ];

    //Define shifts struct
    let shifts: Vec<Shift> = (0..shifts_info.len()).map(|i| Shift{
        id: i,
        shift_type: shifts_info[i][1],
        shift_duration: shifts_info[i][2],
    }).collect();

    let days = &weeks[0];

    run_solver(&staffs, &dummy, &shifts, &days);

}