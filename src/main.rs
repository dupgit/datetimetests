use chrono::NaiveDateTime;
use colored::Colorize;
use jiff::civil::DateTime;
use std::fmt::Display;
use tracing::{debug, trace};

// Format to try to parse dates
const PARSE_FORMATS: [&str; 16] = [
    "%Y-%m-%d %H:%M",           // 2023-12-03 17:33
    "%d-%b-%Y %H:%M",           // 05-Apr-2024 11:59
    "%Y-%b-%d %H:%M",           // 2021-May-25 20:15
    "%Y-%m-%d %H:%M:%S",        // 2023-12-03 17:33:19
    "%d-%b-%Y %H:%M:%S",        // 05-Apr-2024 11:59:30
    "%Y-%b-%d %H:%M:%S",        // 2021-May-25 20:15:46
    "%Y/%m/%d %H:%M:%S",        // 2025/10/21 21:53:58
    "%m/%d/%Y %I:%M:%S %p %:z", // 05/31/2025 01:54:45 PM +00:00 (for jiff)
    "%m/%d/%Y %r %:z",          // 05/31/2025 01:54:45 PM +00:00 (chrono's old way)
    "%Y-%m-%dT%H:%MZ",          // 2025-10-20T14:17Z
    "%d-%m-%Y | %H:%M",         // 20-10-2025 | 13:52
    "%Y-%m-%d %H:%M %Z",        // 2025-10-20 16:17 CEST
    "%Y-%m-%d %H:%M:%S %Z",     // 2025-09-06 18:15:23 CST
    "%B %d, %Y %H:%M",          // October 21, 2025 20:53
    "%d %b %Y %H:%M:%S %z",     // 06 Sep 2025 10:15:23 +0000
    "%d-%m-%Y %H:%M",           // 21-10-2025 14:19
];

/// Note : crate time does not support strftime parsing options
fn try_parse_date<P, T, E>(date: &str, parsing: P) -> Option<T>
where
    E: Display,
    P: Fn(&str, &str) -> Result<T, E>, // (input, format) as in NaiveDateTime::parse_from_str()
{
    if date.len() > 3 && date.contains(':') {
        for pf in PARSE_FORMATS {
            match parsing(date, pf) {
                Ok(d) => {
                    debug!("Successfully parsed date ({date}) with format '{pf}'");
                    return Some(d);
                }
                Err(e) => trace!("Error while parsing date ({date}) with format '{pf}': {e}"),
            }
        }
    }
    None
}

fn main() {
    tracing_subscriber::fmt::init();

    let dates = vec![
        "2023-12-03 17:33",
        "05-Apr-2024 11:59",
        "2021-May-25 20:15",
        "2023-12-03 17:33:19",
        "05-Apr-2024 11:59:30",
        "2021-May-25 20:15:46",
        "2025/10/21 21:53:58",
        "05/31/2025 01:54:45 PM +00:00",
        "2025-10-20T14:17Z",
        "20-10-2025 | 13:52",
        "2025-10-20 16:17 CEST",
        "2025-09-06 18:15:23 CST",
        "October 21, 2025 20:53",
        "06 Sep 2025 10:15:23 +0000",
        "21-10-2025 14:19",
    ];

    for input in dates {
        match try_parse_date(input, |d, f| DateTime::strptime(f, d)) {
            Some(date) => println!(
                "{} successfully parsed {input} into {date:?}",
                "jiff    :".green()
            ),
            None => eprintln!("{} did not parsed correctly {input}", "jiff    :".red()),
        }

        match try_parse_date(input, NaiveDateTime::parse_from_str) {
            Some(date) => println!(
                "{} successfully parsed {input} into {date:?}",
                "chrono :".green()
            ),
            None => eprintln!("{} did not parsed correctly {input}", "chrono :".red()),
        }
    }
}
