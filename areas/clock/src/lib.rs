//! Days, times of day, time zones, calendars and holidays. What "now" is comes from the program around this one and is
//! written into the answer. The rules of zones carry their edition; for the future they are a forecast.
//!
//! Typical questions: 3 pm in New York in Berlin | days until christmas | when is easter 2030 | what time is it in tokyo
//! | meeting time for London and Sydney | 23 december 2026 in the hebrew calendar
//! Truth: Python `zoneinfo`, `datetime`, `calendar`; published tables of Easter and of the Hebrew and Islamic calendars
//! Traps: Hours that exist twice or never; zones of the future depend on governments, show the edition; "now" comes from
//! the door and is written into the record; 03/04/2026 has two readings
//! Later: Working hours, recurring events, historical calendars by country
#![forbid(unsafe_code)]
use quod_area::{Area, Entry};
mod day;

pub const AREA: Area = Area::new("clock", "Clock and calendar", &[
    Entry::value("DateObject", "a day, or a moment: DateObject[{2026, 12, 31}]").read(day::read_day).formed(day::is_day)
        .samples(&[("2026-12-31", "DateObject[{2026, 12, 31}]"), ("3 March 2027", "DateObject[{2027, 3, 3}]"), ("May 4, 1990", "DateObject[{1990, 5, 4}]")]),
    Entry::value("TimeObject", "a time of day: TimeObject[{15, 30, 0}]").read(day::read_time).formed(day::is_time)
        .samples(&[("3 pm", "TimeObject[{15, 0, 0}]"), ("8:45", "TimeObject[{8, 45, 0}]"), ("12:05 am", "TimeObject[{0, 5, 0}]")]),
    // ---------- points in time ----------
    Entry::planned("DateList[day: DateObject] -> List", "year, month, day, hour, minute, second"),
    Entry::planned("FromDateString[text: Text] -> DateObject", "a date from text; where it can be read in two ways, both are named"),
    Entry::planned("DateRange[from: DateObject, to: DateObject, step: Any = 1] -> List", "days at equal distances").ask(&["(dates|days) from {from} to {to}"]),
    Entry::planned("CurrentDate[what: Words = \"Now\"] -> Any", "today, this month, this hour").ask(&["(what is the|today's) date (today|)"]),
    Entry::planned("NextDate[what: Any, after: Any = 0] -> DateObject", "the next day of a kind").ask(&["next {what}", "when is the next {what}"]),
    Entry::planned("DateInterval[from: DateObject, to: DateObject] -> Any", "everything between two points in time"),
    Entry::planned("AbsoluteTime[day: DateObject] -> Number", "seconds since the beginning of 1900"),
    Entry::planned("UnixTime[day: DateObject] -> Integer", "seconds since the beginning of 1970, without leap seconds").ask(&["unix time (of|for) {day}", "{day} (as|in) unix time"]),
    Entry::planned("FromUnixTime[seconds: Integer] -> DateObject", "the point in time of a Unix time").ask(&["{seconds} unix time", "unix time {seconds}", "timestamp {seconds}"]),
    Entry::planned("ExcelDate[number: Number] -> DateObject", "the day that a spreadsheet means by a number").ask(&["excel date {number}"]),
    Entry::planned("JulianDate[day: DateObject] -> Number", "days since noon of the first of January 4713 before Christ").ask(&["julian (date|day) (of|for) {day}"]),
    Entry::planned("LeapSeconds[day: DateObject] -> Integer", "how many seconds clocks are behind atomic time").ask(&["leap seconds (at|on|in) {day}"]),
    Entry::planned("Now -> Any", "this moment, from the clock of the computer"),
    // ---------- distances ----------
    Entry::planned("WorkingDays[from: DateObject, to: DateObject, Country -> Text = \"\"] -> Integer", "days without weekends, and without holidays if a country is named").ask(&["working days between {from} and {to}"]),
    Entry::planned("AddWorkingDays[from: DateObject, n: Integer, Country -> Text = \"\"] -> Any", "so many working days later").ask(&["{n} working days (after|from) {from}"]),
    Entry::planned("AgeOn[born: DateObject, day: DateObject] -> Any", "years, months and days since a birth").ask(&["age (on|at) {day} if born {born}"]),
    Entry::planned("RoundBirthdays[born: DateObject] -> List", "days on which somebody is 10000 days or a billion seconds old").ask(&["when am I 10000 days old if born {born}"]),
    Entry::planned("SameWeekdayYears[day: DateObject] -> List", "years in which a date falls on the same day of the week").ask(&["when does {day} fall on the same weekday again"]),
    // ---------- time of day ----------
    Entry::planned("ClockAdd[time: TimeObject, by: Time] -> TimeObject", "a time of day some time later").ask(&["add {by} to {time}", "{time} plus {by}"]),
    Entry::planned("ClockDifference[from: TimeObject, to: TimeObject, Pause -> Any = 0] -> Time", "the time from one time of day to another").ask(&["(time|hours) between {from} and {to}", "how long is it from {from} to {to}"]),
    Entry::planned("DecimalHours[t: Any] -> Number", "hours and minutes as a decimal number").ask(&["{t} (in|as) decimal hours"]),
    Entry::planned("TwelveHourClock[time: TimeObject] -> Text", "with a.m. and p.m.").ask(&["{time} (in|on) (the|a|) 12 hour (clock|format)"]),
    Entry::planned("TwentyFourHourClock[time: TimeObject] -> Text", "from 0 to 24").ask(&["{time} (in|on) (the|a|) 24 hour (clock|format)"]),
    Entry::planned("WorkTime[entries: List] -> Time", "the sum of a list of beginnings and ends").ask(&["timesheet {entries}"]),
    Entry::planned("ClockHands[time: TimeObject] -> Angle", "the angle between the hands of a clock").ask(&["angle between (the|) (clock hands|hands of a clock) at {time}"]),
    // ---------- time zones ----------
    Entry::planned("LocalTime[place: Words, day: Any = 0] -> Any", "the time at a place").ask(&["(what time is it|time|what is the time|current time) in {place}"]),
    Entry::planned("TimeZoneConvert[time: TimeObject, from: Words, to: Words] -> TimeObject", "the same moment on the clocks of another place").ask(&["{time} (in|) {from} (in|to) {to} (time|)"]),
    Entry::planned("TimeZoneOf[place: Words] -> Any", "which time a place has, and when its clocks are changed").ask(&["time zone (of|in) {place}"]),
    Entry::planned("TimeZoneOffset[place: Words, day: Any = 0] -> Time", "how far its clocks are from universal time").ask(&["(utc offset|offset from utc) (of|in) {place}"]),
    Entry::planned("TimeDifference[a: Words, b: Words] -> Time", "how far apart the clocks of two places are").ask(&["time difference between {a} and {b}"]),
    Entry::planned("ClockChanges[place: Words, year: Integer = 0] -> List", "the days on which clocks are changed").ask(&["when do (the|) clocks (change|go forward|go back) in {place} [in {year}]"]),
    Entry::planned("MeetingTimes[places: List] -> List", "hours that are in the working day of all places").ask(&["meeting time (for|between) {places}"]),
    Entry::planned("TimeZone -> Any", "option: in which time zone something is meant"),
    // ---------- calendars ----------
    Entry::planned("CalendarConvert[day: DateObject, calendar: Words] -> Any", "the same day in another calendar").ask(&["{day} in the {calendar} calendar"]),
    Entry::planned("HebrewDate[day: DateObject] -> Any", "the day in the Jewish calendar, which begins in the evening").ask(&["{day} in hebrew"]),
    Entry::planned("IslamicDate[day: DateObject] -> Any", "the day in the Islamic calendar by its tables; the sighting of the moon can differ by a day or two"),
    Entry::planned("ChineseYear[year: Integer] -> Any", "animal, element and first day of a Chinese year").ask(&["chinese (year|zodiac|new year) (of|for|) {year}"]),
    Entry::planned("JulianCalendar[day: DateObject] -> Any", "the day as it was written before the reform of 1582"),
    Entry::planned("MayaDate[day: DateObject] -> Any", "the long count of the Maya"),
    Entry::planned("FrenchRepublicanDate[day: DateObject] -> Any", "the day in the calendar of the French Revolution"),
    Entry::planned("IsoWeek[day: DateObject] -> Integer", "the number of the week by ISO 8601").ask(&["(iso week|calendar week|week number) of {day}"]),
    Entry::planned("WeekDates[year: Integer, week: Integer] -> List", "Monday and Sunday of a numbered week").ask(&["(dates|days) of week {week} (of|in|) {year}"]),
    Entry::planned("MonthCalendar[year: Integer, month: Integer] -> Drawing", "the sheet of a month"),
    Entry::planned("YearCalendar[year: Integer] -> Drawing", "the sheet of a year").ask(&["calendar (for|of|) {year}"]),
    Entry::planned("FridayTheThirteenth[year: Integer] -> List", "Fridays that are the thirteenth of a month").ask(&["friday the 13th in {year}"]),
    // ---------- holidays by their rules ----------
    Entry::planned("EasterDate[year: Integer] -> DateObject", "Easter Sunday of the western churches").ask(&["(when is|date of|) easter {year}"]),
    Entry::planned("OrthodoxEaster[year: Integer] -> DateObject", "Easter Sunday of the eastern churches").ask(&["(when is|date of|) orthodox easter {year}"]),
    Entry::planned("HolidayDate[name: Words, year: Integer] -> DateObject", "the day of a holiday that follows a rule").ask(&["(holiday|date of) {name} (in|) {year}"]),
    Entry::planned("PublicHolidays[country: Words, year: Integer = 0] -> List", "the public holidays of a country, by its law").ask(&["(public|bank) holidays in {country} [in {year}]"]),
    Entry::planned("RamadanDates[year: Integer] -> List", "first and last day by the tables, and the range the moon allows").ask(&["when is ramadan {year}"]),
    Entry::planned("DiwaliDate[year: Integer] -> DateObject", "the day of Diwali").ask(&["when is diwali {year}"]),
    Entry::planned("PassoverDate[year: Integer] -> DateObject", "the evening on which Passover begins").ask(&["when is passover {year}"]),
    Entry::planned("AdventSundays[year: Integer] -> List", "the four Sundays of Advent").ask(&["advent sundays {year}"]),
    // ---------- names ----------
    Entry::planned("Monday -> Any", "the days of the week as values: Monday, Tuesday and so on"),
]);
