---
title: 搜索与 SQL
description: 使用全文、精确、通配符或正则匹配行，再通过 SQL 过滤、查询、关联和自动化处理。
weight: 20
---

## 搜索模式 {#search-modes}

| 模式 | 行为 | 示例 |
|------|------|------|
| `fulltext` | Memory 中为不区分大小写的子串匹配；DuckDB 与 SQLite 使用未转义的 `LIKE`/`ILIKE`，因此 `%` 和 `_` 也会作为通配符 | `-q "john"` 匹配 `John Smith` 和 `Johnson` |
| `exact` | 区分大小写的整单元格匹配 | `-q "Engineering" -m exact` |
| `wildcard` | Memory 与 SQLite 中为不区分大小写的 `%` / `_` 模式；DuckDB 中为区分大小写的 SQL `LIKE` | `-q "San%" -m wildcard`；`%` 匹配任意序列，`_` 匹配一个字符 |
| `regex` | 不区分大小写的 Rust 正则表达式 | `-q "error\|warning" -m regex` |

将查询与列、工作表、反转和聚合过滤组合使用：

```bash
grep_excel data.xlsx -q "ERROR" -c "Level" -s "Logs" -v
grep_excel data.xlsx -q "Engineering" -g "JobTitle"
```

`--aggregate` 输出匹配行中指定列每个非空值的出现频次，不返回不同值的数量。不同值基数请使用 SQL `COUNT(DISTINCT column)`。

## 表名 {#table-names}

编写 SQL 前先运行 `--list-tables`：

```bash
grep_excel data.xlsx employees.xlsx -t
```

- 内部表名遵循 `sheet_{file_id}_{sheet_index}`，例如 `sheet_1_0`。
- 友好别名遵循 `filename.sheetname`，例如 `data.Sheet1`。
- 别名便于关联查询；名称包含空格或特殊字符时需要加引号。

## SQL 查询 {#sql-queries}

只有编译时包含 DuckDB 或 SQLite 才能执行 SQL。Memory 引擎会拒绝 SQL 执行。

```sql
SELECT * FROM sheet_1_0 LIMIT 10

SELECT Department, COUNT(*) AS headcount
FROM sheet_1_0
GROUP BY Department
ORDER BY headcount DESC

SELECT e.Name, e.Department, d.Manager
FROM employees.Sheet1 AS e
JOIN departments.Sheet1 AS d
  ON e.Department = d.Department
```

一次性 `--sql` 和 `execute_sql` 中不要添加分号。`materialize_query` 会先移除全部结尾分号再校验；语句内部或非结尾位置的分号仍会被拒绝。交互式 REPL 接受分号作为语句结束符。

SQL 校验不是文件系统沙箱。DuckDB 的 `read_text()` 等表函数可以读取进程有权访问的文件；请审核不受信任的 SQL，并以最小文件系统权限或容器权限运行。

SQL 支持范围与具体函数取决于所选引擎。旧指南中的 DuckDB 专用示例不适用于 SQLite 或 Memory 构建。

## JSON 工具流水线 {#exec-pipelines}

`--exec` 无需启动 MCP 服务即可直接调用同名工具。它接受一个 JSON 对象，或按顺序执行并共享会话状态的 JSON 数组：

```bash
grep_excel data.xlsx --exec \
  '{"tool":"search","params":{"query":"张三","mode":"exact"}}'

grep_excel --exec '[
  {"tool":"import_file","params":{"file_path":"data.xlsx"}},
  {"tool":"get_metadata","params":{}},
  {"tool":"search","params":{"query":"ERROR","limit":20}}
]'
```

位置参数中的文件会在命令执行前导入。`--exec` 默认输出 JSON。请用 `--format simple` 或 `-f simple` 这类独立参数形式选择其他格式；附加形式 `--format=simple` 不会被识别，仍会输出 JSON。其本地 `import_file` 分发器只接受文件系统路径，不接受分享链接；分享链接请使用 MCP 服务或位置参数导入。

## 逐行执行命令 {#run-commands}

`--run` 对 `--query` 或 `--sql` 匹配到的每一行执行命令：

```bash
grep_excel data.xlsx -q "ERROR" -c "Level" \
  --run './analyzer ${Message}'
```

`${column_name}` 的值已由 grep-excel 用单引号进行 shell 转义，不要再为占位符额外包一层引号。`$$` 输出一个字面量美元符号。命令模板本身仍通过 `sh -c` 执行；只应使用可信模板，并检查每个占位符的展开结果。

启用 XLSX 写入时，可将标准输出写入新列并导出完整工作簿：

```bash
grep_excel data.xlsx -q "TODO" -c "Type" \
  --run './classifier ${Title}' \
  --run-output-column "Category" \
  --export output.xlsx
```

> [!WARNING]
> SQL 选中的行不保留文件名和工作表标识，因此 `--run-output-column` 无法可靠写回 `--sql` 的结果。导入多个文件时，`--run --export` 会反复写入同一个输出路径，最终只保留最后写入的工作簿；请每个输出路径只导出一个文件，或分多次调用。

## 导出结果 {#export-results}

```bash
grep_excel data.xlsx -q "关键词" -f markdown
grep_excel data.xlsx -q "关键词" -f pretty
grep_excel data.xlsx -q "关键词" -e results.csv
```

一次性搜索和 SQL 目前除 `pretty` 外，所有已接受的格式都按 Markdown 渲染。虽然 `json` 和 `simple` 是合法取值，但在此模式下仍输出 Markdown；`--exec` 则对支持的工具结果正确输出 JSON 或 TSV 风格结果。`--export` 将搜索或 SQL 结果写入 CSV；MCP 的 `export_query` 将查询结果写入 XLSX。
