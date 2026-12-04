---
title: 架构
description: CLI、TUI、REPL 与 MCP 服务如何共享解析器、类型和可插拔 SQL 引擎。
weight: 90
---

## 工作区布局 {#layout}

| 路径 | 职责 |
|------|------|
| `crates/cli` | `grep_excel` 二进制、Clap 参数、TUI、SQL REPL、`--exec`、`--run` 与 MCP 服务 |
| `crates/core` | 格式检测、表格提取、压缩包、共享参数类型、i18n 与搜索引擎 |
| `Desktop/` | 独立的 Tauri v1 + React 桌面应用，版本单独管理 |
| `docs/` | 用户与开发者指南，以及本 Oink 站点 |

依赖方向为 `cli → core` 和 `desktop → core`；core 不得依赖任一前端。

## 运行时分层 {#layers}

```mermaid
flowchart LR
    CLI[一次性 CLI] --> Dispatch[模式分发]
    TUI[终端界面] --> Core[grep-excel-core]
    REPL[SQL REPL] --> Core
    EXEC[--exec / --run] --> Dispatch
    MCP[MCP stdio 服务] --> Core
    Dispatch --> Core
    Core --> Parsers[格式解析器]
    Core --> Engine[SearchEngine]
    Engine --> Memory[Memory]
    Engine --> SQLite[SQLite]
    Engine --> DuckDB[DuckDB]
```

所有入口模式使用相同的解析与引擎抽象。MCP 参数结构体位于 `crates/core/src/types.rs`，并由 `--exec` 复用，从而保持工具 schema 一致。两个分发器相互独立，行为并非完全等价：MCP 的 `import_file` 会解析支持的分享链接，而 `--exec` 只导入本地文件系统路径。

## SearchEngine 契约 {#engine-contract}

`SearchEngine` 抽象导入、搜索、SQL 执行、元数据、统计与持久化。各实现通过特性开关编译：

- `engine-memory` 提供默认的搜索型后端。
- `engine-sqlite` 提供嵌入式 SQL。
- `engine-duckdb` 提供分析型 SQL。

同时存在多个引擎时，`DefaultEngine` 依次选择 DuckDB、SQLite、Memory。引擎选择不是运行时配置参数。

## MCP 并发 {#mcp-concurrency}

MCP 服务使用 `Arc<Mutex<SyncDb>>` 保存导入状态，并使用 `RwLock` 保护导入路径映射。工具处理器通过 `spawn_blocking` 卸载阻塞的导入与引擎操作；分享链接解析和路径规范化发生在该卸载边界之前。

## 数据流 {#data-flow}

1. 根据扩展名或粘性的 `--as` 覆盖检测格式。
2. 将工作表或表格提取为行和列。
3. 注册内部表名和友好别名。
4. 分发搜索、SQL、数据画像、导出或编辑操作。
5. 渲染终端输出、写入文件或返回 MCP 结果。

## 扩展点 {#extension}

- 在 `crates/core` 添加解析器，并在 `format.rs` 注册扩展名。
- 实现 `SearchEngine` 添加引擎，并通过两个 manifest 接通特性开关。
- 添加 MCP 工具时，在 `types.rs` 定义共享参数、注册处理器，并更新用户参考。
- 所有用户可见字符串都进入中英文 i18n 目录。

构建与测试命令见[参与贡献](../contributing/)。
