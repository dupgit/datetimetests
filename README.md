This is a reproducer to show that some `strptime()` format strings
from [`jiff::DateTime`](https://docs.rs/jiff/latest/jiff/civil/struct.DateTime.html#method.strptime)
does not produce the same result as `parse_from_str()` from [`chrono::NaiveDateTime`](https://docs.rs/chrono/latest/chrono/naive/struct.NaiveDateTime.html#method.parse_from_str).
In particular this shows that:

* `'%Y-%m-%d %H:%M:%S %Z'` fails to parse `2025-09-06 18:15:23 CST`
* `'%Y-%m-%d %H:%M %Z'` fails to parse `2025-10-20 16:17 CEST`
  with the error: 
  `strptime parsing failed: parsing time zone abbreviation is not allowed`

* `'%m/%d/%Y %r %:z'` fails to parse `05/31/2025 01:54:45 PM +00:00` 
  with the error: 
  `strptime parsing failed: parsing locale 12-hour clock time is not allowed `

The formats tested here were found in the wild and are implemented in
[httpdirectory](https://crates.io/crates/httpdirectory)
