---
title: MCP 服务
description: 通过 MCP stdio 运行 grep-excel，并使用 19 个工具连接 AI 助手。
weight: 40
---

## 启动服务 {#start}

MCP 支持需要 `mcp-server` 特性，`full` 已包含：

```bash
grep_excel --mcp
```

服务通过 stdio 通信，不是 HTTP 服务。配置 MCP 客户端时，让其使用 `--mcp` 参数启动该二进制文件。

## 客户端配置 {#client-config}

Claude Desktop 及使用相同 `mcpServers` 结构的客户端可配置为：

```json
{
  "mcpServers": {
    "grep-excel": {
      "command": "/absolute/path/to/grep_excel",
      "args": ["--mcp"]
    }
  }
}
```

将 `command` 替换为已安装二进制文件的绝对路径。该进程继承客户端的环境变量和文件系统权限。

## 典型流程 {#workflow}

1. 调用 `import_file` 传入本地路径。
2. 调用 `get_metadata` 查看工作表和列。
3. 使用 `get_sheet_sample` 或 `get_sheet_data` 查看数据行。
4. 使用 `search` 搜索、`get_sheet_statistics` 分析数据，或使用 `execute_sql` 查询。
5. 多步分析时，使用 `materialize_query` 将只读结果物化为临时表。
6. 仅在需要时编辑，并通过 `save_as` 或 `save` 显式持久化。

示例工具序列：

```text
import_file(file_path="data.xlsx")
get_metadata(file_name="data.xlsx")
get_sheet_sample(file_name="data.xlsx", sheet_name="Sheet1", sample_size=5)
search(query="ERROR", limit=20)
```

全部参数与嵌套类型见 [MCP 工具参考](../mcp-tools/)。

## 能力与边界 {#boundaries}

- 支持导入、元数据、采样、分页、搜索、数据画像、SQL、导出与会话临时表。
- 单元格、行和列编辑取决于所选引擎；DuckDB 当前存在单元格更新的行索引缺陷，因此请优先选择 Memory 或 SQLite。详见[编辑与保存](../editing/#requirements)。
- `save` 覆盖原始导入路径；`save_as` 写入新路径。XLSX 持久化不会保留公式、样式、合并单元格及其他工作簿结构。
- Memory 拒绝编辑 DOCX、PPTX 与 Parquet。SQLite 和 DuckDB 没有强制该扩展名保护；请将这些输入视为只读。
- SQL 与临时表工具需要 DuckDB 或 SQLite；仅 Memory 的构建无法执行 SQL。
- SQL 校验会阻止 DDL/DML 和多条语句，但它不是文件系统沙箱。DuckDB 的 `read_text()` 等表函数可以读取进程有权访问的本地文件，MCP 与 `--exec` 均受影响。请审核 SQL，并以最小文件系统权限或容器权限运行。
- 路径、环境变量以及具备 shell 能力的客户端工具仍是安全边界。允许自动修改前，应审核文件访问和编辑请求。

## 不使用 MCP 的自动化 {#exec}

如果客户端已经使用 JSON，可通过 `--exec` 的独立本地分发器调用同名工具：

```bash
grep_excel data.xlsx --exec \
  '{"tool":"get_sheet_statistics","params":{"file_name":"data.xlsx","sheet_name":"Sheet1"}}'
```

这适用于脚本和确定性流水线，但与 MCP 服务并非完全行为等价。尤其需要注意，`--exec import_file` 只接受本地路径，不解析分享链接；分享链接请使用 MCP 服务或位置参数导入。对象与数组形式见[搜索与 SQL](../search-and-sql/#exec-pipelines)。
