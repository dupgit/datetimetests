use chrono::NaiveDateTime;
use colored::Colorize;
use jiff::civil::DateTime;
use std::fmt::Display;
use tracing::{debug, trace};

const ABBRV_TZ: [&str; 202] = [
    "ABT",
    "ACDT",
    "ACST",
    "ACT",
    "ACWST",
    "ADT",
    "AEDT",
    "AEST",
    "AET (AEST/AEDT)",
    "AFT",
    "AKDT",
    "AKST",
    "ALMT",
    "AMST",
    "AMT",
    "ANAT",
    "AQTT",
    "ART",
    "AST",
    "AWST",
    "AZOST",
    "AZOT",
    "AZT",
    "BNT",
    "BIOT",
    "BIT",
    "BOT",
    "BRST",
    "BRT",
    "BST",
    "BTT",
    "CAT",
    "CCT",
    "CDT",
    "CDT",
    "CEST",
    "CET",
    "CHADT",
    "CHAST",
    "CHOT",
    "CHOST",
    "CHST",
    "CHUT",
    "CIST",
    "CKT",
    "CLST",
    "CLT",
    "COST",
    "COT",
    "CST",
    "CT (CST/CDT)",
    "CVT",
    "CWST",
    "CXT",
    "DAVT",
    "DDUT",
    "DFT",
    "EASST",
    "EAST",
    "EAT",
    "ECT",
    "EDT",
    "EEST",
    "EET",
    "EGST",
    "EGT",
    "EST",
    "ET (EST/EDT)",
    "FET",
    "FJT",
    "FKST",
    "FKT",
    "FNT",
    "GALT",
    "GAMT",
    "GET",
    "GFT",
    "GILT",
    "GIT",
    "GMT",
    "GST",
    "GYT",
    "HDT",
    "HAEC",
    "HST",
    "HKT",
    "HMT",
    "HOVST",
    "HOVT",
    "ICT",
    "IDLW",
    "IDT",
    "IOT",
    "IRDT",
    "IRKT",
    "IRST",
    "IST",
    "JST",
    "KALT",
    "KGT",
    "KOST",
    "KRAT",
    "KST",
    "LHST",
    "LHST",
    "LINT",
    "MAGT",
    "MART",
    "MAWT",
    "MDT",
    "MET",
    "MEST",
    "MHT",
    "MIST",
    "MIT",
    "MMT",
    "MSK",
    "MST",
    "MT (MST/MDT)",
    "MUT",
    "MVT",
    "MYT",
    "NCT",
    "NDT",
    "NFT",
    "NOVT",
    "NPT",
    "NST",
    "NT",
    "NUT",
    "NZDT",
    "NZDST[11]",
    "NZST",
    "OMST",
    "ORAT",
    "PCT",
    "PCT",
    "PDT",
    "PET",
    "PETT",
    "PGT",
    "PHOT",
    "PHT",
    "PHST",
    "PKT",
    "PMDT",
    "PMST",
    "PONT",
    "PST",
    "PT (PST/PDT)",
    "PWT",
    "PYST",
    "PYT",
    "RET",
    "ROTT",
    "SAKT",
    "SAMT",
    "SAST",
    "SBT",
    "SCT",
    "SDT",
    "SGT",
    "SLST",
    "SRET",
    "SRT",
    "SST",
    "SYOT",
    "TAHT",
    "THA",
    "TFT",
    "TJT",
    "TKT",
    "TLT",
    "TMT",
    "TRT",
    "TOT",
    "TST",
    "TVT",
    "ULAST",
    "ULAT",
    "UTC",
    "UYST",
    "UYT",
    "UZT",
    "VET",
    "VLAT",
    "VOLT",
    "VOST",
    "VUT",
    "WAKT",
    "WAST",
    "WAT",
    "WEST",
    "WET",
    "WIB",
    "WIT",
    "WITA",
    "WGST",
    "WGT",
    "WST",
    "YAKT",
    "YEKT",
];

// Format to try to parse dates
const PARSE_FORMATS: [&str; 14] = [
    "%Y-%m-%d %H:%M",           // 2023-12-03 17:33 or  2025-10-20 16:17 CEST
    "%d-%b-%Y %H:%M",           // 05-Apr-2024 11:59
    "%Y-%b-%d %H:%M",           // 2021-May-25 20:15
    "%Y-%m-%d %H:%M:%S",        // 2023-12-03 17:33:19 or 2025-09-06 18:15:23 CST
    "%d-%b-%Y %H:%M:%S",        // 05-Apr-2024 11:59:30
    "%Y-%b-%d %H:%M:%S",        // 2021-May-25 20:15:46
    "%Y/%m/%d %H:%M:%S",        // 2025/10/21 21:53:58
    "%m/%d/%Y %I:%M:%S %p %:z", // 05/31/2025 01:54:45 PM +00:00 (for jiff)
    "%m/%d/%Y %r %:z",          // 05/31/2025 01:54:45 PM +00:00 (chrono's old way)
    "%Y-%m-%dT%H:%MZ",          // 2025-10-20T14:17Z
    "%d-%m-%Y | %H:%M",         // 20-10-2025 | 13:52
    "%B %d, %Y %H:%M",          // October 21, 2025 20:53
    "%d %b %Y %H:%M:%S %z",     // 06 Sep 2025 10:15:23 +0000
    "%d-%m-%Y %H:%M",           // 21-10-2025 14:19
];

fn trailing_abbrv_tz(date: &str) -> Option<&&str> {
    let last = date.split_whitespace().last()?;

    ABBRV_TZ
        .iter()
        .find(|&abbrv| last.eq_ignore_ascii_case(abbrv))
}

fn remove_trailing_abbrv_tz(date: &str) -> &str {
    let Some(tz) = trailing_abbrv_tz(date) else {
        return date;
    };

    // removes trailing whitespaces and the time zone as a suffix
    // then removes remaining trailing whitespaces
    date.trim_end().strip_suffix(tz).unwrap_or(date).trim_end()
}

/// Note : crate time does not support strftime parsing options
fn try_parse_date<P, T, E>(date: &str, parsing: P) -> Option<T>
where
    E: Display,
    P: Fn(&str, &str) -> Result<T, E>, // (input, format) as in NaiveDateTime::parse_from_str()
{
    if date.len() > 3 && date.contains(':') {
        let no_tz_date = remove_trailing_abbrv_tz(date);
        for pf in PARSE_FORMATS {
            match parsing(&no_tz_date, pf) {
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
