//! Prices and money: exchange rates of past months, what money was worth in other years, past prices of gold, oil and
//! petrol, pay by the hour and by the year, costs that come back, offers, markup and break-even.
//!
//! Typical questions: 100 dollars in euros in june 2015 | what is 100 dollars from 1950 worth today | inflation between 1990
//! and 2020 | gold price in 1980 | 60k salary per month | 15.99 a month for a year | 3 for 2 at 4.99 | 100 deutsche marks in
//! euros | how many quarters in $10
//! Truth: the ECB, the BLS, the ONS, the EIA and the USGS for every figure of the past; yearly averages and inflation rates that
//! they publish themselves; Hull for options; the arithmetic was done a second time in Python with fractions
//! Traps: there is no live rate and no live price, and a question without a date is told so; an average of a month is not the
//! rate of a day; a dollar of 1950 is a matter of consumer prices and not of exchange; a markup is no margin
//! Later: consumer prices of more countries, bonds between two coupons, taxes by country
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Exact, Basis::Machine, Basis::Sourced, Entry};
mod ask;
mod data;
mod finance;
mod past;
mod pay;
mod worth;

const COUNTED: &str = "arithmetic; the examples were worked again in Python with fractions";
const ECB: &str = "European Central Bank, euro foreign exchange reference rates; Council Regulation (EC) No 2866/98 for the rates that were fixed";
const PRICES: &str = "US Bureau of Labor Statistics, CPI-U; UK Office for National Statistics, CDKO and D7BT; Eurostat, HICP";
const GOODS: &str = "US Energy Information Administration; US Geological Survey, SIR 2012-5188 and Mineral Commodity Summaries";
const MONEY: &str = "somebody who does this work in a bank";

