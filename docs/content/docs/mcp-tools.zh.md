---
title: MCP 工具参考
description: 当前 grep-excel 工作区全部 19 个 MCP 工具的准确参数名。
weight: 80
---

## 约定 {#conventions}

参数名后的 `?` 表示可选。行索引和限制值必须是 JSON 数字，不能是字符串。除非另有说明，`file_name` 均为导入文件的基本文件名。

- 公开行索引从 0 开始；DuckDB 单元格更新缺陷见[编辑与保存](../editing/#requirements)。
- `end_row` 不包含在结果内。
- `search.mode` 接受 `fulltext`、`exact`、`wildcard` 或 `regex`。
- SQL 工具需要 DuckDB 或 SQLite。一次性 SQL 与 `execute_sql` 不能包含分号。`materialize_query` 会先移除全部结尾分号再校验；语句内部或非结尾位置的分号仍会被拒绝。
- SQL 校验不是文件系统沙箱。DuckDB 的 `read_text()` 等函数可以访问 grep-excel 进程可读取的文件；请审核 SQL，并以最小文件系统权限或容器权限运行。
- XLSX 导出与持久化需要 `mcp-server`。

## 导入与发现 {#discovery}

| 工具 | 参数 | 用途 |
|------|------|------|
| `import_file` | `file_path: String` | 导入本地表格文件、压缩包或支持的分享链接 |
| `list_files` | 无 | 列出导入的文件和工作表 |
| `get_metadata` | `file_name: String?` | 返回工作表和列元数据；省略时检查全部文件 |
| `get_sheet_sample` | `file_name: String`、`sheet_name: String`、`sample_size: usize?` | 返回采样行；默认 10 行。Memory 使用等距行，SQLite 使用随机顺序，DuckDB 使用 `USING SAMPLE` |
| `get_sheet_data` | `file_name: String`、`sheet_name: String`、`start_row: usize?`、`end_row: usize?`、`columns: Vec<String>?` | 返回分页行范围，并可选择列 |

## 搜索与分析 {#analysis}

| 工具 | 参数 | 用途 |
|------|------|------|
| `search` | `query: String`、`column: String?`、`sheet: String?`、`mode: String?`、`limit: usize?`、`aggregate: String?`、`invert: bool?`、`context_lines: usize?`、`conditions: Vec<SearchCondition>?` | 搜索行，支持上下文和 AND 条件；默认上限 100 |
| `execute_sql` | `sql: String`、`limit: usize?` | 执行经过校验的只读 SQL 查询；查询没有 `LIMIT` 时默认上限为 1000 |
| `get_sheet_statistics` | `file_name: String`、`sheet_name: String`、`max_top_values: usize?` | 返回行列数、空值数、不同值计数和 Top 值 |
| `materialize_query` | `name: String`、`sql: String`、`replace: bool?`、`max_rows: usize?` | 将只读查询结果存为会话临时表；`replace` 默认为 true |
| `drop_temp_table` | `name: String` | 删除会话临时表 |
| `export_query` | `sql: String`、`output_path: String`、`sheet_name: String?` | 将 SQL 查询结果写入 XLSX；默认工作表为 `Sheet1`；仅当 SQL 没有 `LIMIT` 时默认限制为 10,000 行 |

`SearchCondition` 包含 `column: String`、`operator: String` 和 `value: String`。支持 `=`、`==`、`!=`、`<>`、`ILIKE`、`LIKE`、`>`、`<`、`>=` 和 `<=`。多个条件以 AND 组合。

## 编辑 {#editing}

| 工具 | 参数 | 用途 |
|------|------|------|
| `update_cell` | `file_name: String`、`sheet_name: String`、`row: usize`、`column: String`、`value: String` | 更新一个单元格 |
| `update_cells` | `file_name: String`、`sheet_name: String`、`updates: Vec<CellUpdate>` | 批量更新单元格 |
| `insert_rows` | `file_name: String`、`sheet_name: String`、`start_row: usize`、`rows: Vec<Vec<String>>` | 在从 0 开始的位置插入行 |
| `delete_rows` | `file_name: String`、`sheet_name: String`、`start_row: usize`、`count: usize` | 删除指定数量的行 |
| `add_column` | `file_name: String`、`sheet_name: String`、`column_name: String`、`default_value: String?` | 追加列 |
| `rename_column` | `file_name: String`、`sheet_name: String`、`old_name: String`、`new_name: String` | 重命名列 |

`CellUpdate` 包含 `row: usize`、`column: String` 和 `value: String`。Memory 拒绝编辑 DOCX、PPTX 与 Parquet；SQLite 和 DuckDB 没有强制该限制。DuckDB 单元格更新当前存在行索引差一缺陷，编辑时请优先选择 Memory 或 SQLite。

## 持久化 {#persistence}

| 工具 | 参数 | 用途 |
|------|------|------|
| `save_as` | `file_name: String`、`output_path: String`、`sheet_name: String?` | 保存到新 XLSX 路径；省略 `sheet_name` 时保存全部工作表 |
| `save` | `file_name: String`、`sheet_name: String?` | 覆盖原路径；省略 `sheet_name` 时保存全部工作表 |

XLSX 持久化会根据提取出的表头和字符串/数值单元格重建工作簿，不会保留公式、样式、合并单元格及其他工作簿结构。指定 `sheet_name` 时只写入该工作表。`save` 可能用 XLSX 字节覆盖非 XLSX 原文件，因此必须仔细审核原路径。

## 示例 {#examples}

带上下文和附加条件搜索：

```json
{
  "tool": "search",
  "params": {
    "query": "Engineering",
    "conditions": [{"column": "Salary", "operator": ">", "value": "12000"}],
    "context_lines": 2,
    "limit": 20
  }
}
```

物化并复用会话结果：

```json
[
  {
    "tool": "materialize_query",
    "params": {
      "name": "dept_summary",
      "sql": "SELECT Department, COUNT(*) AS n FROM sheet_1_0 GROUP BY Department",
      "max_rows": 10000
    }
  },
  {
    "tool": "execute_sql",
    "params": {"sql": "SELECT * FROM dept_summary WHERE n > 5"}
  },
  {"tool": "drop_temp_table", "params": {"name": "dept_summary"}}
]
```

> [!WARNING]
> 编辑工具会修改会话数据，`save` 会修改磁盘文件。允许自动客户端持久化前，请审核目标路径和具体操作。
