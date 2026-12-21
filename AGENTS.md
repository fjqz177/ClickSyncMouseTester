# AGENTS.md

给编码代理的项目须知，只记录翻仓库翻不出来的信息。功能说明与用户操作见 [README.md](README.md)。

## 硬约束

- 仅 Windows x64（Raw Input、D3D11、命名管道）。平台代码放在 `cfg(windows)` 之后，其他平台保留空实现。
- 工具链由 `rust-toolchain.toml` 钉死，edition 2024，let-chain 可直接用。
- 依赖全部 `=` 精确锁版，`Cargo.lock` 入库；构建与测试带 `--locked`，新增依赖同样用 `=`，锁文件变更属于本次改动。多个 crate 共用的依赖在根 `Cargo.toml` 的 `[workspace.dependencies]` 锁版本，crate 内写 `xxx.workspace = true`，feature 仍按各 crate 需要就地追加；`edition` / `rust-version` / `version` 等同样继承 `[workspace.package]`。
- GPUI 是本地改过的 vendored 副本：`vendor/gpui-0.2.2` 经根 `Cargo.toml` 的 `[patch.crates-io]` 生效并被 workspace `exclude`，来源与本地补丁清单记在 `vendor/GPUI-SOURCE.toml`，与官方 0.2.2 的全部差异存在 `vendor/gpui-0.2.2.patch`。要改 GPUI 行为直接改 vendor 目录；改动后必须同步 `local_patch` 并重生成 patch，流程见 `## 脚本`。

## 构建与测试

```pwsh
cargo app         # 启动应用（release）
cargo app-dev     # 启动应用（dev-opt：依赖 O2、workspace 不优化；首次冷编译慢，之后迭代快且界面不卡）
cargo capture     # 单独跑 app 测试前先构建 clicksync-capture.exe
cargo t           # cargo test --workspace --locked
cargo fmt --all   # 提交前；仓库当前 fmt 干净
```

别名在 `.cargo/config.toml`。`dev-opt` 是独立 profile，`dev` 保持原样，`cargo test` 的行为不受影响。

- `clicksync-app/tests/capture.rs` 断言 `target/<profile>/clicksync-capture.exe` 存在（或 `CLICKSYNC_CAPTURE_EXE` 指向它）。Cargo 只构建被选中包的 bin，单独跑 `cargo test -p clicksync-app` 前先 `cargo capture`；`cargo t` 不需要。
- 图表/GPU 测试要求真实 D3D11 硬件设备（只走 `D3D_DRIVER_TYPE_HARDWARE`，没有 WARP 回退）。
- 分配契约：采集、图表分析等热路径用 `allocation_counter::measure` 断言 `count_total == 0`，由测试强制执行；改动热路径时保持这些断言成立。常驻内存统一从 `SharedByteBudget` 预留（`BudgetReservation` 析构即释放）。
- 部分测试会落 JSON 报告：默认写到 `artifacts/<阶段>/`（已 gitignore），设置 `CLICKSYNC_*_REPORT_DIR` 可改位置。

## 脚本

`scripts/` 下三个脚本是构建契约的检查与生成入口。CI 的脚本步骤只跑 `check-pins.ps1` 与 `gpui-verify.ps1`；会写工作区的 `gpui-refresh-patch.ps1` 只在本地手动跑。

| 脚本 | 何时运行 | 行为与完成条件 |
| --- | --- | --- |
| `check-pins.ps1` | 增删或改动依赖后，或想本地复现 CI | 用 `cargo metadata --no-deps` 检查所有 workspace 成员的注册表依赖是否 `=` 锁版；全部合规打印 `OK` 并返回 0，否则列出违规并以非零退出。 |
| `gpui-verify.ps1` | 改动 `vendor/gpui-0.2.2` 或 `vendor/gpui-0.2.2.patch` 后 | 从 cargo 缓存或 crates.io 取官方 gpui 0.2.2，校 `GPUI-SOURCE.toml` 的 `archive_sha256`，在 crate 根应用 patch 后与 vendor 逐字节比对；漂移即非零退出。只读，不改工作区。 |
| `gpui-refresh-patch.ps1` | 有意修改 vendor 后 | 取官方 crate 并校 sha256，在临时 git 仓库提交官方树，再用 vendor 覆盖它，生成标准 `a/` `b/` 前缀 patch 写回 `vendor/gpui-0.2.2.patch`，再自动跑 `gpui-verify.ps1`；verify 失败会恢复旧 patch 并非零退出。 |

修改 GPUI 的固定顺序：

