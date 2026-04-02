use chrono::{NaiveDate, Datelike, Duration as ChronoDuration, Months, Utc};

pub struct DateRangeGenerator {
    pub start_year: i32,
    pub end_year: i32,
}

impl DateRangeGenerator {
    pub fn new(start_year: i32, end_year: i32) -> Self {
        Self { start_year, end_year }
    }

    pub fn generate_monthly_ranges(&self) -> Vec<(String,String)> {
        let mut ranges = Vec::new();
        let mut current = NaiveDate::from_ymd_opt(self.start_year,1,1).unwrap();
        // let end_limit = NaiveDate::from_ymd_opt(self.end_year,12,31).unwrap();
        let end_limit = Utc::now().date_naive(); // current date
        while current <= end_limit {
            let year = current.year();
            let month = current.month();
            let start = NaiveDate::from_ymd_opt(year,month,1).unwrap();
            let next_month = if month==12 { NaiveDate::from_ymd_opt(year+1,1,1).unwrap() }
                             else { NaiveDate::from_ymd_opt(year,month+1,1).unwrap() };
            let end = next_month - ChronoDuration::days(1);
            ranges.push((start.format("%Y-%m-%d").to_string(), end.format("%Y-%m-%d").to_string()));
            current = next_month;
        }
        ranges
    }

    pub fn generate_three_months_ranges(&self) -> Vec<(String, String)> {
        let mut ranges = Vec::new();

        let mut current = NaiveDate::from_ymd_opt(self.start_year, 1, 1).unwrap();
        // let end_limit = NaiveDate::from_ymd_opt(self.end_year, 12, 31).unwrap();
        let end_limit = Utc::now().date_naive(); // current date

        while current <= end_limit {
            let start = current;
            // add 3 months
            let mut next = current.checked_add_months(Months::new(3)).unwrap();
            // end date = next month start - 1 day
            let mut end = next - ChronoDuration::days(1);
            // prevent exceeding final limit
            if end > end_limit {
                end = end_limit;
            }
            ranges.push((
                start.format("%Y-%m-%d").to_string(),
                end.format("%Y-%m-%d").to_string(),
            ));
            current = next;
        }
        ranges
    }

    pub fn generate_five_month_ranges(&self) -> Vec<(String, String)> {
        let mut ranges = Vec::new();

        let mut current = NaiveDate::from_ymd_opt(self.start_year, 1, 1).unwrap();
        // let end_limit = NaiveDate::from_ymd_opt(self.end_year, 12, 31).unwrap();
        let end_limit = Utc::now().date_naive(); // current date

        while current <= end_limit {
            let start = current;
            // add 5 months
            let mut next = current.checked_add_months(Months::new(5)).unwrap();
            // end date = next month start - 1 day
            let mut end = next - ChronoDuration::days(1);
            // prevent exceeding final limit
            if end > end_limit {
                end = end_limit;
            }
            ranges.push((
                start.format("%Y-%m-%d").to_string(),
                end.format("%Y-%m-%d").to_string(),
            ));
            current = next;
        }
        ranges
    }
}