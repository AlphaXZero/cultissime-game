const DAYS_PER_YEAR: i32 = 365;
const AGE: i32 = 25;
fn main() {
    let age_in_days = DAYS_PER_YEAR * AGE;
    let age_in_weeks = (DAYS_PER_YEAR as f64 / 7.0) * AGE as f64;
    let age_in_days_after_bd = DAYS_PER_YEAR * (AGE + 1);
    println!(
        "age in days is {age_in_days}\n\
        age in weeks is {age_in_weeks}\n\
        age in days after birthday is {age_in_days_after_bd}"
    )
}