1. 改 `vendor/gpui-0.2.2`。
2. 同步 `vendor/GPUI-SOURCE.toml` 的 `local_patch`；工具链变化时连同 `rust_toolchain`。
3. 在仓库内运行 `./scripts/gpui-refresh-patch.ps1`。
4. 检查生成的 `vendor/gpui-0.2.2.patch` 与 `git status`，然后提交。

完成条件是第 3 步成功、第 4 步的 patch 只包含预期改动；生成脚本只写 patch，不代写 `local_patch`。两个 GPUI 脚本都接受 `-Keep`（verify 保留解压后的官方 crate，refresh 保留临时 git 仓库），都可在仓库内任意子目录运行；它们依赖 `git` 和 `tar`，refresh 另需 `rustc`（提醒 `rust_toolchain` 不一致）与 Windows 的 `robocopy`。

## 架构

数据流：`capture`（Raw Input → `rtrb` 环 → `CapturedRecord`）→ `app::backend`（`SessionOwner` 写入 `core::Session`）→ 只读 `Arc<SessionSnapshot>` / `SessionPrefix` → `chart::analysis`（CPU）→ `chart::gpu`（D3D11）→ GPUI。

- 录制上限由 `core::RecordingLimits` 分档：性能图表窗口用 `CHART`（有效 60 秒或双鼠标合计 50 万条，先到先停），回报率/灵敏度/校准/按键用 `LIVE`（每设备 16M、合计 32M、不限时）。`SessionConfig` 的每设备条数只是 52 万的最后防线；合计条数与有效时长只有 `SessionOwner` 执行，且 `ingest_loop`（pipe）与 `local::ingest_local`（产品路径）都必须调用 `SessionOwner::enforce_limits`。UI 的 `RecordingLimitState` 只负责倒计时/80% 提示和收到 `AppStatus.limit_reached` 后发一次 Stop。

- 窗口几何：`ui/window_geometry.rs` 按显示器工作区（`rcWork`，逻辑像素）计算启动与最小尺寸，`ui/viewport.rs` 按视口高度分 `Regular/Compact/Tight`；`shell::frame` 在非 Regular 档只为表单页提供页面级滚动，图表页与按键页由自身处理。尺寸验收用 `--preview-ui <目录> [WxH]` 与 `--profile-page-ui <报告> [WxH]`，`[WxH]` 是窗口外框尺寸。
- 限制 Profile 随控制命令的 `Prepare` 送达 owner（`IngestMessage::Prepare { limits, .. }`），Start ACK 取 `next_limits`，缺失或不一致即 fail-closed；Resume 的 Prepare 只是排空屏障，motion 采集的 Prepare 固定传 `LIVE`，否则 `handle_ack(Start)` 无法建立会话。封口（`seal`）2 秒内未收到已接受序号会转 `Faulted/Incomplete`；owner 仍有本地待提交批次或重试计划时不判超时。

- 生产界面走进程内采集 `Backend::spawn_in_process`（Raw Input 独占本进程一条线程）。子进程 `clicksync-capture.exe` + 双命名管道（data/control，帧格式在 `core::protocol`）这条路径保留并由 `tests/capture.rs` 覆盖，产品本身不运行它。
- 单写者：`SessionOwner`（`clicksync-session-owner` 线程）是 `Session` 的唯一写者，读者只拿不可变快照；`clicksync-control-driver` 是唯一改 generation 的线程。跨线程只传 `Arc<Snapshot>` 和消息。
- `CapturePermit` 票据：权限一经更新旧票据即失效，排队中的旧 Start/Resume 不会被重新放行。
- 分层：`core`（模型/协议/交换格式/预算，无 Windows 依赖）← `ipc`（管道）← `capture`；`chart` ← `app`（GPUI 界面、backend、product 页面）。

## 代码约定

