---
title: TUI 与 SQL REPL
description: 在终端界面中浏览工作表，并在交互式 REPL 中执行多行 SQL。
weight: 30
---

## 终端界面 {#tui}

不指定动作标志即可启动：

```bash
grep_excel
grep_excel data.xlsx employees.xlsx
```

传入文件后会自动打开第一个工作表。按 `/` 或 `e` 搜索，按 `S` 打开 SQL 表信息，按 `?` 查看内置帮助。

| 按键 | 操作 |
|------|------|
| `j` / `k` 或方向键 | 在行间移动 |
| `g` / `G` | 跳到第一行或最后一行 |
| `H` / `L` 或左右方向键 | 横向滚动列 |
| `[` / `]` | 上一个或下一个工作表 |
| `Ctrl+Left` / `Ctrl+Right` | 在当前文件内切换工作表 |
| `Ctrl+Up` / `Ctrl+Down` | 切换文件 |
| `/` 或 `e` | 输入搜索词 |
| `c` / `a` | 设置列或聚合过滤 |
| `Tab` | 循环全文、精确、通配符和正则模式 |
| `Enter` | 执行搜索、打开行详情，或在表格视图编辑 SQL |
| `n` | 加载更多结果 |
| `o` | 打开文件或文件选择器 |
| `s` | 将当前结果导出为 CSV |
| `S` | 打开 SQL 表信息 |
| `d` | 清空导入文件、已加载数据、结果与 SQL 状态 |
| `v` | 切换平铺与表格视图 |
| `q` | 退出 |

SQL 模式需要支持 SQL 的引擎。按 `S` 打开表信息，再按 `Enter` 编辑语句。按 `d` 会清空整个导入数据库并返回搜索模式，并不只清除 SQL 结果。

## SQL REPL {#repl}

使用 `-i` 或 `--interactive` 启动多行 SQL shell：

```bash
grep_excel data.xlsx employees.xlsx -i
grep_excel -i
```

SQL 语句以分号结束。未输入分号时会自动续行。

```text
$ SELECT Name, Department
> FROM sheet_1_0
> WHERE Salary > 10000
> ORDER BY Salary DESC;
```

### 点命令 {#dot-commands}

| 命令 | 操作 |
|------|------|
| `.tables`、`.schema` | 列出表、别名和列 |
| `.files` | 列出已导入文件 |
| `.output <file>` | 将后续 SQL 结果重定向到 CSV |
| `.output` | 停止输出重定向 |
| `.save <file> [fmt]` | 将最后一次结果保存为 `csv`、`json`、`tsv` 或 `table` |
| `.let <name> AS <sql>` | 从只读查询创建会话临时表 |
| `.drop <name>` | 删除会话临时表 |
| `.help` | 显示 REPL 帮助 |
| `.history` | 显示命令历史 |
| `.clear`、`.cls` | 清屏 |
| `.exit`、`.quit` | 退出 |

### 会话临时表 {#temp-tables}

```text
$ .let dept AS SELECT Department, COUNT(*) AS n FROM sheet_1_0 GROUP BY Department
$ SELECT * FROM dept WHERE n > 5;
$ .drop dept
```

临时表只存在于当前进程中，需要支持 SQL 的引擎。

### 历史与输出限制 {#history}

历史记录保存在平台状态目录中，最多保留 500 条。使用 `--no-history` 可禁止当前会话持久化历史。终端结果会为便于阅读而截断；`.output` 可将完整结果集写入文件。

按 `Ctrl+D` 或输入 `.exit` 退出。`Ctrl+C` 只取消当前输入行，不会退出 REPL。
