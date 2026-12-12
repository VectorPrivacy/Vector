### The date range picker: a calendar for choosing one day or a span of days.

daterange-today = Today
daterange-yesterday = Yesterday
daterange-last-7 = Last 7 days
daterange-last-30 = Last 30 days
daterange-this-month = This month
daterange-last-month = Last month
daterange-this-year = This year
daterange-any = Any time
daterange-prev = Previous month
daterange-next = Next month
daterange-pick-start = Pick a day, or the first of a span
daterange-pick-end = Now pick the last day
# A calendar's heading. $month is the month's name, $year its year.
daterange-month = { $month } { $year }
# A span of days. $from and $to are dates, already written out.
daterange-span = { $from } – { $to }
# Under the calendar while a day is pointed at. $date is that day, written out; $count is how
# many messages were sent on it.
daterange-day-hover = { $date }: { $count ->
    [one] { $count } message
   *[other] { $count } messages
}
