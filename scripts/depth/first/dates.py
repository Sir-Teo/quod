"""Days, clocks, calendars, and the sky by date. Today is 31 December 2026, noon in London."""
import calendar
import datetime as dt
from zoneinfo import ZoneInfo
from make import *

D = dt.date
long = lambda d: f'{d.day} {d:%B %Y}'
obj = lambda d: f'{{{d.year}, {d.month}, {d.day}}}'
topic('writing a day')
for q, d in [('DateObject[{2027, 5, 14}]', D(2027, 5, 14)), ('DateObject["14 May 2027"]', D(2027, 5, 14)), ('Today', D(2026, 12, 31)), ('Tomorrow', D(2027, 1, 1)), ('NextDate["Monday"]', D(2027, 1, 4)), ('NextDate[Wednesday]', D(2027, 1, 6))]:
    says(q, long(d), 'python')
assert D(2027, 1, 4).weekday() == 0 and D(2027, 1, 6).weekday() == 2
refuse('DateObject[{2023, 2, 29}]', 'law')
says('DateString[{2027, 5, 4}, "ISODate"]', '2027-05-04', 'python')
says('DateString[{2027, 5, 4}, {"Day", "/", "Month", "/", "Year"}]', '04/05/2027', 'python')
says('DateString[{2027, 5, 4}, {"DayName", ", ", "MonthName", " ", "DayShort"}]', 'Tuesday, May 4', 'python'); assert D(2027, 5, 4).weekday() == 1
t('DateList["2027-05-04 16:20"]', 'close {2027, 5, 4, 16, 20, 0}', 'python')
says('4 may 2027 as iso date', '2027-05-04', 'python')
says('04/05/2027', '4 May 2027 || 5 April 2027 || Tuesday || Monday', 'python'); assert D(2027, 5, 4).weekday() == 1 and D(2027, 4, 5).weekday() == 0
topic('counting days')
says('DayName[{2030, 3, 3}]', f'{D(2030, 3, 3):%A}', 'python')
says('what day of the week was 23 march 1975', f'{D(1975, 3, 23):%A}', 'python')
says('DatePlus[{2026, 11, 20}, 45]', long(D(2026, 11, 20) + dt.timedelta(45)), 'python')
says('DatePlus[DateObject[{2027, 8, 31}], {1, "Month"}]', '30 September 2027', 'law')
says('DatePlus[{2027, 1, 15}, {3, "Week"}]', '5 February 2027', 'python')
says('DatePlus[Today, 10]', '10 January 2027', 'python')
says('5 working days after 21 may 2027', long(D(2027, 5, 28)), 'python'); assert D(2027, 5, 21).weekday() == 4
says('DateDifference[{2026, 2, 10}, {2027, 1, 4}]', str((D(2027, 1, 4) - D(2026, 2, 10)).days), 'python')
says('DateDifference[DateObject[{2025, 1, 20}], DateObject[{2026, 4, 25}], {"Month", "Day"}]', '15 months & 5 days || 15 & 5', 'hand')
says('days between 9 july 1981 and 2 february 2020', str((D(2020, 2, 2) - D(1981, 7, 9)).days), 'python')
says('hours between 6 april 2027 22:00 and 8 april 2027 05:30', '31.5 || 31 hours 30 minutes || 31 h 30', 'python')
n = [D(2027, 3, 1) + dt.timedelta(i) for i in range(31)]
says('DateRange[{2027, 1, 1}, {2027, 4, 1}, "Month"]', '1 February 2027 & 1 March 2027 & 1 April 2027 || {2027, 2, 1} & {2027, 3, 1}', 'python')
says('all fridays in march 2027', ' & '.join(long(d) for d in n if d.weekday() == 4) + ' || 5 March & 12 March & 19 March & 26 March', 'python'); assert [d.day for d in n if d.weekday() == 4] == [5, 12, 19, 26]
says('first monday of june 2027', '7 June 2027', 'python'); assert min(i for i in range(1, 8) if D(2027, 6, i).weekday() == 0) == 7
says('how many working days has february 2027', str(sum(D(2027, 2, i).weekday() < 5 for i in range(1, 29))), 'python')
t('DayCount[{2027, 3, 1}, {2027, 3, 31}, "Weekday"]', f'value {sum(d.weekday() < 5 for d in n[1:])} || {sum(d.weekday() < 5 for d in n)}', 'python')
says('BusinessDayQ[{2027, 5, 15}]', 'false || no', 'python'); assert D(2027, 5, 15).weekday() == 5
t('LeapYearQ[2100]', 'value False', 'law')
says('what week of the year is 2 january 2027', str(D(2027, 1, 2).isocalendar()[1]), 'python')
says('DateValue[{2027, 6, 30}, "DayOfYear"]', str(D(2027, 6, 30).timetuple().tm_yday), 'python')
says('how old is someone born on 5 june 1990 today', '36')
says('unix time of 1 january 2027 00:00 utc', str(int(dt.datetime(2027, 1, 1, tzinfo=dt.timezone.utc).timestamp())), 'python')
says('last day of february 2028', '29 February 2028', 'law')
topic('clocks of the world')
def zone(y, m, d, h, mi, a, b):
    v = dt.datetime(y, m, d, h, mi, tzinfo=ZoneInfo(a)).astimezone(ZoneInfo(b))
    return f'{v:%H:%M} || {v.hour % 12 or 12}:{v:%M} {v:%p}'.replace('AM', 'am').replace('PM', 'pm')


