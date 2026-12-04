---
title: 格式与引擎
description: 了解支持的文件格式、压缩包导入、编译期特性，以及 Memory、SQLite 和 DuckDB 引擎。
weight: 50
---

## 文件格式 {#formats}

| 扩展名 | 导入行为 | 特性 / 编辑边界 |
|--------|----------|-----------------|
| `.xlsx`、`.xls`、`.xlsm`、`.xlsb`、`.ods` | Excel 与 OpenDocument 工作簿 | XLSX 写入需要 `mcp-server`；往返保真程度因源格式和引擎而异 |
| `.csv` | 逗号分隔值 | 搜索、过滤和查询 |
| `.tsv`、`.tab` | 制表符分隔值 | 搜索、过滤和查询 |
| `.html`、`.htm` | 每个 HTML 表格成为一个工作表；编码检测支持 UTF-8、声明字符集和 CJK 回退 | 搜索、过滤和查询 |
| `.txt` | 通过章节、分隔线和对齐列等启发式规则提取表格 | 搜索、过滤和查询 |
| `.md`、`.markdown` | Markdown 管道表格 | 搜索、过滤和查询 |
| `.dbf` | dBase 记录 | 搜索、过滤和查询 |
| `.xml` | 重复的同级元素成为行，子标签成为列 | 搜索、过滤和查询 |
| `.docx` | Word 表格；合并单元格向前填充 | Memory 中只读；SQLite 与 DuckDB 缺少扩展名保护 |
| `.pptx` | 每页幻灯片的表格成为工作表；合并单元格自动填充 | Memory 中只读；SQLite 与 DuckDB 缺少扩展名保护 |
| `.pdf` | 通过 lattice 与 text 策略提取表格 | 需要 `pdf-support` |
| `.parquet` | 列式数据 | 需要 `parquet-support`；Memory 中只读，但 SQLite 与 DuckDB 缺少扩展名保护 |

请将 DOCX、PPTX 与 Parquet 输入视为只读；只有 Memory 会强制该边界。

导入后使用 `--list-tables` 检查实际识别到的工作表和列。

## 强制指定解析器 {#force-parser}

`--as` 可覆盖扩展名检测，并且是粘性选项：持续作用于后续文件，直到出现下一个 `--as`。

```bash
grep_excel --as csv access.log --as excel dump.dat -t
grep_excel --as tsv exported_data -q "关键词"
grep_excel -r --as csv access.log
```

当前 Clap 前扫描器会把布尔参数 `-r` / `--repair` 误判为需要取值，并会把任意 `--option=value` 形式误判为还要消耗下一个非选项参数。两种情况都可能吞掉位置文件并丢失其粘性 `--as` 覆盖。请把布尔参数放在 `--as` 前，长选项使用独立参数形式，并让文件紧跟在 `--as` 的值之后。

可接受名称包括 `csv`、`tsv`/`tab`、`html`/`htm`、`txt`/`text`、`md`/`markdown`、`dbf`、`xml`、`excel`/`xlsx`/`xls`、`docx`、`pptx`、`pdf` 和 `parquet`。

## 压缩包 {#archives}

启用 `archive-support` 后，可直接传入压缩包，grep-excel 会导入其中可识别的表格文件：

```bash
grep_excel audit_2026.zip -q "异常"
grep_excel db_dump.tar.gz -t
grep_excel big_data.zip.001 -t
```

支持 ZIP、TAR、gzip/bzip2/xz/zstd 压缩的 TAR，以及分卷 `.zip.001` / `.zip.002`。压缩包内的成员会作为独立导入项。

## 云分享链接 {#share-urls}

启用 `share-url` 后，可将金山文档 / WPS 分享链接下载到同一导入流程：

```bash
export KDOCS_COOKIE='wps_sid=...; ...'
grep_excel 'https://www.kdocs.cn/l/xxxx' -q "关键词"
```

企业域名可通过 `SHARE_HOSTS` 或 `--share-hosts` 添加。分享 Cookie 属于凭据：不要提交到 Git、粘贴到文档或暴露在日志中。

## 引擎 {#engines}

引擎在编译时选择。同时启用多个引擎特性时，运行优先级为 DuckDB、SQLite、Memory。

| 引擎 | 特性 | SQL | 典型用途 |
|------|------|-----|----------|
| Memory | `engine-memory` | 不支持 | 快速完成搜索与过滤 |
| SQLite | `engine-sqlite` | 支持 | 无需 DuckDB 的嵌入式 SQL |
| DuckDB | `engine-duckdb` | 支持 | 对较大导入数据集执行分析型 SQL |

`full` 启用 Memory、MCP、分享链接、压缩包、PDF、Parquet 与 XLSX 写入，**不启用** DuckDB 或 SQLite。

```bash
# 默认：仅 Memory
cargo build --release -p grep-excel

# 完整非 DuckDB 特性集
cargo build --release -p grep-excel --features full

# DuckDB，并下载预编译库
DUCKDB_DOWNLOAD_LIB=1 cargo build --release -p grep-excel --no-default-features \
  --features file-dialog,engine-duckdb,mcp-server,share-url,pdf-support
```

`duckdb-bundled` 始终从源码编译 DuckDB。请按实际工作流选择特性；二进制更大并不意味着一定支持 SQL。
