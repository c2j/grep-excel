---
title: TUI and SQL REPL
description: Browse sheets in the terminal UI and run multi-line SQL in the interactive REPL.
weight: 30
---

## Terminal UI {#tui}

Launch without an action flag:

```bash
grep_excel
grep_excel data.xlsx employees.xlsx
```

When files are supplied, the first sheet opens automatically. Press `/` or `e` to search, `S` to open SQL table information, and `?` for the in-app help.

| Key | Action |
|-----|--------|
| `j` / `k` or arrow keys | Move between rows |
| `g` / `G` | Jump to the first or last row |
| `H` / `L` or left/right arrows | Scroll columns |
| `[` / `]` | Previous or next sheet |
| `Ctrl+Left` / `Ctrl+Right` | Switch sheet within the current file |
| `Ctrl+Up` / `Ctrl+Down` | Switch file |
| `/` or `e` | Enter a search query |
| `c` / `a` | Set a column or aggregate filter |
| `Tab` | Cycle fulltext, exact, wildcard, and regex modes |
| `Enter` | Run the search, open row details, or edit SQL from the table view |
| `n` | Load more results |
| `o` | Open files or the file picker |
| `s` | Export current results to CSV |
| `S` | Open SQL table information |
| `d` | Clear imported files, loaded data, results, and SQL state |
| `v` | Toggle flat and table views |
| `q` | Quit |

SQL mode requires a SQL-capable engine. Press `S` to open table information, then `Enter` to edit a statement. Press `d` to clear the entire imported database and return to search; it is not limited to SQL results.

## SQL REPL {#repl}

Start the multi-line SQL shell with `-i` or `--interactive`:

```bash
grep_excel data.xlsx employees.xlsx -i
grep_excel -i
```

End SQL statements with a semicolon. Input without a semicolon continues on the next line.

```text
$ SELECT Name, Department
> FROM sheet_1_0
> WHERE Salary > 10000
> ORDER BY Salary DESC;
```

### Dot commands {#dot-commands}

| Command | Action |
|---------|--------|
| `.tables`, `.schema` | List tables, aliases, and columns |
| `.files` | List imported files |
| `.output <file>` | Redirect subsequent SQL results to CSV |
| `.output` | Stop output redirection |
| `.save <file> [fmt]` | Save the last result as `csv`, `json`, `tsv`, or `table` |
| `.let <name> AS <sql>` | Create a session temp table from a read-only query |
| `.drop <name>` | Drop a session temp table |
| `.help` | Show REPL help |
| `.history` | Show command history |
| `.clear`, `.cls` | Clear the screen |
| `.exit`, `.quit` | Exit |

### Session temp tables {#temp-tables}

```text
$ .let dept AS SELECT Department, COUNT(*) AS n FROM sheet_1_0 GROUP BY Department
$ SELECT * FROM dept WHERE n > 5;
$ .drop dept
```

Temp tables exist only for the current process and require a SQL-capable engine.

### History and output limits {#history}

History is stored under the platform state directory and capped at 500 entries. Use `--no-history` to disable persistence for a session. Terminal results are truncated for readability; `.output` writes the complete result set to a file.

Press `Ctrl+D` or type `.exit` to leave. `Ctrl+C` cancels the current input line rather than exiting the REPL.
