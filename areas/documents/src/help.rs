//! What people ask about the notebook of this program itself. The menus and keys are those of web/notebook.html and
//! web/notebook.js; scripts/check-web.js presses them.

/// The words of a question, without the notebook, and the answer. Several words with | between them are one task.
pub const TASKS: &[(&str, &str)] = &[
    ("save|save my work|keep|store", "Press Ctrl+S, or choose Save in the File menu. You get a .quod file, which is plain text. The browser also keeps the last state by itself."),
    ("open|load|open a file in|import|open an old", "Press Ctrl+O, or choose Open in the File menu. A file can also be dropped onto the page. It opens .quod, .nb, .wl, .ipynb, .md and web pages saved here. Opening never runs anything that was saved with its results."),
    ("print|export to pdf|save as pdf|export as pdf|make a pdf of|make a pdf from|convert to pdf", "Choose Print in the File menu, and in the window of the browser take Save as PDF as the printer."),
    ("export|export to html|export as html|convert to html|make a web page from", "Choose Export a page to read in the File menu. You get one HTML file without any program in it. Save as one web page gives a file in which the notebook still works."),
    ("export to latex|export as latex|export to tex|convert to latex", "Choose Export LaTeX in the File menu. In code, NotebookSave[notebook, \"name.tex\"] does the same."),
    ("export to markdown|export as markdown|convert to markdown", "Choose Export Markdown in the File menu. In code, DocumentText[notebook, \"Markdown\"] gives the text."),
    ("export to jupyter|export as ipynb|convert to jupyter|export to ipynb", "Choose Export Jupyter in the File menu. The cells keep their code, which only a Wolfram kernel can run there."),
    ("export to mathematica|export to wolfram language|use in mathematica|convert to mathematica", "Choose Export Wolfram Language in the File menu. You get a .wl file. Functions that only Quod has do not run in Mathematica."),
    ("share|send|send to a friend|send to someone|send someone|publish", "Choose Save as one web page in the File menu. The file has the notebook and the engine in it and opens in any browser, also without a connection. Nothing is sent anywhere by the notebook itself."),
    ("run|run a cell in|run all cells in|evaluate|run code in|execute a cell in", "Press Shift+Enter to run a cell and go on, or Ctrl+Enter to stay in it. Run all, at the top, runs everything."),
    ("stop|stop a calculation in|interrupt|cancel a calculation in", "Press Ctrl+. (the point), or the Stop button that is there while something runs."),
    ("undo|undo a change in|go back in", "Press Ctrl+Z, or the arrow at the top. Ctrl+Y brings it back."),
    ("add a slider to|make a slider in|put a slider in|insert a slider in", "Add a cell and press Alt+8, then write a = 3 from 0 to 10 step 0.5. Every cell that uses a follows it. Inside of one cell, Manipulate[a^2, {a, 0, 10}] does the same."),
    ("add text to|put text in|write text in|insert text in|add a text cell to|add a comment to", "Add a cell and press Alt+7. Text is Markdown, and formulas stand between dollar signs: $x^2/3$."),
    ("add a title to|put a title in|add a heading to|add a section to|make a heading in|make sections in", "Add a cell and press Alt+1 for a title, Alt+2 for a section or Alt+3 for a subsection."),
    ("add a cell to|insert a cell in|make a new cell in", "Press the down arrow at the end of a cell and begin to write, or click between two cells."),
    ("delete a cell in|delete a cell from|remove a cell from|remove a cell in", "Press Esc to select the whole cell, then Delete. Ctrl+Z brings it back."),
    ("move a cell in|reorder cells in|change the order of cells in", "Press Alt with the up or down arrow."),
    ("hide code in|hide the code in|show only the results of|make an app from", "Choose Page without code under Options. The inputs that can be moved and the results stay."),
    ("make a new|create|create a new|start|start a new|begin a", "Open the notebook from the Ask page, or choose New in the File menu. In code, CreateDocument[{Cell[\"A title\", \"Title\"], Cell[\"1 + 1\", \"Input\"]}] makes one."),
    ("read a file in|open data in|load data in|import a csv into|import data into|use my own data in", "Choose Read a data file in the File menu, or drop the file onto the page. It stays on this device, and calculations here can read that file and no other."),
    ("rename|change the name of|change the title of|give a name to", "Click the title at the top of the page and type the new one."),
    ("make dark|turn on dark mode in|use dark mode in|change the colours of", "Open Options and choose Dark, Light, or As the system."),
];
/// What a notebook can be written as from its menu.
pub const FORMATS: &[&str] = &["PDF", "HTML", "LaTeX", "Markdown", "Jupyter", "Mathematica"];
fn plain(t: &str) -> String {
    let t = t.to_lowercase();
    let mut w: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    w.retain(|w| !matches!(*w, "a" | "an" | "the" | "my" | "this" | "quod" | "file" | "it" | "please" | "your"));
    w.join(" ")
}
/// The number of the task that these words name, all of them. The word notebook has to be there: save alone can be anything.
pub fn read(t: &str) -> Option<usize> {
    let t = plain(t);
    if !t.split(' ').any(|w| matches!(w, "notebook" | "notebooks")) { return None }
    let mut w: Vec<&str> = t.split(' ').filter(|w| !matches!(*w, "notebook" | "notebooks")).collect();
    // `from a notebook`, `of a notebook`: where it stands does not matter
    while w.last().is_some_and(|w| matches!(*w, "in" | "of" | "from" | "to" | "into")) { w.pop(); }
    let t = w.join(" ");
    TASKS.iter().position(|(names, _)| names.split('|').any(|n| {
        let n = plain(n);
        n == t || n.rsplit_once(' ').is_some_and(|(a, z)| matches!(z, "in" | "of" | "from" | "to" | "into") && a == t)
    }))
}
/// Beginnings of documents, with what a teacher or a colleague usually asks for. `#` stands before headings.
pub const TEMPLATES: &[(&str, &str)] = &[
    ("lab report|laboratory report|experiment report|science report", "# Title of the experiment\n## Question\nWhat do you want to find out?\n## Hypothesis\nWhat do you expect, and why?\n## Materials\n## Method\nWhat did you do, step by step?\n## Measurements\n## Calculation\n## Result\nThe value, its unit and its uncertainty.\n## Discussion\nDoes the result fit the hypothesis? Which errors matter most?\n## Sources"),
    ("homework|homework sheet|exercise sheet|assignment", "# Homework\nName, class, date\n## Exercise 1\n### Given\n### Wanted\n### Solution\n### Check\n## Exercise 2\n### Given\n### Wanted\n### Solution\n### Check"),
    ("meeting notes|meeting minutes|minutes|minutes of a meeting", "# Meeting\nDate, place, who was there\n## Agenda\n## What was said\n## Decisions\n## To do\nWho does what until when?"),
    ("essay|essay outline", "# Title\n## Introduction\nThe question, and what you will show.\n## First argument\n## Second argument\n## What speaks against it\n## Conclusion\n## Sources"),
    ("report|project report|technical report", "# Title\n## Summary\nThe result in three sentences.\n## Question\n## Method\n## Results\n## Limits\nWhat was assumed, and what could change the result?\n## Next steps\n## Sources"),
    ("calculation|calculation sheet|engineering calculation", "# Calculation\nObject, date, author\n## Given\n## Assumptions\n## Formula\n## Numbers put in\n## Result\n## Check\nA second way, or an estimate.\n## Sources"),
    ("study notes|lecture notes|revision notes|class notes", "# Subject\n## What it is about\n## Terms\n## Formulas\n## Examples\n## Questions that are open"),
];
pub fn template(t: &str) -> Option<usize> {
    let t = plain(t);
    TEMPLATES.iter().position(|(n, _)| n.split('|').any(|n| plain(n) == t))
}