pub const AREA: Area = Area::new("prices", "Prices and money", &[
    // ---------- what people type ----------
    Entry::kind("MoneyQuestion", "a question with an amount, currencies and times", pay::is_answer).read(ask::question).only("$|€|£|¥|₹|¢|~p|~ p|buy&get&free").names(data::names)
        .samples(&[("60k salary per month", "PayConvert[60000, \"year\", \"month\"]"), ("inflation between 1990 and 2020", "InflationBetween[1990, 2020, \"US\"]"), ("gold price in 1980", "CommodityPrice[\"gold\", 1980]")])
        .cards(&[("Buying power lost", "BuyingPowerLost[#]")]),
    Entry::kind("Currency", "a currency of today or of the past: euros, USD, German marks", ask::is_coin).read(ask::read_coin).said(ask::said_coin).samples(&[("euros", "\"EUR\""), ("usd", "\"USD\""), ("deutsche marks", "\"DEM\"")]),
    Entry::kind("CurrencyAmount", "so much of a currency: $100, 20 deutsche marks", |e| ask::sum(e).is_some()).read(ask::read_sum).said(ask::said_sum).samples(&[("$100", "Quantity[100, \"$\"]"), ("5 pounds", "Quantity[5, \"GBP\"]"), ("100 deutsche marks", "{100, \"DEM\"}")]),
    Entry::kind("PastTime", "a year, a month or a day: 1980, June 2015", ask::is_time).read(ask::read_time).said(ask::said_time).samples(&[("2015", "2015"), ("june 2015", "{2015, 6}"), ("today", "\"today\"")]),
    Entry::kind("PricePlace", "a country with consumer prices: US, UK, euro area", ask::is_place).read(ask::read_place).said(ask::said_place).samples(&[("the us", "\"US\""), ("britain", "\"UK\"")]),
    Entry::kind("PricePlaces", "one of the countries with consumer prices, or \"all\"", |e| ask::is_place(e) || e.as_str() == Some("all")).read(ask::read_place).said(ask::said_place).samples(&[("uk", "\"UK\"")]),
    Entry::kind("PricedGood", "something with prices of the past: gold, silver, copper, oil, gasoline", ask::is_good).read(ask::read_good).samples(&[("gold", "\"gold\""), ("oil", "\"oil\"")]),
    Entry::kind("PriceAmount", "an amount of money, with a currency or without: 60k, $20", ask::is_price).read(ask::read_price).said(|e| ask::sum(e).map_or_else(|| e.as_rat().map_or(e.to_string(), |r| ask::plain(&r)), |_| ask::said_sum(e))).samples(&[("$20", "Quantity[20, \"$\"]"), ("60k", "60000"), ("4.99", "499/100")]),
    Entry::kind("PricePercent", "a percentage: 40 %", pay::is_percent).read(pay::read_percent).samples(&[("40%", "Quantity[40, \"%\"]"), ("18 percent", "Quantity[18, \"%\"]")]),
    Entry::kind("InterestRate", "a rate for a year: 0.05, 1/20, 5 %", worth::is_rate).read(worth::read_rate).samples(&[("5%", "Quantity[5, \"%\"]")]),
    Entry::value("Annuity", "equal payments: Annuity[amount, time, interval]").formed(worth::is_annuity).samples(&[("Annuity[1000, 10]", "Annuity[1000, 10]")]),
    Entry::value("AnnuityDue", "equal payments at the beginning of every interval").formed(worth::is_annuity).samples(&[("AnnuityDue[1000, 10]", "AnnuityDue[1000, 10]")]),
    Entry::value("Cashflow", "amounts at the times 0, 1, 2 and so on, or pairs of a time and an amount").formed(worth::is_cashflow).samples(&[("Cashflow[{-100, 60, 72}]", "Cashflow[{-100, 60, 72}]")]),
    Entry::kind("PaymentPlan", "one amount, an Annuity or a Cashflow", worth::is_plan).samples(&[("Annuity[1000, 10]", "Annuity[1000, 10]")]),
    Entry::kind("RateAsNumber", "a rate for a year as a number: 0.05", worth::is_plain_rate).samples(&[("0.05", "0.05")]),
    Entry::kind("YearPart", "a part of a year, such as 1/12; 0 is every moment", worth::is_interval).samples(&[("1/12", "1/12")]),
    Entry::kind("GrowthFactor", "how many times as much: double, triple", worth::is_growth).read(worth::read_growth).said(|e| match e.as_i64() { Some(2) => "double".into(), Some(3) => "triple".into(), Some(4) => "quadruple".into(), _ => format!("have {e} times") }).samples(&[("double", "2")]),
    Entry::kind("SharesBought", "several purchases: 10 shares at 20 and 30 shares at 28", worth::is_lot).read(worth::read_lot).samples(&[("10 shares at 20 and 30 shares at 28", "{{10, 20}, {30, 28}}")]),
    Entry::kind("PayPeriod", "an hour, a day, a week, a month or a year", pay::is_every).read(pay::read_every).samples(&[("month", "\"month\""), ("hourly", "\"hour\"")]),
    Entry::kind("TimesAYear", "how often a year interest is added: monthly, 4 times a year", pay::is_times).read(pay::read_times).samples(&[("monthly", "12"), ("quarterly", "4"), ("daily", "365")]),
    Entry::kind("CoinOrNote", "a coin or a note: quarters, 20p coins, 50 euro notes", pay::is_coin).read(pay::read_coin).samples(&[("quarters", "Quantity[1/4, \"$\"]"), ("50 euro notes", "Quantity[50, \"EUR\"]")]),
    Entry::kind("CoinHeap", "several sorts of coins: 3 quarters, 2 dimes and a penny", pay::is_heap).read(pay::read_heap).said(pay::said_heap).samples(&[("3 quarters 2 dimes and 4 pennies", "{{3, Quantity[1/4, \"$\"]}, {2, Quantity[1/10, \"$\"]}, {4, Quantity[1/100, \"$\"]}}")]),

    // ---------- the past ----------
    Entry::run("CurrencyConvert[amount: CurrencyAmount, to: Currency, when: PastTime = \"today\"] -> Any", "an amount in another currency at the average rate of a month or a year. There is no rate of today", Sourced, past::convert).cite(ECB)
        .ask(&["(convert|exchange|change) {amount} (to|into|in) {to}", "(convert|exchange|change) {amount} (to|into|in) {to} (in|at the rate of|as of|with the rate of) {when}", "how much (was|is|were) {amount} worth in {to} in {when}", "exchange rate {amount} (to|in) {to} in {when}"])
        .examples(&[
            // Averages of years as the ECB prints them: 1.1095 and 1.0530
            ("CurrencyConvert[Quantity[1, \"EUR\"], \"USD\", 2015]", "Quantity[11095/10000, \"$\"]"), ("CurrencyConvert[Quantity[1, \"EUR\"], \"USD\", 2022]", "Quantity[1053/1000, \"$\"]"),
            ("100 deutsche marks in euros", "Quantity[5113/100, \"EUR\"]"), ("1000 euros in french francs", "{655957/100, \"FRF\"}"),
            ("100 dollars in euros", "refused no rate of today"), ("euro to dollar exchange rate", "refused no rate of today"), ("100 usd in eur in 1995", "refused since January 1999"),
            ("how many dollars was one euro in 2015", "Quantity[11095/10000, \"$\"]"), ("CurrencyConvert[Quantity[100, \"EUR\"], \"USD\", 2150]", "refused no average for all of 2150"),
        ]),
    Entry::run("ExchangeRateHistory[from: Currency, to: Currency] -> Chart", "the rate between two currencies over the years", Sourced, past::exchange_history).cite(ECB)
        .ask(&["(history|chart|graph) of the exchange rate (from|of|between) {from} (to|and|against) {to}", "{from} (to|against|vs) {to} exchange rate (history|chart|graph)"])
        .examples(&[("Length[Part[ExchangeRateHistory[\"EUR\", \"GRD\"], 1]]", "335"), ("Drop[Apply[List, ExchangeRateHistory[\"EUR\", \"USD\"]], 1]", "{{\"x\" -> \"year\", \"y\" -> \"US dollars for one euro\"}, {\"line\"}, {\"title\" -> \"Averages of the months\"}}"), ("euro dollar chart", "ExchangeRateHistory[\"EUR\", \"USD\"]"), ("ExchangeRateHistory[\"EUR\", \"EUR\"]", "refused same currency")]),
    Entry::run("InflationAdjust[amount: CurrencyAmount, from: PastTime, to: PastTime = \"today\"] -> CurrencyAmount", "what an amount in dollars, pounds or euros of another time would be, by consumer prices", Sourced, past::adjust).cite(PRICES)
        .ask(&["{amount} (in|from) {from} adjusted for inflation", "what (would|is) {amount} (in|from) {from} be worth in {to}", "(value|worth) of {amount} from {from} in {to}", "what did {amount} in {from} buy"])
        .cards(&[("What the same things cost", "PriceOverTime[amount, from, to]")])
        .examples(&[
            // 336.04/24.1, the CPI-U of November 2026 and the average of 1950
            ("InflationAdjust[Quantity[241, \"$\"], 1950, {2026, 11}]", "Quantity[336040/100, \"$\"]"),
            ("what was 10 dollars in 1950 worth in 2020", "InflationAdjust[Quantity[10, \"$\"], 1950, 2020]"),
            ("InflationAdjust[Quantity[1000, \"$\"], {2000, 1}, {2010, 1}]", "Quantity[128369/100, \"$\"]"),
            ("what cost 50 dollars in 1970 today", "InflationAdjust[Quantity[50, \"$\"], 1970]"),
            ("100 dollars in 1950 today", "InflationAdjust[Quantity[100, \"$\"], 1950]"), ("a pound in 1900 in today's money", "InflationAdjust[Quantity[1, \"GBP\"], 1900]"),
            ("InflationAdjust[Quantity[5, \"$\"], 1850]", "refused reach from 1913"), ("InflationAdjust[Quantity[5, \"JPY\"], 1950]", "refused US dollars, British pounds and euros only"),
        ]),
    Entry::run("PriceOverTime[amount: CurrencyAmount, from: PastTime, to: PastTime = \"today\"] -> Chart", "what the same things cost in every year between two times", Sourced, past::worth_history).cite(PRICES)
        .examples(&[("Part[PriceOverTime[Quantity[824, \"$\"], 1980, 1983], 1]", "Tabular[{\"year\" -> {1980, 1981, 1982, 1983}, \"US dollars\" -> {824., 909., 965., 996.}}]"), ("PriceOverTime[Quantity[1, \"EUR\"], 2020, 2021]", "refused too close together")]),
    Entry::run("InflationRate[when: PastTime, place: PricePlaces = \"all\"] -> Any", "how much higher consumer prices were than a year before", Sourced, past::rate_of).cite(PRICES)
        .ask(&["inflation (rate|) in {when}", "inflation (rate|) in {place} in {when}", "(inflation|inflation rate) in {when} in {place}"])
        .examples(&[
            // As the BLS, the ONS and Eurostat print them
            ("InflationRate[1980, \"US\"]", "Quantity[27/2, \"%\"]"), ("InflationRate[2022, \"US\"]", "Quantity[8, \"%\"]"), ("InflationRate[{2022, 6}, \"US\"]", "Quantity[91/10, \"%\"]"),
            ("InflationRate[2022, \"UK\"]", "Quantity[91/10, \"%\"]"), ("InflationRate[1975, \"UK\"]", "Quantity[242/10, \"%\"]"), ("InflationRate[2022, \"EA\"]", "Quantity[84/10, \"%\"]"),
            ("inflation in 1980", "{\"United States, 1980\" -> Quantity[27/2, \"%\"], \"United Kingdom, 1980\" -> Quantity[18, \"%\"]}"),
        ]),
    Entry::run("InflationBetween[from: PastTime, to: PastTime = \"today\", place: PricePlace = \"US\"] -> Any", "how much consumer prices rose between two times", Sourced, past::risen).worked_out().cite(PRICES)
        .ask(&["inflation (between|from) {from} (and|to) {to} in {place}", "(inflation|cumulative inflation|total inflation) (between|from) {from} (and|to) {to}", "how much have prices (risen|gone up|increased) since {from}"])
        .examples(&[("InflationBetween[{2000, 1}, {2010, 1}]", "{\"prices rose by\" -> Quantity[284/10, \"%\"], \"on average every year\" -> Quantity[25/10, \"%\"]}"), ("InflationBetween[2020, 1990]", "refused earlier one"), ("inflation between 1990 and 2020", "InflationBetween[1990, 2020, \"US\"]")]),
    Entry::run("BuyingPowerLost[risen: MoneyQuestion] -> Any", "what part of its value money lost while prices rose, from the result of InflationBetween", Exact, past::lost).cite("prices that are twice as high leave half of the value")
        .examples(&[("BuyingPowerLost[{\"prices rose by\" -> Quantity[100, \"%\"]}]", "Quantity[50, \"%\"]"), ("BuyingPowerLost[InflationBetween[1990, 2020]]", "Quantity[495/10, \"%\"]"), ("BuyingPowerLost[{\"a year\" -> 5}]", "refused InflationBetween")]),
    Entry::run("InflationHistory[place: PricePlace = \"US\", from: Integer = 0] -> Chart", "the inflation of every year", Sourced, past::inflation_history).cite(PRICES)
        .ask(&["(history|chart|graph) of inflation in {place}", "inflation (history|chart|graph) of {place}"])
        .examples(&[("Take[Part[TableColumn[Part[InflationHistory[\"US\", 1978], 1], \"inflation in %\"]], 5]", "{7.6, 11.3, 13.5, 10.3, 6.2}"), ("InflationHistory[\"UK\", 2030]", "refused reach from"), ("uk inflation chart", "InflationHistory[\"UK\"]")]),
    Entry::run("CommodityPrice[good: PricedGood, when: PastTime = \"today\"] -> Any", "what gold, silver, copper, crude oil or gasoline cost in the United States in a year or a month. There is no price of today", Sourced, past::good_price).cite(GOODS)
        .ask(&["price of {good} in {when}", "{good} price in {when}", "(what did|how much did) {good} cost in {when}", "price of {good}"])
        .cards(&[("Over the years", "CommodityHistory[good]")])
        .examples(&[
            ("Part[CommodityPrice[\"gold\", 1980], 1]", "\"a troy ounce of gold, 1980\" -> Quantity[61256/100, \"$\"]"), ("Part[CommodityPrice[\"oil\", 2008], 1]", "\"a barrel of oil, 2008\" -> Quantity[9404/100, \"$\"]"),
            ("Part[CommodityPrice[\"copper\", 2011], 1]", "\"a pound of copper, 2011\" -> Quantity[406/100, \"$\"]"),
            ("gold price", "refused no live prices"), ("price of gas in june 2008", "CommodityPrice[\"gasoline\", {2008, 6}]"), ("CommodityPrice[\"gold\", 1700]", "refused reach from 1968"),
        ]),
    Entry::run("CommodityHistory[good: PricedGood, from: Integer = 0, to: Integer = 9999] -> Chart", "the price of a good over the years", Sourced, past::good_history).cite(GOODS)
        .ask(&["{good} price (history|chart|graph)", "(history|chart|graph) of the price of {good}"])
        .examples(&[("Part[CommodityHistory[\"gold\", 1978, 1980], 1]", "Tabular[{\"year\" -> {1978, 1979, 1980}, \"dollars per troy ounce\" -> {193.55, 307.5, 612.56}}]"), ("gold price from 1978 to 1980", "CommodityHistory[\"gold\", 1978, 1980]"), ("CommodityHistory[\"gold\", 1990, 1980]", "refused reach from")]),

    // ---------- pay and costs that come back ----------
    Entry::run("PayConvert[pay: PriceAmount, from: PayPeriod, to: PayPeriod = \"year\", hours: Number = 40] -> Any", "pay by the hour, week, month and year", Exact, pay::pay).cite(COUNTED)
        .ask(&["(pay|salary|wage) of {pay} (per|a|an) {from} (as pay per|as|in|per) {to}", "(pay|salary|wage) of {pay} (per|a|an) {from} (as pay per|as|in|per) {to} (for|at|with) {hours} hours a week"])
        .examples(&[
            ("60k salary per month", "{\"a month\" -> 5000, \"a week\" -> 115385/100, \"an hour\" -> 2885/100}"), ("salary of 60000 as an hourly rate", "{\"an hour\" -> 2885/100, \"a month\" -> 5000, \"a week\" -> 115385/100}"), ("20 dollars an hour yearly salary", "{\"a year\" -> Quantity[41600, \"$\"], \"a month\" -> Quantity[346667/100, \"$\"], \"a week\" -> Quantity[800, \"$\"]}"),
            ("annual salary 52000 per month", "PayConvert[52000, \"year\", \"month\"]"), ("annual salary 52000 per hour", "PayConvert[52000, \"year\", \"hour\"]"), ("annual salary 5000 per month", "PayConvert[5000, \"month\", \"year\"]"), ("yearly salary 20 an hour", "PayConvert[20, \"hour\", \"year\"]"), ("3000 a month per hour", "{\"an hour\" -> 1731/100, \"a year\" -> 36000, \"a week\" -> 69231/100}"), ("25 an hour 30 hours a week per month", "{\"a month\" -> 3250, \"a year\" -> 39000, \"a week\" -> 750}"),
            ("PayConvert[20, \"hour\", \"year\", 0]", "refused more than 0"),
        ])
        .laws(&["Part[PayConvert[pay, \"month\", \"year\"], 1, 2] == 12 pay"]),
    Entry::run("RecurringCost[amount: PriceAmount, every: PayPeriod, count: Number = 1, over: PayPeriod = \"year\"] -> PriceAmount", "what is paid every day, week or month, added up", Exact, pay::recurring).cite(COUNTED)
        .ask(&["{amount} (every|each) {every} for {count} {over}", "(cost of|pay|spend|save) {amount} (a|per|every|each) {every} for {count} {over}"])
        .examples(&[("15.99 a month for a year", "19188/100"), ("5 dollars a day how much a year", "Quantity[1825, \"$\"]"), ("spending 4.50 a day on coffee per year", "16425/10"), ("$12 a week for 3 years", "Quantity[1872, \"$\"]"), ("RecurringCost[5, \"day\", -1, \"year\"]", "refused longer than 0"), ("RecurringCost[5, \"hour\", 1, \"year\"]", "refused how often")]),
    Entry::run("HourlyPay[wage: PriceAmount, hours: Number] -> PriceAmount", "what some hours of work are paid", Exact, pay::hourly).cite(COUNTED)
        .ask(&["(hourly wage|hourly pay|hourly rate|wage|pay) [of] {wage} [(an hour|per hour)] [(for|times|x)] {hours} hours", "{hours} hours (of work|work|worked) at {wage} [(an hour|per hour)]", "{hours} hours at {wage} (an hour|per hour)"])
        .examples(&[("hourly wage 18.50 for 37.5 hours", "69375/100"), ("8 hours at $15 an hour", "Quantity[120, \"$\"]"), ("HourlyPay[10, 9000]", "refused between 0 and those of a year")]),
    Entry::means("TimeAndAHalf[wage: PriceAmount, hours: Number = 1] -> PriceAmount", "hours that are paid one and a half times", "OvertimePay[wage, hours, 0, 3/2]").cite(COUNTED)
        .ask(&["time and a half (on|of|for|at) {wage} [(an hour|per hour|hourly)]", "time and a half (on|of|for|at) {wage} [(an hour|per hour|hourly)] for {hours} hours"])
        .examples(&[("time and a half on 20 an hour for 5 hours", "150"), ("time and a half for $18", "Quantity[27, \"$\"]")]),
    Entry::run("OvertimePay[wage: PriceAmount, hours: Number, normal: Number = 40, factor: Number = 3/2] -> Any", "pay for a week with overtime", Exact, pay::overtime).cite("US Fair Labor Standards Act, section 7; the examples were worked again in Python with fractions")
        .ask(&["(pay|wage|wages) for {hours} hours at {wage} (an hour|per hour|hourly) with overtime", "overtime pay {hours} hours at {wage} (an hour|per hour|hourly|)", "{hours} hours at {wage} (an hour|per hour) with overtime", "overtime pay at {wage} (an hour|per hour) for {hours} hours", "worked {hours} hours at {wage} (an hour|per hour|) (with|) overtime"])
        .examples(&[("45 hours at $20 an hour with overtime", "{\"pay\" -> Quantity[950, \"$\"], \"for the normal hours\" -> Quantity[800, \"$\"], \"for overtime\" -> Quantity[150, \"$\"]}"), ("OvertimePay[20, 10, 0]", "300"), ("OvertimePay[20, 48, 40, 2]", "{\"pay\" -> 1120, \"for the normal hours\" -> 800, \"for overtime\" -> 320}"), ("OvertimePay[20, 200]", "refused between 0 and 168")]),

    // ---------- bills, offers, trade ----------
    Entry::run("MultiBuy[get: Integer, pay: Integer, price: PriceAmount, items: Integer = 0] -> Any", "an offer such as 3 for the price of 2: the price in all and for one", Exact, pay::offer).cite(COUNTED)
        .ask(&["{get} for (the price of|) {pay} (on|at|offer at|offer on|deal on|when one costs|if one costs) {price}", "{get} for {pay} (on|at) {price} for {items} (items|pieces|things|)", "{get} for the price of {pay} (on|at) {price} for {items} (items|pieces|things|)", "{get} for {pay} (on|for|with) {items} (items|pieces|things) at {price} [each]"])
        .examples(&[("3 for 2 on 4.99", "{\"for 3\" -> 998/100, \"for one of them\" -> 333/100, \"saved\" -> Quantity[33.33`4, \"%\"]}"), ("3 for 2 on 6 items at 4.50", "{\"for 6\" -> 18, \"for one of them\" -> 3, \"saved\" -> Quantity[33.33`4, \"%\"]}"), ("MultiBuy[2, 1, 10]", "{\"for 2\" -> 10, \"for one of them\" -> 5, \"saved\" -> Quantity[50, \"%\"]}"), ("MultiBuy[3, 2, 5, 7]", "{\"for 7\" -> 25, \"for one of them\" -> 357/100, \"saved\" -> Quantity[28.57`4, \"%\"]}"), ("buy 2 get 1 free 15 dollars each", "{\"for 3\" -> Quantity[30, \"$\"], \"for one of them\" -> Quantity[10, \"$\"], \"saved\" -> Quantity[33.33`4, \"%\"]}"), ("MultiBuy[2, 3, 5]", "refused more things than are paid")]),
    Entry::means("BuyOneGetOneFree[price: PriceAmount] -> Any", "two things for the price of one", "MultiBuy[2, 1, price]").cite(COUNTED)
        .ask(&["(buy one get one free|bogo|two for one|2 for 1) (on|at|for|when one costs|) {price}"])
        .examples(&[("buy one get one free on $10", "{\"for 2\" -> Quantity[10, \"$\"], \"for one of them\" -> Quantity[5, \"$\"], \"saved\" -> Quantity[50, \"%\"]}")]),
    Entry::run("SecondHalfPrice[price: PriceAmount] -> Any", "two things, the second one at half price", Exact, pay::second_half).cite(COUNTED)
        .ask(&["(buy one get one half price|buy one get one half off|buy 1 get 1 half price|buy one get one 50% off|second one half price|second one at half price|second item half price|bogo half off) [(on|at|for|when one costs)] {price}"])
        .examples(&[("buy one get one half price 20", "{\"for 2\" -> 30, \"for one of them\" -> 15, \"saved\" -> Quantity[25, \"%\"]}"), ("second one half price on $9", "{\"for 2\" -> Quantity[1350/100, \"$\"], \"for one of them\" -> Quantity[675/100, \"$\"], \"saved\" -> Quantity[25, \"%\"]}")]),
    Entry::run("PercentOff[was: PriceAmount, now: PriceAmount] -> Any", "by how many percent a price was cut", Exact, pay::percent_off).cite(COUNTED)
        .ask(&["[price] was {was} [(and|,)] [(is|it is)] now {now} & [(,|;)] [(what|how many|what is the)] (percent|percentage|%|discount) [(off|is that|discount)]", "(reduced|discounted|marked down) from {was} to {now} [(,|;)] [(what|how many|what is the)] (percent|percentage|%|discount) [(off|is that|discount)]"])
        .examples(&[("was 80 now 60 what percent off", "{\"off\" -> Quantity[25, \"%\"], \"saved\" -> 20}"), ("PercentOff[Quantity[30, \"$\"], 20]", "{\"off\" -> Quantity[33.33`4, \"%\"], \"saved\" -> Quantity[10, \"$\"]}"), ("PercentOff[60, 80]", "refused nothing is off")]),
    Entry::run("PriceWithoutTax[price: PriceAmount, rate: PricePercent] -> Any", "a price that has a tax in it, taken apart", Exact, pay::net).cite(COUNTED)
        .ask(&["(net|net price|price without tax|price before tax|price without vat|price before vat) (from|of|for) {price} [(gross|including vat|with tax)] (with|at|and) {rate} (vat|tax|sales tax|gst|mwst)", "(net|net price) (from|of|for) {price} [gross] (vat|tax|at|with vat|with tax) {rate}", "remove {rate} (vat|tax|sales tax|gst) from {price}", "{price} (including|incl|with) {rate} (vat|tax|sales tax|gst) (net|without tax|net price)"])
        .examples(&[("net price from 119 gross with 19% vat", "{\"without tax\" -> 100, \"tax\" -> 19}"), ("PriceWithoutTax[Quantity[120, \"GBP\"], Quantity[20, \"%\"]]", "{\"without tax\" -> Quantity[100, \"GBP\"], \"tax\" -> Quantity[20, \"GBP\"]}")]),
    Entry::run("BuySell[cost: PriceAmount, price: PriceAmount] -> Any", "profit, margin and markup of a thing that is bought and sold", Exact, pay::buy_sell).cite(COUNTED)
        .ask(&["(buy|bought) (at|for) {cost} [(and|,)] (sell|sold) (at|for) {price} & [(,|;)] [(what is the|what is my)] (margin and markup|markup and margin|margin|markup|profit margin|profit|gain)", "(margin|profit margin|markup|margin and markup) [(for|if|when|with)] cost {cost} [(and|,)] (price|selling price|sale price) {price}"])
        .examples(&[("buy at 40 sell at 60 margin and markup", "{\"profit\" -> 20, \"margin\" -> Quantity[33.33`4, \"%\"], \"markup\" -> Quantity[50, \"%\"]}"), ("BuySell[50, 40]", "{\"loss\" -> 10, \"margin\" -> Quantity[-25, \"%\"], \"markup\" -> Quantity[-20, \"%\"]}")]),
    Entry::run("MarkupToMargin[markup: PricePercent] -> Any", "the margin that a markup gives", Exact, pay::to_margin).cite(COUNTED)
        .ask(&["markup of {markup} (as|to|in|into|as a) (margin|profit margin)", "{markup} markup (as|to|in|into|as a) (margin|profit margin)", "margin (of|for|from) [a] {markup} markup"]).examples(&[("25% markup as margin", "Quantity[20, \"%\"]"), ("30% markup as margin", "Quantity[23.08`4, \"%\"]"), ("MarkupToMargin[Quantity[324.44, \"%\"]]", "Quantity[76.44`4, \"%\"]"), ("MarkupToMargin[Quantity[100, \"%\"]]", "Quantity[50, \"%\"]")])
        .laws(&["MarginToMarkup[MarkupToMargin[Quantity[25, \"%\"]]] == Quantity[25, \"%\"]"]),
    Entry::run("MarginToMarkup[margin: PricePercent] -> Any", "the markup that a margin needs", Exact, pay::to_markup).cite(COUNTED)
        .ask(&["margin of {margin} (as|to|in|into|as a) markup", "[convert] {margin} margin (as|to|in|into) [a] markup", "[(what|which)] markup (of|for|from|gives|is|equals|leaves) [a] {margin} margin"]).examples(&[("markup for a 20% margin", "Quantity[25, \"%\"]"), ("markup of 25% margin", "Quantity[33.33`4, \"%\"]"), ("50% margin as markup", "Quantity[100, \"%\"]"), ("MarginToMarkup[Quantity[100, \"%\"]]", "refused below 100 %")]),
    Entry::run("ContractCost[monthly: PriceAmount, months: Number, once: PriceAmount = 0] -> Any", "what a contract costs over its whole time", Exact, pay::contract).cite(COUNTED)
        .ask(&["[(phone|mobile|mobile phone|gym|internet|broadband)] contract [(of|for|over)] {months} months [(at|with|for)] {monthly} [(a month|per month|monthly)] (plus|and|with|+) {once} (upfront|up front|once|setup fee|for the phone|connection fee|activation fee|down)", "[(phone|mobile|mobile phone|gym|internet|broadband)] contract {monthly} (a month|per month) for {months} months (plus|and|with|+) {once} (upfront|up front|once|setup fee|for the phone|connection fee|activation fee|down)"])
        .examples(&[("phone contract 24 months 29.99 plus 99 upfront", "{\"in all\" -> 81876/100, \"a month on average\" -> 3412/100}"), ("ContractCost[10, 5/2]", "refused whole number")]),
    Entry::run("InterestFree[price: PriceAmount, months: Number] -> PriceAmount", "the monthly payment for a price without interest", Exact, pay::instalments).cite(COUNTED)
        .ask(&["(interest free|interest-free|0% finance|zero interest) {price} (over|in|for) {months} (months|payments|instalments|installments)", "{price} (interest free|interest-free) (over|in|for) {months} (months|payments|instalments|installments)", "{price} in {months} (interest free|interest-free) (payments|instalments|installments)"])
        .examples(&[("interest free 600 over 12 months", "50"), ("InterestFree[100, 3]", "3333/100"), ("InterestFree[100, 0]", "refused whole number")]),
    Entry::run("CashRounding[price: PriceAmount, cents: Number = 5] -> PriceAmount", "a price as it is paid in cash where the small coins are gone", Exact, pay::cash).cite("Sveriges Riksbank and Bank of Canada, rounding of cash payments")
        .ask(&["(swedish round|swedish rounding|cash rounding|cash round|swedish rounding of|cash rounding of) {price}", "(swedish round|swedish rounding|cash rounding|cash round|round) {price} to [the] nearest {cents} (cents|cent|pence|p)"])
        .examples(&[("swedish round 12.98 to nearest 5 cents", "13"), ("CashRounding[102/100]", "1"), ("CashRounding[Quantity[103/100, \"$\"]]", "Quantity[105/100, \"$\"]"), ("CashRounding[745/100, 10]", "75/10")]),
    Entry::run("CostPerUse[price: PriceAmount, uses: Number] -> PriceAmount", "what a thing costs each time it is used", Exact, pay::per_use).cite(COUNTED)
        .ask(&["cost per (use|wear) [(of|for)] [(shoes|jacket|coat|dress|bag|suit|a jacket|a coat|a dress|a bag|a suit)] [(for|of|at|costing)] {price} [(,|and)] (used|worn|for|after|over) {uses} (times|uses|wears)", "{price} [(,|and)] (used|worn) {uses} times cost per (use|wear)"])
        .examples(&[("cost per use shoes 120 worn 200 times", "6/10"), ("CostPerUse[10, 0]", "refused at least once")]),
    Entry::run("PriceWithMarkup[cost: PriceAmount, markup: PricePercent] -> Any", "the price that a markup on the cost gives, with profit and margin", Exact, pay::markup).cite(COUNTED)
        .ask(&["markup (of|) {markup} on (a|) (cost|cost of|costs of|) {cost}", "{markup} markup on {cost}", "(selling price|price|sale price) (for|with|of) cost {cost} (and|with) {markup} markup", "(retail price|selling price|sale price|) cost {cost} (and|with|) markup {markup}"])
        .examples(&[("markup 40 on cost 60", "{\"price\" -> 84, \"profit\" -> 24, \"margin\" -> Quantity[28.57`4, \"%\"]}"), ("PriceWithMarkup[50, Quantity[100, \"%\"]]", "{\"price\" -> 100, \"profit\" -> 50, \"margin\" -> Quantity[50, \"%\"]}"), ("PriceWithMarkup[50, 40]", "refused PriceWithMarkup")]),
    Entry::run("PriceWithMargin[cost: PriceAmount, margin: PricePercent] -> Any", "the price that leaves a margin, with profit and markup", Exact, pay::margin).cite(COUNTED)
        .ask(&["(selling price|price|sale price) (for|with) (a|) cost (of|) {cost} (and|with) (a|) {margin} margin", "(selling price|price|sale price) (for|with) (a|) {margin} margin (on|at|with) (a|) cost (of|) {cost}"])
        .examples(&[("price for a cost of 60 and a 40% margin", "{\"price\" -> 100, \"profit\" -> 40, \"markup\" -> Quantity[66.67`4, \"%\"]}"), ("PriceWithMargin[60, Quantity[100, \"%\"]]", "refused below 100 %")]),
    Entry::run("SalesCommission[sales: PriceAmount, rate: PricePercent] -> Any", "a commission on what was sold", Exact, pay::commission).cite(COUNTED)
        .ask(&["{rate} commission on {sales}", "commission (of|at) {rate} on {sales}", "commission on {sales} at {rate}"])
        .examples(&[("6% commission on 300000", "{\"commission\" -> 18000, \"what is left\" -> 282000}"), ("commission on $450 at 2.5%", "{\"commission\" -> Quantity[1125/100, \"$\"], \"what is left\" -> Quantity[43875/100, \"$\"]}")]),
    Entry::run("BreakEven[fixed: PriceAmount, price: PriceAmount, cost: PriceAmount] -> Any", "how many pieces have to be sold to bring in the fixed costs", Exact, pay::break_even).cite(COUNTED)
        .ask(&["(break even|breakeven|break-even) [point] [analysis] & [with] (fixed costs|fixed cost|fixed costs of|fixed cost of|fixed) {fixed} & (price|selling price|price of) {price} [(each|per piece|per unit|a piece)] & (variable cost|variable costs|unit cost|cost per unit|variable cost of|cost|cost of|costs) {cost} [(each|per piece|per unit|a piece)]"])
        .examples(&[("break even fixed costs 1000 price 20 variable cost 10", "{\"pieces\" -> 100, \"sales\" -> 2000}"), ("BreakEven[5000, 20, 8]", "{\"pieces\" -> 417, \"sales\" -> 8340}"), ("BreakEven[5000, 8, 20]", "refused no number of pieces")]),
    Entry::run("StraightLineDepreciation[price: PriceAmount, rest: PriceAmount, years: Number] -> Any", "how much of its price a thing loses every year if it loses the same each time", Exact, pay::depreciation).cite(COUNTED)
        .ask(&["(depreciation|depreciate|straight line depreciation) (of|from|) {price} (to|down to) {rest} (over|in) {years} years", "(depreciation|straight line depreciation) (of|) {price} (over|in) {years} years (to|with salvage value|with a salvage value of|with residual value) {rest}", "(depreciation|straight line depreciation) cost {price} salvage (value|) {rest} (life|) {years} years"])
        .examples(&[("depreciation 20000 to 5000 over 3 years", "{\"a year\" -> 5000, \"of the price\" -> Quantity[25, \"%\"], \"value after 1 year\" -> 15000, \"value after 2 years\" -> 10000}"), ("StraightLineDepreciation[5, 20, 3]", "refused below the price")]),

    // ---------- interest that is only arithmetic ----------
    Entry::run("RuleOf72[rate: PricePercent] -> Any", "in about how many years money doubles", Machine, pay::seventy_two).cite("Luca Pacioli, Summa de arithmetica, 1494; the exact time is log(2)/log(1 + rate)")
        .ask(&["rule of 72 (at|for|with|) {rate}"])
        .examples(&[("rule of 72 at 6%", "{\"doubles after about\" -> Quantity[12, \"years\"], \"worked out exactly\" -> Quantity[119/10, \"years\"]}"), ("RuleOf72[Quantity[0, \"%\"]]", "refused nothing doubles")]),
    Entry::run("EffectiveInterest[rate: PricePercent, times: TimesAYear] -> Any", "the rate for a whole year when interest is added several times", Exact, pay::effective).cite("the definition: (1 + r/n)^n - 1")
        .ask(&["effective (annual|yearly|) (rate|interest rate|interest) (of|for|at|) {rate} (compounded|added|paid|) {times}", "effective (annual|yearly|) (rate|interest rate|interest) (of|for|at|) {rate} nominal (compounded|) {times}"])
        .examples(&[("effective annual rate 12% monthly", "Quantity[12.6825`6, \"%\"]"), ("EffectiveInterest[Quantity[5000, \"%\"], 1]", "refused up to 1000 %")]),

    Entry::run("EffectiveInterest[rate: RateAsNumber, interval: YearPart] -> Any", "the rate for a whole year when interest is added after every part of it", Exact, worth::effective).cite("the definition: (1 + r q)^(1/q) - 1")
        .examples(&[("EffectiveInterest[1/5, 1/2]", "21/100"), ("EffectiveInterest[1/5, 1]", "1/5"), ("EffectiveInterest[r, 0]", "Exp[r] - 1")]),
    Entry::run("TimeValue[what: PaymentPlan, rate: InterestRate, time: Any = 0] -> Any", "what an amount, equal payments or a cash flow is worth at a time, at a yearly rate", Exact, worth::time_value).cite("the definition: an amount grows by the factor 1 + r every year; the sums were added up again in Python with fractions")
        .laws(&["TimeValue[Annuity[7, 3], 1/10, 3] == TimeValue[Cashflow[{0, 7, 7, 7}], 1/10, 3]", "TimeValue[AnnuityDue[7, 3], 1/10, 0] == TimeValue[Cashflow[{7, 7, 7}], 1/10, 0]"])
        .examples(&[("TimeValue[1331, 1/10, -3]", "1000"), ("TimeValue[1000, Quantity[10, \"%\"], 3]", "1331"), ("TimeValue[Annuity[1000, 10], 0.05, 0]", "7721.734929184813"), ("TimeValue[Annuity[200, 6, 1/12], EffectiveInterest[0.06, 1/12], 6]", "17281.77113966617"),
            ("TimeValue[Cashflow[{-100, 60, 72}], 1/5, 0]", "0"), ("TimeValue[Cashflow[{{0, -100}, {2, 144}}], 1/5]", "0"), ("TimeValue[Annuity[50, Infinity], 1/20]", "1000"), ("TimeValue[Annuity[{50, {0, 1000}}, 10], 1/20]", "1000"), ("TimeValue[Annuity[100, 12], 0]", "1200"), ("TimeValue[Annuity[50, Infinity], 0]", "refused above 0"), ("TimeValue[x, r, 2]", "x (1 + r)^2")]),
    Entry::run("LoanBalance[loan: PriceAmount, rate: PricePercent, years: Number, after: Number] -> Any", "what is still owed after some years of a loan with equal monthly payments", Exact, worth::loan_left).cite("the definition: interest is added every month and the payment taken off; added up month by month in Python with fractions")
        .ask(&["(how much is left|left|still owed|how much is still owed|what is left|what is still owed|how much do i still owe|how much do i owe|what do i still owe|remaining balance|remaining debt|balance|outstanding balance|debt left) [(of|on|from)] [(a|the|my)] [(loan|mortgage)] [(of|for)] {loan} at {rate} [interest] (over|for) {years} years after {after} years", "(how much do i still owe|what do i still owe|how much do i owe|how much is left|left|still owed) on (a|the|my) {loan} (loan|mortgage) at {rate} [interest] (over|for) {years} years after {after} years", "[a] (loan|mortgage) of {loan} at {rate} [interest] (over|for) {years} years [(,|:)] (how much is left|what is left|what is still owed|how much is still owed|balance|remaining balance|remaining debt) after {after} years"])
        .examples(&[("how much is left of a loan of 180000 at 3.6% over 25 years after 10 years", "{\"still owed\" -> 12653523/100, \"paid back\" -> 5346477/100, \"interest paid until then\" -> 5583182/100, \"a month\" -> 91080/100}"), ("LoanBalance[1200, Quantity[0, \"%\"], 1, 1/2]", "{\"still owed\" -> 600, \"paid back\" -> 600, \"interest paid until then\" -> 0, \"a month\" -> 100}"), ("LoanBalance[1200, Quantity[5, \"%\"], 1, 2]", "refused before that")]),
    Entry::run("MonthlySaving[monthly: PriceAmount, years: Number, rate: PricePercent] -> Any", "what comes together when the same amount is saved every month", Exact, worth::saved).cite("the definition: interest is added every month; added up month by month in Python with fractions")
        .ask(&["[(save|saving|savings of|pay in|invest|investing|deposit)] {monthly} (a|every|each|per) month (for|over) {years} years (at|with) {rate} [interest]"])
        .examples(&[("100 a month for 20 years at 4%", "{\"in the end\" -> 3667746/100, \"paid in\" -> 24000, \"interest\" -> 1267746/100}"), ("MonthlySaving[100, 1, Quantity[0, \"%\"]]", "{\"in the end\" -> 1200, \"paid in\" -> 1200, \"interest\" -> 0}")]),
    Entry::run("RateToGrow[times: GrowthFactor, years: Number] -> Any", "the yearly rate at which money becomes so many times as much in a given time", Machine, worth::rate_for).cite("the definition: (1 + r)^t = f")
        .ask(&["[(what|which)] (interest rate|rate|interest|growth rate|return|yearly rate|annual rate) [(is needed|do i need|is required|needed|required)] to {times} [(my|your|the)] [(money|an investment|savings|capital)] in {years} years", "at (what|which) (rate|interest rate) (does|do|will|would) [(my|the)] money {times} in {years} years", "(what|which) (rate|interest rate|interest) {times} (money|my money|an investment|savings) in {years} years"])
        .examples(&[("interest rate to double money in 9 years", "Quantity[8006/1000, \"%\"]"), ("RateToGrow[2, 1]", "Quantity[100, \"%\"]"), ("RateToGrow[2, 0]", "refused a time")]),
    Entry::run("RateBetween[from: PriceAmount, to: PriceAmount, years: Number] -> Any", "the yearly rate at which one amount becomes another", Machine, worth::rate_between).cite("the definition: (1 + r)^t = f")
        .ask(&["[(what|which)] (interest rate|rate|interest|growth rate|return|yearly rate|annual rate) [(is needed|do i need|is required|needed|required)] to (turn|grow) {from} (into|to) {to} in {years} years", "[(what is the|the|an)] (average|mean) [(annual|yearly)] growth [rate] [(per|a)] [year] from {from} to {to} (in|over) {years} years"])
        .examples(&[("what interest rate is needed to turn 1000 into 1210 in 2 years", "Quantity[10, \"%\"]"), ("average growth per year from 1000 to 1210 in 2 years", "Quantity[10, \"%\"]"), ("RateBetween[10, 5, 1]", "refused more than the first")]),
    Entry::run("TimeToGrow[from: PriceAmount, to: PriceAmount, rate: PricePercent] -> Any", "how long an amount needs to become another one", Machine, worth::time_between).cite("the definition: (1 + r)^t = f")
        .ask(&["(how long|how many years|time) (to turn|does it take to turn|until|does it take for|for|will it take for|to grow) {from} (into|to become|becomes|to grow to|to reach|is|to) {to} (at|with) {rate} [interest]"])
        .examples(&[("how long to turn 1000 into 1500 at 5%", "Quantity[831/100, \"years\"]"), ("TimeToGrow[1000, 1210, Quantity[10, \"%\"]]", "Quantity[2, \"years\"]"), ("TimeToGrow[1000, 1500, Quantity[0, \"%\"]]", "refused never grows")]),
    Entry::run("AverageCost[bought: SharesBought] -> Any", "what each piece cost on average when they were bought at several prices", Exact, worth::average_cost).cite(COUNTED)
        .ask(&["(average cost|average price|average purchase price|cost basis|average cost per share|average share price) [(of|for|if|when)] [(i bought|i buy|buying)] {bought}", "[i] (bought|buy) {bought} [(,|;)] [what is] [(my|the)] (average cost|average price|cost basis)"])
        .examples(&[("average cost of 10 shares at 20 and 30 shares at 28", "{\"each on average\" -> 26, \"in all\" -> 1040, \"pieces\" -> 40}"), ("AverageCost[{{1, Quantity[5, \"$\"]}, {1, 5}}]", "refused two currencies")]),
    Entry::run("GainInPercent[bought: PriceAmount, sold: PriceAmount] -> Any", "gain or loss in percent of what was paid", Exact, worth::gain).cite(COUNTED)
        .ask(&["[(shares|stock|it|i)] (bought|buy) (at|for) {bought} [(,|and|,and|, and)] [(i|it was)] (sold|sell) (at|for) {sold} [(,|:|;)] [(what is the|what is my|what was the|what)] (gain|profit|return|loss|gain or loss) (in percent|in %|as a percentage|percent|percentage)", "(gain|profit|return|loss) (in percent|in %|as a percentage|percentage) (if|when|for something|of something|) bought (at|for) {bought} and sold (at|for) {sold}", "percentage (gain|profit|return|loss) [(if|when)] bought (at|for) {bought} and sold (at|for) {sold}"])
        .examples(&[("bought at 80 sold at 92, gain in percent", "{\"gain in percent\" -> Quantity[15, \"%\"], \"gain\" -> 12}"), ("bought for 50 and sold for 40, loss in percent", "{\"loss in percent\" -> Quantity[20, \"%\"], \"loss\" -> 10}"), ("GainInPercent[0, 5]", "refused above 0")]),

    // ---------- coins ----------
    Entry::run("CoinsInAmount[coin: CoinOrNote, amount: CurrencyAmount] -> Integer", "how many coins or notes of one sort make an amount", Exact, pay::coins).cite(COUNTED)
        .ask(&["how many {coin} (in|are in|make|make up|for|is|are|to make) {amount}"])
        .examples(&[("how many quarters in $10", "40"), ("how many 20p coins in 5 pounds", "25"), ("how many nickels are in 1.02 dollars", "20"), ("CoinsInAmount[Quantity[1/4, \"$\"], Quantity[5, \"EUR\"]]", "refused two currencies")]),
    Entry::run("CoinsWorth[coins: CoinHeap] -> PriceAmount", "what several coins are worth together", Exact, pay::heap).cite("31 U.S. Code § 5112; the examples were added up by hand")
        .ask(&["how much (money|) (is|are) {coins} worth", "value of {coins}", "{coins} (is how much|are how much|worth)"])
        .examples(&[("how much is 3 quarters 2 dimes and 4 pennies", "Quantity[99/100, \"$\"]"), ("value of 2 quarters, 3 nickels", "Quantity[65/100, \"$\"]")]),

    // ---------- waits for a reader from the field ----------
    Entry::run("BondPrice[coupon: PricePercent, years: Number, yield: PricePercent, face: PriceAmount = 100, payments: Integer = 1] -> Any", "what the payments of a bond are worth at a yield", Machine, finance::bond).cite("Hull, Options, Futures, and Other Derivatives, chapter 4").expert(MONEY)
        .ask(&["(bond price|price of a bond|value of a bond) (with|) (a|) {coupon} coupon {years} years at {yield}", "(bond price|price of a bond|value of a bond) & coupon {coupon} & (maturity|over|for|) {years} years & (yield|at a yield of) {yield}"])
        .examples(&[("bond price 5% coupon 10 years at 4%", "10811/100"), ("BondPrice[Quantity[6, \"%\"], 2, Quantity[676/100, \"%\"], 100, 2]", "9860/100"), ("BondPrice[Quantity[5, \"%\"], 1/2, Quantity[4, \"%\"]]", "refused whole number of payments")]),
    Entry::run("FinancialBond[bond: List, market: List] -> Any", "the price of a bond from FaceValue, Coupon, Maturity, CouponInterval, InterestRate and Settlement", Machine, finance::named_bond).cite("Hull, Options, Futures, and Other Derivatives, chapter 4").expert(MONEY)
        .examples(&[("FinancialBond[{\"FaceValue\" -> 1000, \"Coupon\" -> 0.05, \"Maturity\" -> 10, \"CouponInterval\" -> 1}, {\"InterestRate\" -> 0.04, \"Settlement\" -> 0}]", "1081.10895779355"), ("FinancialBond[{\"FaceValue\" -> 1000}, {\"InterestRate\" -> 0.04}]", "refused missing")]),
    Entry::run("FinancialDerivative[contract: List, terms: List, market: List] -> Any", "the price of a European call or put by Black and Scholes", Machine, finance::named_option).cite("Hull, Options, Futures, and Other Derivatives").expert(MONEY)
        .examples(&[("FinancialDerivative[{\"European\", \"Call\"}, {\"StrikePrice\" -> 52, \"Expiration\" -> 0.5}, {\"InterestRate\" -> 0.04, \"Volatility\" -> 0.3, \"CurrentPrice\" -> 50}]", "3.796744662753987"), ("FinancialDerivative[{\"American\", \"Put\"}, {}, {}]", "refused Only the European")]),
    Entry::run("OptionPrice[stock: PriceAmount, strike: PriceAmount, years: Number, rate: PricePercent, volatility: PricePercent] -> Any", "call and put by Black and Scholes", Machine, finance::option).cite("Hull, Options, Futures, and Other Derivatives, example 15.6").expert(MONEY)
        .ask(&["(option value|option price|call option|black scholes) & (stock|spot|share price) {stock} & strike {strike} & {years} (year|years) & (volatility|vol) {volatility} & (rate|interest rate|interest) {rate}", "(option value|option price|call option|black scholes) & (stock|spot|share price) {stock} & strike {strike} & {years} (year|years) {volatility} (volatility|vol) & (rate|interest rate|interest) {rate}"])
        .examples(&[("OptionPrice[42, 40, 1/2, Quantity[10, \"%\"], Quantity[20, \"%\"]]", "{\"call\" -> 476/100, \"put\" -> 81/100}"), ("OptionPrice[42, 0, 1/2, Quantity[10, \"%\"], Quantity[20, \"%\"]]", "refused above 0")]),
    Entry::run("SavingsWithdrawal[savings: PriceAmount, rate: PricePercent, years: Integer] -> Any", "how much can be taken from savings every year until they are used up", Machine, finance::savings).cite("the formula of an annuity that is paid at the end of the year").expert(MONEY)
        .ask(&["(can i live|could i live|live) {years} years on {savings} (at|with) {rate} (interest|)", "how much can i withdraw (a year|every year|yearly|) from {savings} (for|over) {years} years at {rate}"])
        .examples(&[("SavingsWithdrawal[500000, Quantity[4, \"%\"], 25]", "{\"a year\" -> 3200598/100, \"a month\" -> 266717/100}"), ("SavingsWithdrawal[500000, Quantity[0, \"%\"], 25]", "{\"a year\" -> 20000, \"a month\" -> 166667/100}"), ("SavingsWithdrawal[500000, Quantity[4, \"%\"], 0]", "refused whole number of years")]),
    Entry::planned("IncomeTax[income: PriceAmount, place: Words] -> Any", "the tax on an income. Every country has rules of its own that change every year, so its tables need a person who keeps them every year, and nobody does yet")
        .ask(&["income tax on {income} in {place}", "(tax|taxes) on (a salary of|an income of) {income} in {place}"]),
]);
