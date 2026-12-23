### Rivet's words for numbers, sizes and dates, shared by every app (crates/rivet-i18n).
### English is the source. Each language writes its own order and abbreviations; the
### separators in numbers (1,234.5 or 1.234,5) are set in fmt.rs, not here.

## Sizes of files, in powers of 1000 as file managers show them.

# A size under 1000 bytes. $count is the number of bytes.
size-bytes = { $count ->
    [one] { $count } byte
   *[other] { $count } bytes
}
# Kilobytes, with one decimal already written the language's way ("1.5" or "1,5").
size-kb = { $n } kB
# Megabytes.
size-mb = { $n } MB
# Gigabytes.
size-gb = { $n } GB
# Terabytes.
size-tb = { $n } TB
# Petabytes.
size-pb = { $n } PB

## Dates and times. Every part arrives already written as digits; reorder them and add the
## language's own punctuation.

# The time of day: "2:05 PM" in American English (en_US), "14:05" in other English and with no
# locale. $us is 1 for American English. $hour12 is 1 to 12 and $pm is 1 after noon; $hour is
# 00 to 23 for a 24-hour clock; $minute has two digits.
time = { $us ->
    [1] { $hour12 }:{ $minute } { $pm ->
        [1] PM
       *[0] AM
    }
   *[0] { $hour }:{ $minute }
}
# A day of this week and its time, for something changed in the last few days: "Mon 2:05 PM".
weekday-time = { $weekday } { $time }
# A date in a list of files, kept short: "Mar 5, 2026" in American English ($us is 1), "5 Mar
# 2026" otherwise. $month is from month-short.
date = { $us ->
    [1] { $month } { $day }, { $year }
   *[0] { $day } { $month } { $year }
}
# A date written out in full: "Thursday, March 5, 2026" in American English ($us is 1),
# "Thursday, 5 March 2026" otherwise. $weekday is from weekday-long and $month from month-long.
date-long = { $us ->
    [1] { $weekday }, { $month } { $day }, { $year }
   *[0] { $weekday }, { $day } { $month } { $year }
}
# A full date and its time: "Thursday, March 5, 2026, 2:05 PM" or "Thursday, 5 March 2026, 14:05".
date-time = { $date }, { $time }

# The days of the week, short, as in a list of files. $day is 1 for Monday to 7 for Sunday.
weekday-short = { $day ->
    [1] Mon
    [2] Tue
    [3] Wed
    [4] Thu
    [5] Fri
    [6] Sat
   *[7] Sun
}
# The days of the week, in full. $day is 1 for Monday to 7 for Sunday.
weekday-long = { $day ->
    [1] Monday
    [2] Tuesday
    [3] Wednesday
    [4] Thursday
    [5] Friday
    [6] Saturday
   *[7] Sunday
}
# The months, short, as in "Mar 5, 2026" or "5 Mar 2026". $month is 1 for January to 12 for December.
month-short = { $month ->
    [1] Jan
    [2] Feb
    [3] Mar
    [4] Apr
    [5] May
    [6] Jun
    [7] Jul
    [8] Aug
    [9] Sep
    [10] Oct
    [11] Nov
   *[12] Dec
}
# The months, in full, as in "March 5, 2026" or "5 March 2026".
month-long = { $month ->
    [1] January
    [2] February
    [3] March
    [4] April
    [5] May
    [6] June
    [7] July
    [8] August
    [9] September
    [10] October
    [11] November
   *[12] December
}
