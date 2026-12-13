This is a reproducer to show that some `strptime()` format strings
from [`jiff::DateTime`](https://docs.rs/jiff/latest/jiff/civil/struct.DateTime.html#method.strptime)
does not produce the same result as `parse_from_str()` from [`chrono::NaiveDateTime`](https://docs.rs/chrono/latest/chrono/naive/struct.NaiveDateTime.html#method.parse_from_str).
The formats tested here were found in the wild and are implemented in the unit tests of `entry.rs` of [httpdirectory](https://github.com/dupgit/httpdirectory/blob/master/src/entry.rs#L536). An [issue has been opened and closed in jiff](https://github.com/BurntSushi/jiff/issues/790) as this is not considered as a bug in jiff but rather in chrono (which is by now unmaintained).

## `'%Y-%m-%d %H:%M:%S %Z'` fails to parse `2025-09-06 18:15:23 CST`
Fails with the error: `strptime parsing failed: parsing time zone abbreviation is not allowed`


## `'%Y-%m-%d %H:%M %Z'` fails to parse `2025-10-20 16:17 CEST`
Fails with the error: `strptime parsing failed: parsing time zone abbreviation is not allowed`


## `'%m/%d/%Y %r %:z'` fails to parse `05/31/2025 01:54:45 PM +00:00` 
Fails with the error: `strptime parsing failed: parsing locale 12-hour clock time is not allowed `.

The format `'%m/%d/%Y %r %:z'` can be replaced with `'%m/%d/%Y %I:%M:%S %p %:z'`
which is understood by both jiff and chrono

## Proposed solution 

Removing all abbreviated time zones from the string to be parsed is one
way to parse the string with `strptime()`.
