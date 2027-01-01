//! Tables that somebody brings: which rows, which columns, in which order, put together by group, joined, checked, drawn. A question
//! beside a pasted table is held against the columns and values that the table has, and every step says how many rows it kept.
//!
//! Typical questions, each with a table below: average price by city | rows with age above 30 | sort by date | how many are missing
//! Truth: Python `csv`, `statistics` and `sorted` on the same tables; laws: the groups together have all rows
//! Traps: a row without a value is neither above 30 nor below it; the standard deviation is that of a sample; equal rows at the end
//! of a top 5; "price by city" does not say which figure; units in headings; two columns with the same value in them
//! Later: example tables (a person has to read the licences first), a glossary of mathematical words, SQL as another spelling
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::{Exact, Machine, Sampled}, Entry};
mod across;
mod ask;
mod base;
mod chart;
mod read;
mod rows;
mod stat;
mod sum;
mod words;

const PYTHON: &str = "Python 3 documentation, csv and statistics";

pub const AREA: Area = Area::new("tables", "Tables", &[
    Entry::kind("TableQuestion", "what somebody wants to know about a table", |e| e.as_str().is_some()).samples(&[("average price by city", "\"average price by city\"")]),
    Entry::kind("PastedTable", "the text of a table", |e| e.as_str().is_some()).said(read::text_said).samples(&[("a,n", "\"a,n\"")]),
    Entry::kind("SomeTable", "a table with named columns", |e| quod_area::tables::Table::of(e).is_some()).samples(&[("", "Tabular[{\"a\" -> {3, 1, 5}, \"b\" -> {\"x\", \"y\", \"x\"}}]"), ("", "Tabular[{\"b\" -> {\"y\", \"z\"}, \"a\" -> {2, Missing[]}}]")]),
    Entry::kind("StatisticName", "mean, sum, median, smallest, largest, count, different, most frequent, standard deviation, range, a quartile, missing or share", |e| e.as_str().is_some()).read(read::statistic).samples(&[("mean", "\"mean\""), ("average", "\"mean\""), ("number", "\"count\"")]),
    Entry::kind("ColumnName", "the name of a column, or nothing", |e| e.as_str().is_some()).samples(&[("", "\"a\""), ("", "\"b\"")]),
    Entry::kind("ColumnNames", "the name of a column, or a list of names", |e| e.as_str().is_some() || e.args_of("List").is_some_and(|l| l.iter().all(|x| x.as_str().is_some()))).samples(&[("", "{\"b\"}"), ("", "\"a\""), ("", "{\"a\", \"b\"}")]),
    Entry::kind("DownOrUp", "whether the largest comes first, for each column", |e| { let one = |e: &quod_expr::Expr| e.is_sym("True") || e.is_sym("False"); one(e) || e.args_of("List").is_some_and(|l| l.iter().all(one)) }).samples(&[("", "False"), ("", "True")]),
    Entry::kind("RowTest", "a test of a row, such as {\"age\", \">\", 30}", |e| e.args_of("List").is_some_and(|l| l.len() > 1)).samples(&[("", "{\"a\", \">\", 0}"), ("", "{\"b\", \"=\", \"x\"}")]),
    Entry::kind("FigureList", "what to work out, each a statistic and a column: {{\"mean\", \"pay\"}, {\"count\", \"rows\"}}", |e| e.args_of("List").is_some_and(|l| !l.is_empty() && l.iter().all(quod_expr::Expr::is_list))).samples(&[("", "{{\"mean\", \"a\"}, {\"count\", \"rows\"}}")]),
    Entry::kind("JoinBy", "the column in which two tables agree, or \"id\" -> \"number\" for two names of it", |e| e.as_str().is_some() || e.args_of("Rule").is_some() || e.is_list()).samples(&[("", "{}"), ("", "\"b\"")]),
    Entry::kind("NamedNumbers", "names with a number each, such as paris 3, rome 4, paris 5", read::is_pairs).read(read::pairs).said(read::said).samples(&[("paris 3, rome 4", "{\"paris\" -> 3, \"rome\" -> 4}")]),
    Entry::run("TabularQuestion[question: TableQuestion, table: PastedTable] -> Any", "the answer to a line that stands above or below a pasted table, such as average price by city, rows with age above 30, sort by date, how many are missing", Machine, ask::question).cite(PYTHON).cards(&[("How the columns were read", "ColumnTypes[SemanticImportString[table]]"), ("In a chart", "FiguresChart[#]")]).pasted(ask::pasted)
        .examples(&[
            ("TabularQuestion[\"average pay by city\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"city\" -> {\"Rome\", \"Oslo\", \"Paris\"}, \"mean of pay\" -> {35.5, 25, 38}}]"),
            ("TabularQuestion[\"rows with age above 30\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"name\" -> {\"Ann\", \"Dora\"}, \"city\" -> {\"Rome\", \"Paris\"}, \"age\" -> {34, 45}, \"pay\" -> {30, 38}}]"),
            ("TabularQuestion[\"sort by age\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"name\" -> {\"Bob\", \"Ann\", \"Dora\", \"Cid\"}, \"city\" -> {\"Oslo\", \"Rome\", \"Paris\", \"Rome\"}, \"age\" -> {28, 34, 45, Missing[]}, \"pay\" -> {25, 30, 38, 41}}]"),
            ("TabularQuestion[\"how many are missing\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"column\" -> {\"name\", \"city\", \"age\", \"pay\"}, \"missing\" -> {0, 0, 1, 0}, \"part of all rows\" -> {Quantity[0., \"%\"], Quantity[0., \"%\"], Quantity[25., \"%\"], Quantity[0., \"%\"]}}]"),
            ("TabularQuestion[\"people with more than 35 in pay\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"name\" -> {\"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Paris\"}, \"age\" -> {Missing[], 45}, \"pay\" -> {41, 38}}]"),
            ("TabularQuestion[\"what is Dora's pay\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "38"),
            ("TabularQuestion[\"How many people are older than 30?\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "2"),
            ("TabularQuestion[\"who is the oldest\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"name\" -> {\"Dora\"}, \"city\" -> {\"Paris\"}, \"age\" -> {45}, \"pay\" -> {38}}]"),
            ("TabularQuestion[\"top 2 by pay\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"name\" -> {\"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Paris\"}, \"age\" -> {Missing[], 45}, \"pay\" -> {41, 38}}]"),
            ("TabularQuestion[\"total pay\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "134"),
            ("TabularQuestion[\"average and highest pay\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"mean of pay\" -> {33.5}, \"largest of pay\" -> {41}}]"),
            ("TabularQuestion[\"average pay of people from Rome\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "35.5"),
            ("TabularQuestion[\"pay of Dora\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "38"),
            ("TabularQuestion[\"rows where city is Rome or Oslo\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\"}, \"age\" -> {34, 28, Missing[]}, \"pay\" -> {30, 25, 41}}]"),
            ("TabularQuestion[\"age between 28 and 40\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"name\" -> {\"Ann\", \"Bob\"}, \"city\" -> {\"Rome\", \"Oslo\"}, \"age\" -> {34, 28}, \"pay\" -> {30, 25}}]"),
            ("TabularQuestion[\"rows with missing age\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"name\" -> {\"Cid\"}, \"city\" -> {\"Rome\"}, \"age\" -> {Missing[]}, \"pay\" -> {41}}]"),
            ("TabularQuestion[\"names and pay sorted by pay descending\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"name\" -> {\"Cid\", \"Dora\", \"Ann\", \"Bob\"}, \"pay\" -> {41, 38, 30, 25}}]"),
            ("TabularQuestion[\"number of people per city\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"city\" -> {\"Rome\", \"Oslo\", \"Paris\"}, \"rows\" -> {2, 1, 1}}]"),
            ("TabularQuestion[\"which city has the highest total pay\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"city\" -> {\"Rome\"}, \"sum of pay\" -> {71}}]"),
            ("TabularQuestion[\"how many different cities\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "3"),
            ("TabularQuestion[\"list of cities\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}}]"),
            ("TabularQuestion[\"unique cities\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"city\" -> {\"Rome\", \"Oslo\", \"Paris\"}}]"),
            ("TabularQuestion[\"what percentage of people are from Rome\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Quantity[50., \"%\"]"),
            ("TabularQuestion[\"yearly = pay * 12\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}, \"yearly\" -> {360, 300, 492, 456}}]"),
            ("TabularQuestion[\"rows with age above 30, then average pay\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "34"),
            ("TabularQuestion[\"weighted average of grade by credits\", \"grade,credits\\n1.3,6\\n2.0,3\\n3.7,9\"]", "2.6166666666666667"), ("TabularQuestion[\"average per student\", \"name,math,physics\\nAnn,80,90\\nBob,70,60\"]", "Tabular[{\"name\" -> {\"Ann\", \"Bob\"}, \"math\" -> {80, 70}, \"physics\" -> {90, 60}, \"mean\" -> {85, 65}}]"),
            ("TabularQuestion[\"what percent of total is each\", \"party,votes\\nA,120\\nB,60\\nC,20\"]", "Tabular[{\"party\" -> {\"A\", \"B\", \"C\"}, \"share of votes\" -> {Quantity[60., \"%\"], Quantity[30., \"%\"], Quantity[10., \"%\"]}}]"),
            ("TabularQuestion[\"difference between before and after\", \"name,before,after\\nAnn,80,75\\nBob,90,92\"]", "Tabular[{\"name\" -> {\"Ann\", \"Bob\"}, \"before\" -> {80, 90}, \"after\" -> {75, 92}, \"after - before\" -> {-5, 2}}]"),
            ("TabularQuestion[\"who scored the fewest goals\", \"player,goals\\nKim,5\\nLee,8\\nJoe,2\"]", "Tabular[{\"player\" -> {\"Joe\"}, \"goals\" -> {2}}]"), ("TabularQuestion[\"who is the oldest\", \"name,birthday\\nAnn,3/4/2010\\nBob,12/11/2009\"]", "refused can be read with the day first"),
            ("TabularQuestion[\"pivot\", \"region,quarter,sales\\nN,Q1,10\\nN,Q2,20\\nS,Q1,5\\nS,Q2,7\"]", "Tabular[{\"region\" -> {\"N\", \"S\"}, \"Q1\" -> {10, 5}, \"Q2\" -> {20, 7}}]"), ("TabularQuestion[\"weighted average\", \"grade,credits\\n1.5,2\\n3,1\"]", "2"),
            ("TabularQuestion[\"group by a and average n\", \"a,n\\nx,3\\ny,8\\nx,1\"]", "Tabular[{\"a\" -> {\"x\", \"y\"}, \"mean of n\" -> {2, 8}}]"),
            ("TabularQuestion[\"total amount per month\", \"date,amount\\n01/02/2024,10\\n03/04/2024,20\"]", "refused day first or with the month first"), ("TabularQuestion[\"total amount per month, day first\", \"date,amount\\n01/02/2024,10\\n03/04/2024,20\"]", "Tabular[{\"month\" -> {\"2024-02\", \"2024-04\"}, \"sum of amount\" -> {10, 20}}]"),
            ("TabularQuestion[\"rename pay to wage\", \"a,pay\\nx,3\\ny,8\"]", "Tabular[{\"a\" -> {\"x\", \"y\"}, \"wage\" -> {3, 8}}]"),
            ("TabularQuestion[\"sales by month\", \"day,sales\\n2024-01-05,10\\n2024-01-20,30\\n2024-02-03,5\"]", "Tabular[{\"month\" -> {\"2024-01\", \"2024-02\"}, \"sum of sales\" -> {40, 5}, \"mean of sales\" -> {20, 5}}]"),
            ("TabularQuestion[\"pivot of total n by a and b\", \"a,b,n\\nx,u,3\\ny,v,8\\nx,u,1\"]", "Tabular[{\"a\" -> {\"x\", \"y\"}, \"u\" -> {4, Missing[]}, \"v\" -> {Missing[], 8}}]"),
            ("TabularQuestion[\"join by id\", \"id,name\\n1,Ann\\n2,Bob\\n\\nid,pay\\n1,30\\n3,25\"]", "Tabular[{\"id\" -> {1}, \"name\" -> {\"Ann\"}, \"pay\" -> {30}}]"),
            ("TabularQuestion[\"sort by n descending\", \"a,n\\nx,3\\ny,8\"]", "Tabular[{\"a\" -> {\"y\", \"x\"}, \"n\" -> {8, 3}}]"),
            ("TabularQuestion[\"bar chart of total n by a\", \"a,n\\nx,3\\ny,8\\nx,1\"]", "Chart[Tabular[{\"a\" -> {\"x\", \"y\"}, \"sum of n\" -> {4, 8}}], {\"x\" -> \"a\", \"y\" -> \"sum of n\"}, {\"bars\"}, {\"title\" -> \"sum of n by a\"}]"),
            ("TabularQuestion[\"csv to json\", \"a,n\\nx,3\"]", "\"[\\n  {\\\"a\\\":\\\"x\\\",\\\"n\\\":3}\\n]\""),
            ("TabularQuestion[\"to markdown\", \"a,n\\nx,3\"]", "\"| a | n |\\n|---|--:|\\n| x | 3 |\\n\""),
            ("TabularQuestion[\"decimal comma\", \"a;n\\nx;3,125\\ny;4,125\"]", "Tabular[{\"a\" -> {\"x\", \"y\"}, \"n\" -> {3.125, 4.125}}]"),
            ("TabularQuestion[\"paint it blue\", \"a,n\\nx,3\"]", "refused does not say what to do"),
            ("TabularQuestion[\"average of weight\", \"a,n\\nx,3\"]", "refused no column weight"),
            ("TabularQuestion[\"rows with age above Rome\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "refused a number is needed"),
            ("TabularQuestion[\"average pay by age and shoe size\", \"name,city,age,pay\\nAnn,Rome,34,30\\nBob,Oslo,28,25\\nCid,Rome,,41\\nDora,Paris,45,38\"]", "refused does not say what to do"),
        ]),
    Entry::run("ColumnTypes[t: SomeTable] -> Tabular", "how each column of a table was read, how many values it has and how many are missing", Exact, stat::types).cite("Codd, A Relational Model of Data for Large Shared Data Banks (1970)").laws(&["Total[TableColumn[ColumnTypes[t], \"values\"]] + Total[TableColumn[ColumnTypes[t], \"missing\"]] == Length[t] Length[ColumnTypes[t]]"])
        .examples(&[("ColumnTypes[Tabular[{\"a\" -> {1, Missing[]}, \"b\" -> {\"x\", \"y\"}, \"m\" -> {Quantity[3, \"kg\"], Quantity[4, \"kg\"]}}]]", "Tabular[{\"column\" -> {\"a\", \"b\", \"m\"}, \"read as\" -> {\"numbers\", \"text\", \"numbers in kg\"}, \"values\" -> {1, 2, 2}, \"missing\" -> {1, 0, 0}, \"first value\" -> {\"1\", \"x\", \"3\"}}]")]),
    Entry::run("TabularSummary[t: SomeTable] -> Tabular", "number, smallest, mean, median, largest, sum and standard deviation of every column of numbers", Machine, stat::summary).cite(PYTHON)
        .examples(&[("TabularSummary[Tabular[{\"a\" -> {1, 2, 4, Missing[], 9}, \"b\" -> {\"x\", \"y\", \"z\", \"x\", \"x\"}}]]", "Tabular[{\"column\" -> {\"a\"}, \"values\" -> {4}, \"smallest\" -> {1}, \"mean\" -> {4}, \"median\" -> {3}, \"largest\" -> {9}, \"sum\" -> {16}, \"standard deviation\" -> {3.559026084010437}}]"), ("TabularSummary[Tabular[{\"b\" -> {\"x\"}}]]", "refused no column of numbers")]),
    Entry::run("TextSummary[t: SomeTable] -> Tabular", "how many different texts each column of text has, and which is the most frequent", Exact, stat::words).cite("Python 3 documentation, collections.Counter")
        .examples(&[("TextSummary[Tabular[{\"b\" -> {\"x\", \"y\", \"x\", Missing[]}}]]", "Tabular[{\"column\" -> {\"b\"}, \"different\" -> {2}, \"most frequent\" -> {\"x\"}, \"times\" -> {2}}]")]),
    Entry::run("TabularSort[t: SomeTable, by: ColumnNames, Descending -> DownOrUp = False] -> Tabular", "the rows of a table in the order of one or several columns; rows without a value there come last", Exact, rows::sort).cite("Python 3 documentation, sorted")
        .examples(&[
            ("TabularSort[Tabular[{\"c\" -> {\"x\", \"y\", \"z\", \"w\"}, \"n\" -> {3, Missing[], 1, 3}}], \"n\"]", "Tabular[{\"c\" -> {\"z\", \"x\", \"w\", \"y\"}, \"n\" -> {1, 3, 3, Missing[]}}]"), ("TabularSort[Tabular[{\"c\" -> {\"x\", \"y\", \"z\", \"w\"}, \"n\" -> {3, Missing[], 1, 3}}], \"n\", Descending -> True]", "Tabular[{\"c\" -> {\"x\", \"w\", \"z\", \"y\"}, \"n\" -> {3, 3, 1, Missing[]}}]"),
            ("TabularSort[Tabular[{\"d\" -> {DateObject[{2024, 5, 1}], DateObject[{2023, 6, 1}]}}], \"d\"]", "Tabular[{\"d\" -> {DateObject[{2023, 6, 1}], DateObject[{2024, 5, 1}]}}]"), ("TabularSort[Tabular[{\"d\" -> {\"b\", \"a\"}}], \"d\"]", "Tabular[{\"d\" -> {\"a\", \"b\"}}]"), ("TabularSort[Tabular[{\"d\" -> {1}}], \"e\"]", "refused no column e"),
            ("TabularSort[Tabular[{\"c\" -> {\"x\", \"y\", \"x\"}, \"n\" -> {3, 1, 8}}], {\"c\", \"n\"}, Descending -> {False, True}]", "Tabular[{\"c\" -> {\"x\", \"x\", \"y\"}, \"n\" -> {8, 3, 1}}]"),
        ]),
    Entry::run("TabularStatistic[t: SomeTable, what: StatisticName, column: ColumnName = \"\", by: ColumnNames = \"\"] -> Any", "one statistic of a column, for all rows or for each value of another column", Machine, stat::one).cite(PYTHON)
        .examples(&[
            ("TabularStatistic[Tabular[{\"m\" -> {Quantity[3, \"kg\"], Quantity[4, \"kg\"], Missing[]}}], \"mean\", \"m\"]", "Quantity[3.5, \"kg\"]"), ("TabularStatistic[Tabular[{\"a\" -> {1, 2, 4, 9}}], \"standard deviation\"]", "3.559026084010437"), ("TabularStatistic[Tabular[{\"a\" -> {1, 2, 4, 9}}], \"median\", \"a\"]", "3"),
            ("TabularStatistic[Tabular[{\"g\" -> {\"x\", \"y\", \"x\"}, \"a\" -> {1, 2, 4}}], \"sum\", \"a\", \"g\"]", "Tabular[{\"g\" -> {\"x\", \"y\"}, \"sum of a\" -> {5, 2}}]"), ("TabularStatistic[Tabular[{\"g\" -> {\"x\", \"y\", \"x\"}}], \"count\", \"rows\", \"g\"]", "Tabular[{\"g\" -> {\"x\", \"y\"}, \"rows\" -> {2, 1}}]"),
            ("TabularStatistic[Tabular[{\"a\" -> {0.1, 0.2, 0.3}}], \"mean\", \"a\"]", "0.2"),
            ("TabularStatistic[Tabular[{\"a\" -> {1}}], \"mood\", \"a\"]", "refused none of the statistics"), ("TabularStatistic[Tabular[{\"a\" -> {1}, \"b\" -> {2}}], \"mean\"]", "refused Say of which column"),
            ("TabularStatistic[Tabular[{\"a\" -> {1, 2, 4, 9, 4}}], \"most frequent\", \"a\"]", "4"),
            ("TabularStatistic[Tabular[{\"a\" -> {1, 2, 4, 9, 5}}], \"first quartile\", \"a\"]", "2"),
            ("TabularStatistic[Tabular[{\"g\" -> {\"x\", \"y\", \"x\"}, \"a\" -> {1, 2, 5}}], \"share\", \"a\", \"g\"]", "Tabular[{\"g\" -> {\"x\", \"y\"}, \"share of a\" -> {Quantity[75., \"%\"], Quantity[25., \"%\"]}}]"),
        ]),
    Entry::run("TabularChart[t: SomeTable, y: ColumnName = \"\", x: ColumnName = \"\", kind: ColumnName = \"\"] -> Any", "a chart of one column against another; what is left out is chosen by what the columns hold", Machine, chart::chart)
        .examples(&[
            ("Drop[Apply[List, TabularChart[Tabular[{\"city\" -> {\"Rome\", \"Oslo\"}, \"rain\" -> {3, 8}}]]], 1]", "{{\"x\" -> \"city\", \"y\" -> \"rain\"}, {\"bars\"}, {\"title\" -> \"rain by city\"}}"),
            ("Drop[Apply[List, TabularChart[Tabular[{\"t\" -> {1, 2, 5}, \"a\" -> {3, 8, 2}, \"b\" -> {1, 1, 2}}], \"b\", \"t\", \"line\"]], 1]", "{{\"x\" -> \"t\", \"y\" -> \"b\"}, {\"line\"}, {\"title\" -> \"b by t\"}}"),
            ("Part[TabularChart[Tabular[{\"day\" -> {DateObject[{2024, 1, 1}], DateObject[{2024, 1, 2}], DateObject[{2024, 1, 5}]}, \"a\" -> {3, 8, 2}}]], 1]", "Tabular[{\"day\" -> {DateObject[{2024, 1, 1}], DateObject[{2024, 1, 2}], DateObject[{2024, 1, 5}]}, \"a\" -> {3, 8, 2}}]"),
            ("TabularChart[Tabular[{\"b\" -> {\"x\"}}]]", "refused no column of numbers"),
            ("Head[TabularChart[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], \"pay\", \"\", \"histogram\"]]", "Histogram"),
            ("Head[TabularChart[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], \"pay\", \"city\", \"box\"]]", "BoxWhiskerChart"),
            ("TabularChart[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], \"pay\", \"city\", \"pie\"]", "refused stands in several rows"),
        ]),
    Entry::run("SelectRows[t: SomeTable, test: RowTest] -> Tabular", "the rows for which a test holds, such as {\"age\", \">\", 30}; how many are kept and dropped is said", Exact, rows::select).cite(PYTHON).laws(&["Length[SelectRows[t, test]] <= Length[t]"])
        .examples(&[
            ("SelectRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"age\", \">\", 30}]", "Tabular[{\"name\" -> {\"Ann\", \"Dora\"}, \"city\" -> {\"Rome\", \"Paris\"}, \"age\" -> {34, 45}, \"pay\" -> {30, 38}}]"),
            ("SelectRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"or\", {\"city\", \"=\", \"oslo\"}, {\"pay\", \">=\", 41}}]", "Tabular[{\"name\" -> {\"Bob\", \"Cid\"}, \"city\" -> {\"Oslo\", \"Rome\"}, \"age\" -> {28, Missing[]}, \"pay\" -> {25, 41}}]"),
            ("SelectRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"not\", {\"city\", \"in\", {\"Rome\", \"Paris\"}}}]", "Tabular[{\"name\" -> {\"Bob\"}, \"city\" -> {\"Oslo\"}, \"age\" -> {28}, \"pay\" -> {25}}]"),
            ("SelectRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"name\", \"begins with\", \"a\"}]", "Tabular[{\"name\" -> {\"Ann\"}, \"city\" -> {\"Rome\"}, \"age\" -> {34}, \"pay\" -> {30}}]"),
            ("SelectRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"age\", \"missing\"}]", "Tabular[{\"name\" -> {\"Cid\"}, \"city\" -> {\"Rome\"}, \"age\" -> {Missing[]}, \"pay\" -> {41}}]"),
            ("SelectRows[Tabular[{\"d\" -> {DateObject[{2024, 3, 5}], DateObject[{2023, 1, 1}]}}], {\"d\", \"=\", 2024}]", "Tabular[{\"d\" -> {DateObject[{2024, 3, 5}]}}]"),
            ("SelectRows[Tabular[{\"m\" -> {Quantity[3, \"kg\"], Quantity[5, \"kg\"]}}], {\"m\", \">\", Quantity[4000, \"g\"]}]", "Tabular[{\"m\" -> {Quantity[5, \"kg\"]}}]"),
            ("SelectRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"city\", \">\", 3}]", "refused needs numbers or dates"),
        ]),
    Entry::run("PartOfRows[t: SomeTable, test: RowTest] -> Quantity", "which part of the rows passes a test, in percent", Machine, rows::part).cite(PYTHON)
        .examples(&[
            ("PartOfRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"city\", \"=\", \"Rome\"}]", "Quantity[50., \"%\"]"),
            ("PartOfRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"age\", \">\", 40}]", "Quantity[33.333333333333336, \"%\"]"),
        ]),
    Entry::run("TopRows[t: SomeTable, by: ColumnNames, n: Integer = 1, small: Truth = False, within: ColumnNames = {}] -> Tabular", "the rows with the largest or smallest values of a column; rows that are equal to the last one come too; with a column behind it, for each value of that", Exact, rows::top).cite("Python 3 documentation, heapq.nlargest")
        .examples(&[
            ("TopRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], \"pay\", 2]", "Tabular[{\"name\" -> {\"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Paris\"}, \"age\" -> {Missing[], 45}, \"pay\" -> {41, 38}}]"),
            ("TopRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], \"age\", 1, True]", "Tabular[{\"name\" -> {\"Bob\"}, \"city\" -> {\"Oslo\"}, \"age\" -> {28}, \"pay\" -> {25}}]"),
            ("TopRows[Tabular[{\"n\" -> {3, 5, 5}}], \"n\"]", "Tabular[{\"n\" -> {5, 5}}]"),
            ("TopRows[Tabular[{\"g\" -> {\"x\", \"y\", \"x\"}, \"n\" -> {3, 5, 7}}], \"n\", 1, False, \"g\"]", "Tabular[{\"g\" -> {\"x\", \"y\"}, \"n\" -> {7, 5}}]"), ("TopRows[Tabular[{\"g\" -> {\"x\"}}], \"g\"]", "refused neither numbers nor dates"),
        ]),
    Entry::run("TakeRows[t: SomeTable, n: Integer] -> Tabular", "the first rows, or the last with a number below 0", Exact, rows::take).cite(PYTHON)
        .examples(&[
            ("TakeRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], 1]", "Tabular[{\"name\" -> {\"Ann\"}, \"city\" -> {\"Rome\"}, \"age\" -> {34}, \"pay\" -> {30}}]"),
            ("TakeRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], -2]", "Tabular[{\"name\" -> {\"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Paris\"}, \"age\" -> {Missing[], 45}, \"pay\" -> {41, 38}}]"),
            ("TakeRows[Tabular[{\"n\" -> {3}}], 9]", "Tabular[{\"n\" -> {3}}]"),
        ]),
    Entry::run("SampleRows[t: SomeTable, n: Integer] -> Tabular", "some rows by chance, none of them twice, in the order of the table", Sampled, rows::sample).cite("Knuth, The Art of Computer Programming 2, section 3.4.2")
        .examples(&[
            ("Length[SampleRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], 3]]", "3"),
            ("SampleRows[Tabular[{\"n\" -> {3, 5}}], 2]", "Tabular[{\"n\" -> {3, 5}}]"),
            ("SampleRows[Tabular[{\"n\" -> {3, 5}}], 3]", "refused only 2 rows"),
        ]),
    Entry::run("SelectColumns[t: SomeTable, columns: ColumnNames] -> Tabular", "some columns of a table", Exact, rows::columns).cite(PYTHON)
        .examples(&[
            ("SelectColumns[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"pay\", \"name\"}]", "Tabular[{\"pay\" -> {30, 25, 41, 38}, \"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}}]"),
            ("SelectColumns[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"height\"}]", "refused no column height"),
        ]),
    Entry::run("DeleteColumns[t: SomeTable, columns: ColumnNames] -> Tabular", "a table without some of its columns", Exact, rows::delete_columns).cite(PYTHON)
        .examples(&[
            ("DeleteColumns[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"age\", \"city\"}]", "Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"pay\" -> {30, 25, 41, 38}}]"),
        ]),
    Entry::run("RenameColumns[t: SomeTable, names: Any] -> Tabular", "new names for columns, written as {\"pay\" -> \"wage\"}", Exact, rows::rename).cite(PYTHON)
        .examples(&[
            ("RenameColumns[Tabular[{\"a\" -> {1}, \"b\" -> {2}}], {\"b\" -> \"c\"}]", "Tabular[{\"a\" -> {1}, \"c\" -> {2}}]"),
            ("RenameColumns[Tabular[{\"a\" -> {1}}], {\"b\" -> \"c\"}]", "refused no column b"),
        ]),
    Entry::run("ColumnKeys[t: SomeTable] -> List", "the names of the columns", Exact, rows::keys).cite(PYTHON)
        .examples(&[
            ("ColumnKeys[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}]]", "{\"name\", \"city\", \"age\", \"pay\"}"),
        ]),
    Entry::run("AddColumn[t: SomeTable, name: ColumnName, formula: ColumnName] -> Tabular", "a new column that is worked out from others, such as \"price * amount\"", Machine, rows::add).cite(PYTHON)
        .examples(&[
            ("AddColumn[Tabular[{\"price\" -> {2, 3}, \"amount\" -> {5, 7}}], \"total\", \"price * amount\"]", "Tabular[{\"price\" -> {2, 3}, \"amount\" -> {5, 7}, \"total\" -> {10, 21}}]"),
            ("AddColumn[Tabular[{\"a\" -> {1, 2}, \"b\" -> {0, 8}}], \"c\", \"(a + 20%) / b\"]", "Tabular[{\"a\" -> {1, 2}, \"b\" -> {0, 8}, \"c\" -> {Missing[], 0.275}}]"),
            ("AddColumn[Tabular[{\"m\" -> {Quantity[80, \"kg\"]}, \"h\" -> {Quantity[2, \"m\"]}}], \"bmi\", \"m / h^2\"]", "Tabular[{\"m\" -> {Quantity[80, \"kg\"]}, \"h\" -> {Quantity[2, \"m\"]}, \"bmi\" -> {Quantity[20, \"kg/m^2\"]}}]"),
            ("AddColumn[Tabular[{\"a\" -> {1}}], \"c\", \"a + d\"]", "refused neither a number nor a column"),
        ]),
    Entry::run("AddDatePart[t: SomeTable, dates: ColumnName, part: ColumnName] -> Tabular", "the year, quarter, month or weekday of each date, as a column of its own", Exact, rows::of_date).cite("ISO 8601; Python 3 documentation, datetime")
        .examples(&[
            ("AddDatePart[Tabular[{\"d\" -> {DateObject[{2024, 2, 29}], DateObject[{2023, 12, 31}]}}], \"d\", \"weekday\"]", "Tabular[{\"d\" -> {DateObject[{2024, 2, 29}], DateObject[{2023, 12, 31}]}, \"weekday\" -> {\"Thursday\", \"Sunday\"}}]"),
            ("AddDatePart[Tabular[{\"d\" -> {DateObject[{2024, 5, 9}]}}], \"d\", \"quarter\"]", "Tabular[{\"d\" -> {DateObject[{2024, 5, 9}]}, \"quarter\" -> {\"2024 Q2\"}}]"),
        ]),
    Entry::run("RunningTotal[t: SomeTable, column: ColumnName] -> Tabular", "a table with the sum of all values up to each row", Exact, rows::running).cite("Python 3 documentation, itertools.accumulate")
        .examples(&[
            ("RunningTotal[Tabular[{\"n\" -> {3, 5, 2}}], \"n\"]", "Tabular[{\"n\" -> {3, 5, 2}, \"running total of n\" -> {3, 8, 10}}]"),
        ]),
    Entry::run("TransposeTable[t: SomeTable] -> Tabular", "a table with its columns as rows", Exact, rows::transpose).cite(PYTHON)
        .examples(&[
            ("TransposeTable[Tabular[{\"q\" -> {\"a\", \"b\"}, \"x\" -> {1, 2}, \"y\" -> {3, 4}}]]", "Tabular[{\"q\" -> {\"x\", \"y\"}, \"a\" -> {1, 3}, \"b\" -> {2, 4}}]"),
        ]),
    Entry::run("AggregateRows[t: SomeTable, figures: FigureList, by: ColumnNames = {}] -> Tabular", "several statistics side by side, for all rows or for each group: AggregateRows[t, {{\"mean\", \"pay\"}, {\"count\", \"rows\"}}, {\"city\"}]", Machine, stat::aggregate).cite(PYTHON).laws(&["Total[TableColumn[AggregateRows[t, {{\"count\", \"rows\"}}, {}], \"rows\"]] == Length[t]"])
        .examples(&[
            ("AggregateRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {{\"mean\", \"pay\"}, {\"count\", \"rows\"}}, {\"city\"}]", "Tabular[{\"city\" -> {\"Rome\", \"Oslo\", \"Paris\"}, \"mean of pay\" -> {35.5, 25, 38}, \"rows\" -> {2, 1, 1}}]"),
            ("AggregateRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {{\"smallest\", \"age\"}, {\"sum\", \"pay\"}}]", "Tabular[{\"smallest of age\" -> {28}, \"sum of pay\" -> {134}}]"),
        ]),
    Entry::run("PivotTable[t: SomeTable, what: StatisticName, column: ColumnName, rows: ColumnName, columns: ColumnName] -> Tabular", "a cross table: one statistic for each pair of values of two columns", Machine, stat::pivot).cite(PYTHON)
        .examples(&[
            ("PivotTable[Tabular[{\"a\" -> {\"x\", \"y\", \"x\"}, \"b\" -> {\"u\", \"v\", \"u\"}, \"n\" -> {3, 8, 1}}], \"sum\", \"n\", \"a\", \"b\"]", "Tabular[{\"a\" -> {\"x\", \"y\"}, \"u\" -> {4, Missing[]}, \"v\" -> {Missing[], 8}}]"),
            ("PivotTable[Tabular[{\"a\" -> {\"x\", \"y\", \"x\"}, \"b\" -> {\"u\", \"v\", \"u\"}}], \"count\", \"rows\", \"a\", \"b\"]", "Tabular[{\"a\" -> {\"x\", \"y\"}, \"u\" -> {2, 0}, \"v\" -> {0, 1}}]"),
        ]),
    Entry::kind("FigureOfColumn", "a column with what is worked out from it: \"v\" -> Total", stat::is_figure).samples(&[("", "\"n\" -> Total"), ("", "\"n\" -> Mean")]),
    Entry::run("PivotTable[t: SomeTable, rows: ColumnName, columns: ColumnName, figure: FigureOfColumn] -> Tabular", "the same with the figure as a rule, \"v\" -> Total", Machine, stat::pivot_of).cite(PYTHON)
        .examples(&[("PivotTable[Tabular[{\"a\" -> {\"x\", \"y\", \"x\"}, \"b\" -> {\"u\", \"v\", \"u\"}, \"n\" -> {3, 8, 1}}], \"a\", \"b\", \"n\" -> Total]", "Tabular[{\"a\" -> {\"x\", \"y\"}, \"u\" -> {4, Missing[]}, \"v\" -> {Missing[], 8}}]")]),
    Entry::run("TabularCorrelation[t: SomeTable, a: ColumnName, b: ColumnName] -> Number", "how close two columns of numbers are to a straight line, from -1 to 1", Machine, stat::correlation).cite(PYTHON)
        .examples(&[
            ("TabularCorrelation[Tabular[{\"a\" -> {1, 2, 3}, \"b\" -> {2, 4, 6}}], \"a\", \"b\"]", "1."),
            ("TabularCorrelation[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], \"age\", \"pay\"]", "0.9993610431295472"),
            ("TabularCorrelation[Tabular[{\"a\" -> {1, 1}, \"b\" -> {2, 4}}], \"a\", \"b\"]", "refused not all the same"),
        ]),
    Entry::run("WeightedAverage[t: SomeTable, column: ColumnName, weight: ColumnName] -> Any", "the average of a column in which every row counts as much as another column says", Machine, across::weighted).cite(PYTHON)
        .examples(&[("WeightedAverage[Tabular[{\"grade\" -> {1.3, 2., 3.7}, \"credits\" -> {6, 3, 9}}], \"grade\", \"credits\"]", "2.6166666666666667"), ("WeightedAverage[Tabular[{\"a\" -> {1, 2}, \"b\" -> {0, 0}}], \"a\", \"b\"]", "refused add up to 0")]),
    Entry::run("RowFigures[t: SomeTable, what: StatisticName] -> Tabular", "one more column with the average, sum or another figure of all numbers in each row", Machine, across::rows).cite(PYTHON)
        .examples(&[("RowFigures[Tabular[{\"a\" -> {1, 3}, \"b\" -> {2, 4}}], \"sum\"]", "Tabular[{\"a\" -> {1, 3}, \"b\" -> {2, 4}, \"sum\" -> {3, 7}}]"), ("RowFigures[Tabular[{\"a\" -> {1, 3}}], \"sum\"]", "refused at least two columns")]),
    Entry::run("RowChanges[t: SomeTable, column: ColumnName] -> Tabular", "how much a column changed since the row above, as a number and in percent", Machine, across::changes).cite(PYTHON)
        .examples(&[("RowChanges[Tabular[{\"year\" -> {2020, 2021, 2022}, \"n\" -> {40, 50, 45}}], \"n\"]", "Tabular[{\"year\" -> {2020, 2021, 2022}, \"n\" -> {40, 50, 45}, \"change of n\" -> {Missing[], 10, -5}, \"growth of n\" -> {Missing[], Quantity[25, \"%\"], Quantity[-10, \"%\"]}}]"), ("RowChanges[Tabular[{\"n\" -> {4}}], \"n\"]", "refused at least two rows")]),
    Entry::run("LineOfBestFit[t: SomeTable, y: ColumnName, x: ColumnName] -> Any", "slope and height of the straight line that fits two columns best", Machine, across::line).cite(PYTHON)
        .examples(&[("LineOfBestFit[Tabular[{\"x\" -> {1, 2, 3, 4}, \"y\" -> {6, 5, 7, 10}}], \"y\", \"x\"]", "{\"slope\" -> 1.4, \"y at x 0\" -> 3.5, \"R squared\" -> 0.7}"), ("LineOfBestFit[Tabular[{\"x\" -> {1, 1}, \"y\" -> {6, 5}}], \"y\", \"x\"]", "refused different values below")]),
    Entry::run("MissingSummary[t: SomeTable] -> Tabular", "how many values are missing in each column", Exact, rows::gaps).cite(PYTHON)
        .examples(&[
            ("MissingSummary[Tabular[{\"a\" -> {1, Missing[]}}]]", "Tabular[{\"column\" -> {\"a\"}, \"missing\" -> {1}, \"part of all rows\" -> {Quantity[50., \"%\"]}}]"),
        ]),
    Entry::run("DropMissingRows[t: SomeTable, columns: ColumnNames = {}] -> Tabular", "the rows that have a value in every column, or in those that are named", Exact, rows::complete).cite(PYTHON)
        .examples(&[
            ("DropMissingRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}]]", "Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Paris\"}, \"age\" -> {34, 28, 45}, \"pay\" -> {30, 25, 38}}]"),
            ("DropMissingRows[Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}], {\"pay\"}]", "Tabular[{\"name\" -> {\"Ann\", \"Bob\", \"Cid\", \"Dora\"}, \"city\" -> {\"Rome\", \"Oslo\", \"Rome\", \"Paris\"}, \"age\" -> {34, 28, Missing[], 45}, \"pay\" -> {30, 25, 41, 38}}]"),
        ]),
    Entry::run("DuplicateRows[t: SomeTable, columns: ColumnNames = {}] -> Tabular", "every row that stands more than once, the first of its kind included", Exact, rows::doubles).cite(PYTHON)
        .examples(&[
            ("DuplicateRows[Tabular[{\"a\" -> {\"x\", \"y\", \"x\", \"x\"}, \"n\" -> {1, 2, 1, 3}}]]", "Tabular[{\"a\" -> {\"x\", \"x\"}, \"n\" -> {1, 1}}]"),
            ("DuplicateRows[Tabular[{\"a\" -> {\"x\", \"y\", \"x\", \"x\"}, \"n\" -> {1, 2, 1, 3}}], {\"a\"}]", "Tabular[{\"a\" -> {\"x\", \"x\", \"x\"}, \"n\" -> {1, 1, 3}}]"),
        ]),
    Entry::run("DeleteDuplicateRows[t: SomeTable, columns: ColumnNames = {}] -> Tabular", "each row once; of those that are equal the first is kept", Exact, rows::distinct).cite(PYTHON).laws(&["DeleteDuplicateRows[DeleteDuplicateRows[t]] == DeleteDuplicateRows[t]"])
        .examples(&[
            ("DeleteDuplicateRows[Tabular[{\"a\" -> {\"x\", \"y\", \"x\", \"x\"}, \"n\" -> {1, 2, 1, 3}}]]", "Tabular[{\"a\" -> {\"x\", \"y\", \"x\"}, \"n\" -> {1, 2, 3}}]"),
            ("DeleteDuplicateRows[Tabular[{\"a\" -> {\"x\", \"y\", \"x\", \"x\"}, \"n\" -> {1, 2, 1, 3}}], {\"a\"}]", "Tabular[{\"a\" -> {\"x\", \"y\"}, \"n\" -> {1, 2}}]"),
        ]),
    Entry::run("SimilarSpellings[t: SomeTable, columns: ColumnNames = {}] -> Tabular", "texts that may be the same thing in two spellings: one letter, or capitals, spaces and accents", Exact, rows::spellings).cite("Damerau, A technique for computer detection and correction of spelling errors (1964)")
        .examples(&[
            ("SimilarSpellings[Tabular[{\"c\" -> {\"Berlin\", \"Berlni\", \"Paris\", \"berlin\", \"Berlin\"}}]]", "Tabular[{\"column\" -> {\"c\", \"c\", \"c\"}, \"one spelling\" -> {\"Berlin\", \"Berlin\", \"Berlni\"}, \"times\" -> {2, 2, 1}, \"the other\" -> {\"Berlni\", \"berlin\", \"berlin\"}, \"times there\" -> {1, 1, 1}}]"),
        ]),
    Entry::run("ReplaceValues[t: SomeTable, column: ColumnName, rules: Any] -> Tabular", "other values in a column, written as {\"Pariss\" -> \"Paris\"}", Exact, rows::replace).cite(PYTHON)
        .examples(&[
            ("ReplaceValues[Tabular[{\"c\" -> {\"Pariss\", \"Rome\"}}], \"c\", {\"Pariss\" -> \"Paris\"}]", "Tabular[{\"c\" -> {\"Paris\", \"Rome\"}}]"),
        ]),
    Entry::run("OutlierRows[t: SomeTable, column: ColumnName = \"\"] -> Tabular", "rows with a number far from the others, by the rule of the box plot", Machine, rows::outliers).cite("Tukey, Exploratory Data Analysis (1977)")
        .examples(&[
            ("OutlierRows[Tabular[{\"n\" -> {1, 2, 3, 2, 1, 90}}]]", "Tabular[{\"n\" -> {90}}]"),
            ("OutlierRows[Tabular[{\"n\" -> {1, 2, 90}}]]", "refused fewer than 5"),
        ]),
    Entry::run("DoubtfulValues[t: SomeTable] -> Tabular", "places in a table that somebody should look at: gaps, numbers far from the others, similar spellings, rows that stand twice", Machine, rows::check).cite("Tukey, Exploratory Data Analysis (1977)")
        .examples(&[
            ("DoubtfulValues[Tabular[{\"n\" -> {1, 2, 3}}]]", "Tabular[{\"column\" -> {}, \"what\" -> {}, \"how many\" -> {}}]"),
            ("DoubtfulValues[Tabular[{\"c\" -> {\"x\", \"y\", \"x\"}, \"n\" -> {1, Missing[], 1}}]]", "Tabular[{\"column\" -> {\"n\", \"all columns\"}, \"what\" -> {\"no value, the first in row 2\", \"the same as an earlier row, such as row 3\"}, \"how many\" -> {1, 1}}]"),
        ]),
    Entry::run("JoinTables[left: SomeTable, right: SomeTable, by: JoinBy = {}, rows: ColumnName = \"matching\"] -> Tabular", "two tables side by side where a column agrees; \"all left\" and \"all\" keep rows without a partner", Exact, rows::join).cite("Codd, A Relational Model of Data for Large Shared Data Banks (1970)")
        .examples(&[
            ("JoinTables[Tabular[{\"id\" -> {1, 2}, \"name\" -> {\"Ann\", \"Bob\"}}], Tabular[{\"id\" -> {1, 3}, \"pay\" -> {30, 25}}], \"id\"]", "Tabular[{\"id\" -> {1}, \"name\" -> {\"Ann\"}, \"pay\" -> {30}}]"),
            ("JoinTables[Tabular[{\"id\" -> {1, 2}, \"name\" -> {\"Ann\", \"Bob\"}}], Tabular[{\"id\" -> {1, 3}, \"pay\" -> {30, 25}}], {}, \"all\"]", "Tabular[{\"id\" -> {1, 2, 3}, \"name\" -> {\"Ann\", \"Bob\", Missing[]}, \"pay\" -> {30, Missing[], 25}}]"),
            ("JoinTables[Tabular[{\"id\" -> {1, 2}, \"name\" -> {\"Ann\", \"Bob\"}}], Tabular[{\"id\" -> {1, 3}, \"pay\" -> {30, 25}}], \"name\" -> \"pay\"]", "refused nothing could agree"),
        ]),
    Entry::run("AppendRows[first: SomeTable, second: SomeTable] -> Tabular", "the rows of one table under those of another", Exact, rows::append).cite(PYTHON)
        .examples(&[
            ("AppendRows[Tabular[{\"a\" -> {1}, \"b\" -> {\"x\"}}], Tabular[{\"b\" -> {\"y\"}, \"a\" -> {2}}]]", "Tabular[{\"a\" -> {1, 2}, \"b\" -> {\"x\", \"y\"}}]"),
            ("AppendRows[Tabular[{\"id\" -> {1, 2}, \"name\" -> {\"Ann\", \"Bob\"}}], Tabular[{\"id\" -> {1, 3}, \"pay\" -> {30, 25}}]]", "refused the same columns"),
        ]),
    Entry::run("GroupedFigure[what: StatisticName, pairs: NamedNumbers, of: Words = \"number\", by: Words = \"name\"] -> List", "one statistic for each name, from names with numbers in one line", Machine, stat::line).cite(PYTHON).ask(&["{what} {of} (by|per|for each|for every|in each) {by} (from|of|in|for) {pairs}", "{what} (by|per|for each|for every|in each) {by} (from|of|in|for) {pairs}"]).cards(&[("In a chart", "BarChart[Map[Last, #], ChartLabels -> Map[First, #]]")])
        .examples(&[
            ("average price by city from paris 3, rome 4, paris 5", "{\"paris\" -> 4, \"rome\" -> 4}"), ("total per person from ann 3, bob 4, ann 9", "{\"ann\" -> 12, \"bob\" -> 4}"),
        ]),
    Entry::run("FiguresChart[t: SomeTable] -> Any", "bars for a table with one name and one number in each row, such as an average for each city", Machine, chart::figures).cite(PYTHON)
        .examples(&[("Part[FiguresChart[Tabular[{\"city\" -> {\"Rome\", \"Oslo\"}, \"rain\" -> {3, 8}}]], 3]", "{\"bars\"}"), ("Part[FiguresChart[Tabular[{\"city\" -> {\"Rome\", \"Oslo\"}, \"rain\" -> {3, 8}}]], 1]", "Tabular[{\"city\" -> {\"Rome\", \"Oslo\"}, \"rain\" -> {3, 8}}]"), ("FiguresChart[Tabular[{\"a\" -> {1, 2}}]]", "refused one name and one number")]),
    Entry::rule("TableStep", "one step on the table", "call_", "result"),
    Entry::planned("ExampleData[name: Words] -> Tabular", "tables to try things on; none is here until a person has read its licence"),
]);