- 错误分层：底层 crate 用 `io::Result`；`app::backend` 边界用 `Result<T, String>`；UI 层用 `gpui::Result`，`anyhow!` / `ensure!` / `bail!` 来自 `gpui::private::anyhow`——代码里用了 anyhow 而 Cargo.toml 里没有，因为它经 GPUI 转发。
- 注释用英文，只写不变量与原因（如 "Store-before-queue-recheck must not become a store/load reorder"），不写做了什么；原子的 `Ordering` 不显然时注明理由。
- 测试组织：小套件内联 `#[cfg(test)] mod tests`；大套件拆到同目录的 `*_tests.rs` / `tests.rs`，仅在 `#[cfg(test)]` 下挂载；集成测试在 `crates/<c>/tests/`，多个测试共用的 helper 放 `tests/common/`，单个测试用 `#[path]` 挂载的拆分模块放 `tests/support/`。fixture 跟着消费它的 crate 走（`crates/<c>/tests/fixtures/`），仓库根目录不放。
- 文案：用户可见的中英文一律写成 `crates/clicksync-app/src/i18n/strings/<页面>.rs` 里的 `pub(crate) const NAME: Loc = loc("中文", "English")`，视图只引用 `S::NAME` / `shared::NAME`，不写裸中文字面量、不写 `if english` 分支。带数字的句子写成该模块下的函数，用 `tfmt!(locale, "…{n}…", "…{n}…")`。语言是 `Locale` 枚举，切换只在渲染期发生：状态里存 `Issue`/`Loc`，不存已翻译的 `String`。品牌/装饰性英文标题（菜单副标题、`SECTION_TITLE`）用 `&str` 常量，不进 `Loc`，注释里写明为什么不需要翻译。`i18n::guard` 的守卫测试（汉字只在 strings、中英顺序、中英双向一译、一句只住一个模块、无双重转义、白名单仍在用且不得定义文案）会拦截遗漏，新增文案不需要改别处。

## 可选功能与 `CLICKSYNC_*` 环境变量

- `ui-restoration-probe`（app）：注入受控输入、PNG 帧捕获，并给 `ui::run` 加 CLI 探针 `--profile-startup-ui`、`--preview-ui`、`--profile-page-ui`、`--profile-chart-workspace`、`--profile-live-chart`、`--smoke-business-motion`，各接一个报告路径。`--preview-ui` 与 `--profile-page-ui` 接受可选的 `WxH` 外框尺寸，`CLICKSYNC_PROBE_SIZE=WxH` 提供同样的默认值。`CLICKSYNC_PREVIEW_FILTER` 按前缀过滤预览场景，但图表类场景（`metrics`/`datasets`/`monitors`/`detail`…）只设置增量状态、依赖前序场景把页面切到工作区，单独过滤会渲染成设置页——要它们就跑完整序列。
- `diagnostic-window`（capture）：构建 `clicksync-capture-diagnostic`，运行需 `CLICKSYNC_CAPTURE_DIAGNOSTIC_DIRECTORY`。
- 正式 exe 设 `CLICKSYNC_CAPTURE_REPORT_DIR` 会开启运行时采集诊断；`CLICKSYNC_PRODUCT_VERSION` 在 build.rs 覆盖 exe 版本资源；`CLICKSYNC_CAPTURE_WORKLOAD` + `CLICKSYNC_CAPTURE_STANDALONE_REPORT` 触发独立测量（仅 Release，负载样例在 `crates/clicksync-capture/fixtures/capture-workload.json`）。

## 仓库注意

`.gitignore` 只忽略构建产物（`target/`、`artifacts/`、`.codegraph/` 等）和个人目录（`plans/`、`.vscode/`、`.codex/`、`.agents/`）；`docs/`、`scripts/`、`.github/`、本文件和所有 `*.md` 都入库。行尾由 `.gitattributes` 统一为 LF。

CI 在 `.github/workflows/ci.yml`（`windows-latest`）：`fmt --check`、`clippy -D warnings`（启用全部 feature）、core/ipc/capture 三个无硬件依赖 crate 的测试、chart 的 CPU 测试、先构建 capture worker 的 app 测试，以及 `## 脚本` 里的 `check-pins.ps1` 与 `gpui-verify.ps1`。app 的集成测试目标由 `cargo metadata` 动态发现，只排除需真实 D3D11 硬件的 `chart_finalization`；全部非 GPU app 测试在默认 feature 和 `--all-features` 下各跑一遍。另执行 `cargo test --workspace --no-run` 编译全部测试目标，GPU 测试只编译不运行。该 workflow 还提供 `workflow_call`，Release 会用 tag 指向的提交复用整套 CI；CI 与 Release build job 共用 `.github/actions/setup-rust-windows/action.yml` 的 Windows Rust 环境初始化。

Release 在 `.github/workflows/release.yml`，仅由推送 `v*` tag 触发。它先校验 SemVer 2.0 tag（资产文件名还须符合 Windows 单文件名 255 字符上限），复用 CI，再以静态 CRT 构建 release exe；构建 job 只读，独立发布 job 才拥有 `contents: write`。资产名在 `prepare` 中生成并作为 job output 传给后续 job。GitHub Release 只有两个资产：`ClickSyncMouseTester-<version>-windows-x64.exe` 与对应的 `.exe.sha256`，不打包 zip；校验和基于下载到的构建产物重新生成并先自检再发布。