says('10 am on 5 july 2027 in chicago in paris', zone(2027, 7, 5, 10, 0, 'America/Chicago', 'Europe/Paris'), 'python')
says('time in tokyo when it is 9 am in berlin in july', zone(2027, 7, 5, 9, 0, 'Europe/Berlin', 'Asia/Tokyo'), 'python')
says('TimeZoneConvert[DateObject[{2027, 7, 5, 10, 0, 0}, TimeZone -> "America/Chicago"], "Europe/Paris"]', zone(2027, 7, 5, 10, 0, 'America/Chicago', 'Europe/Paris'), 'python')
refuse('2:30 am on 14 march 2027 in chicago in london', 'law')
says('time difference between lima and sydney on 1 june 2027', '15 h || 15', 'python'); assert dt.datetime(2027, 6, 1, tzinfo=ZoneInfo('Australia/Sydney')).utcoffset() - dt.datetime(2027, 6, 1, tzinfo=ZoneInfo('America/Lima')).utcoffset() == dt.timedelta(hours=15)
says('when does summer time end in germany in 2027', '31 October 2027', 'python'); assert dt.datetime(2027, 10, 31, 12, tzinfo=ZoneInfo('Europe/Berlin')).utcoffset() == dt.timedelta(hours=1) and dt.datetime(2027, 10, 30, 12, tzinfo=ZoneInfo('Europe/Berlin')).utcoffset() == dt.timedelta(hours=2)
topic('calendars and feasts')


def easter(y):
    a, b, c = y % 19, y//100, y % 100; d = (19*a + b - b//4 - (b - (b + 8)//25 + 1)//3 + 15) % 30
    e = (32 + 2*(b % 4) + 2*(c//4) - d - c % 4) % 7; f = d + e - 7*((a + 11*d + 22*e)//451) + 114
    return D(y, f//31, f % 31 + 1)


says('easter 2029', long(easter(2029)), 'python')
says('CalendarConvert[DateObject[{2027, 5, 14}], "Julian"]', '1 May 2027', 'law')
says('hebrew new year 2027', '2 October 2027', 'law')
says('1 Ramadan 1448 in gregorian', '8 February 2027 || 7 February 2027 || 9 February 2027', 'law')
says('roman numerals of the year 2027', 'MMXXVII', 'hand')
topic('the sky by date')
says('sunrise in rome on 21 june 2027', '5:34 || 5:35 || 5:36', 'source')
says('Sunrise["Rome"]', '7:36 || 7:37 || 7:38', 'source')
says('next full moon after 1 march 2027', '22 March 2027', 'source')
says('MoonPhase[DateObject[{2027, 3, 22}]]', 'full', 'source')
says('march equinox 2027', '20 March 2027 & 20:25 || 20 March 2027 & 20:24', 'source')
says('total solar eclipse in 2027', '2 August 2027', 'source')
says('next solar eclipse', '6 February 2027', 'source')
says('julian date of 1 january 2027', '2461406.5 || 2461407', 'python'); assert D(2027, 1, 1).toordinal() + 1721424.5 == 2461406.5
says('sidereal time in greenwich on 1 january 2027 at 0 h', '6:42 || 6 h 42', 'python')
j = 2461406.5 - 2451545.0; assert abs((6.697374558 + .06570982441908*j) % 24 - 6.70) < .02
