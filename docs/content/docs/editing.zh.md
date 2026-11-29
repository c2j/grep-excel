---
title: 编辑与保存
description: 通过 MCP 或 --exec 更新单元格、行和列，并使用 save_as 或 save 安全持久化。
weight: 60
---

## 前提条件 {#requirements}

运行 MCP 服务或持久化 XLSX 文件需要 `mcp-server` 特性，`full` 已包含。`--exec` 本身在默认构建中可用；会话编辑能力取决于所选引擎，而 `save`、`save_as` 和 `export_query` 需要 XLSX 写入支持。依赖 SQL 的操作还需要 DuckDB 或 SQLite。

Memory 拒绝编辑 `.docx`、`.pptx` 和 `.parquet` 输入。SQLite 与 DuckDB 没有应用该扩展名保护，因此应将这些输入视为只读，不要依赖引擎强制限制。

公开行索引从 0 开始，Memory 与 SQLite 的单元格更新遵循该约定。DuckDB 当前的 `update_cell` 和 `update_cells` 存在差一缺陷：行 `0` 不影响数据行，行 `1` 会更新第二条数据行。修复前请使用 Memory 或 SQLite 编辑。`start_row` 是插入或删除的起始位置；`get_sheet_data` 的 `end_row` 不包含在结果内。

## 更新单元格 {#cell-updates}

```bash
grep_excel data.xlsx --exec '{
  "tool":"update_cell",
  "params":{"file_name":"data.xlsx","sheet_name":"Sheet1","row":0,"column":"Name","value":"Alice"}
}'

grep_excel data.xlsx --exec '{
  "tool":"update_cells",
  "params":{
    "file_name":"data.xlsx",
    "sheet_name":"Sheet1",
    "updates":[
      {"row":0,"column":"Name","value":"Alice"},
      {"row":1,"column":"Department","value":"Engineering"}
    ]
  }
}'
```

## 行与列 {#rows-columns}

```bash
grep_excel data.xlsx --exec '{
  "tool":"insert_rows",
  "params":{"file_name":"data.xlsx","sheet_name":"Sheet1","start_row":4,"rows":[["Bob","Engineering","Engineer"]]}
}'

grep_excel data.xlsx --exec '{
  "tool":"delete_rows",
  "params":{"file_name":"data.xlsx","sheet_name":"Sheet1","start_row":2,"count":3}
}'

grep_excel data.xlsx --exec '{
  "tool":"add_column",
  "params":{"file_name":"data.xlsx","sheet_name":"Sheet1","column_name":"Status","default_value":"Active"}
}'

grep_excel data.xlsx --exec '{
  "tool":"rename_column",
  "params":{"file_name":"data.xlsx","sheet_name":"Sheet1","old_name":"Department","new_name":"Team"}
}'
```

## 持久化修改 {#persist}

修改只保留在导入会话中，直到执行保存。XLSX 持久化会根据提取出的表头和字符串/数值单元格重建工作簿；公式、样式、合并单元格及其他工作簿结构不会保留。看起来像数字的字符串也可能被写成数值。

```bash
# 写入新工作簿，保留原文件
grep_excel data.xlsx --exec '{
  "tool":"save_as",
  "params":{"file_name":"data.xlsx","output_path":"data_modified.xlsx"}
}'

# 覆盖原路径
grep_excel data.xlsx --exec '{
  "tool":"save",
  "params":{"file_name":"data.xlsx"}
}'
```

> [!WARNING]
> `save` 会覆盖原始导入路径。如果该路径不是 XLSX 文件，其内容会被替换为 XLSX 字节。给 `save` 或 `save_as` 指定 `sheet_name` 时只写入该工作表。探索性或自动化修改请优先使用 `save_as`，并备份不可替代的工作簿。

## 导出查询 {#export-query}

`export_query` 执行只读 SQL 查询，并将结果写入新的 XLSX 文件：

```bash
grep_excel data.xlsx --exec '{
  "tool":"export_query",
  "params":{
    "sql":"SELECT * FROM sheet_1_0 WHERE Department = '\''Engineering'\''",
    "output_path":"engineering.xlsx",
    "sheet_name":"Engineering"
  }
}'
```

SQL 导出需要支持 SQL 的引擎和 XLSX 写入支持。仅当查询没有 `LIMIT` 时，执行默认限制为 10,000 行；显式 `LIMIT` 会被保留。空结果会报错，不会生成空工作簿。
