---
title: 参与贡献
description: 在 grep-excel 工作区中构建、测试、编写文档和审核修改。
weight: 100
---

## 构建前 {#before-build}

先阅读仓库 `AGENTS.md`，并将 Cargo 命令限定到受影响的包。裸工作区构建包含 Tauri 桌面成员，可能编译 DuckDB 或需要系统 Web 库。

```bash
cargo build -p grep-excel
cargo test -p grep-excel-core
```

仓库没有固定 Rust 工具链文件，CI 使用 stable。不要在无关修改中切换到 nightly 或新增工具链固定。

## 验证门禁 {#verification}

提交前运行与 CI 相同的限定范围门禁：

```bash
cargo fmt --all -- --check
cargo clippy -p grep-excel --features full -- -D warnings
cargo test -p grep-excel-core --features pdf-support,parquet-support,archive-support
cargo test -p grep-excel --features full
```

避免 `cargo clippy --all-features`；它会引入正常门禁不需要的可选 GUI 和 bundled DuckDB 工作。

## 测试与 fixture {#tests}

Core 集成测试位于 `crates/core/tests/`。测试通过 `CARGO_MANIFEST_DIR` 定位工作区 fixture；请遵循现有 `workspace_fixture()` 辅助函数，不要假设当前目录就是仓库根目录。

先添加行为测试，再编写实现。除非维护者明确批准，既有测试和 golden 期望值均为只读。

## 文档 {#documentation}

用户可见修改必须同步更新中英文资料：

- `README.md` 与 `README.zh-CN.md`
- `docs/UserGuide.md` 与 `docs/UserGuide.zh-CN.md`
- `docs/DeveloperGuide.md` 与 `docs/DeveloperGuide.zh-CN.md`
- 本站成对的 `.md` / `.zh.md` 页面

MCP 接口修改必须更新共享参数结构体和全部工具参考。旧指南与实现冲突时，以代码和 manifest 为准。

`Cargo.toml` 中的 `[workspace.package].version` 是版本权威来源。通用指南不应嵌入当前版本号，版本页面是不可变快照。准备发行时，添加成对的 `docs/content/release/<version>.md` 与 `.zh.md` 说明，并链接到两个版本索引。

## 构建本站 {#build-site}

Oink 站点是 `docs/` 下自包含的 Hugo Module，固定 Oink `v1.8.0`，并使用 Hugo `0.170.1` 与 Go `1.27.4` 验证。

在仓库根目录执行：

```bash
hugo serve -s docs

hugo -s docs --cleanDestinationDir --gc --minify \
  --environment production --printPathWarnings \
  --baseURL https://c2j.github.io/grep-excel/
```

请提交 `docs/go.mod` 和 `docs/go.sum`。`docs/public/`、缓存和本地 Go workspace 均已忽略。

## 审核清单 {#review}

- 行为有先失败后通过的测试覆盖。
- 中英文用户可见字符串同时齐全。
- CLI、MCP、README 与站点参考和实现一致。
- 不包含无关 lockfile、桌面端、fixture 或生成产物修改。
- 限定范围的 fmt、clippy 与测试门禁通过。
