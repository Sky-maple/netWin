# NetLab Desktop 架构设计文档

## 1. 项目概述

**NetLab Desktop** 是一款基于 **Tauri 2 + Vue 3 + TypeScript + Rust + SQLite** 的 Windows 原生桌面网络学习与实战工作站。  
设计核心原则：**完全离线可用、零 Web 后端服务器、真实调用 Windows 原生网络能力、强安全命令隔离、学习与实战闭环**。

---

## 2. 技术栈选型

| 层级 | 技术选型 | 说明 |
| --- | --- | --- |
| 桌面容器 | Tauri 2 | WebView2 渲染，轻量化原生安装包（NSIS / MSI） |
| 前端框架 | Vue 3 + TypeScript + Vite | `<script setup>` + 严格类型校验 |
| UI 组件库 | Element Plus | 暗色/浅色主题变量体系，桌面级表单/表格/抽屉 |
| 状态管理 | Pinia | 全局主题、网络摘要缓存、诊断运行状态、学习进度 |
| 路由管理 | Vue Router 4 | 侧边栏多模块路由切换 |
| 图表可视化 | ECharts 5 | 首页实时网卡吞吐量折线图、学习统计雷达/柱状图 |
| 命令编辑器 | Monaco Editor | 只读/受控命令预览、语法高亮、实验命令编写与参数检查 |
| 系统后端 | Rust + Tokio | 异步任务调度、进程流式输出、超时与输出截断控制 |
| Windows API | `windows-sys` + `sysinfo` | 直调 `iphlpapi`（网卡/流量/TCP/UDP/路由/ARP）与进程映射 |
| 本地存储 | SQLite (`rusqlite` bundled) | 存储于 `%LOCALAPPDATA%\NetLabDesktop\netlab.db` |

---

## 3. 目录结构设计

```text
netWin/
├── docs/
│   ├── ARCHITECTURE.md          # 系统架构与安全设计文档
│   └── SETUP_AND_BUILD.md       # 开发环境配置、启动与 Windows 打包说明
├── package.json                 # 前端依赖与 Tauri CLI 脚本
├── tsconfig.json                # TypeScript 编译配置
├── vite.config.ts               # Vite 构建配置（含 Monaco/Element Plus 优化）
├── index.html                   # 桌面应用入口 HTML
├── src/                         # Vue 3 前端源码
│   ├── main.ts                  # 应用初始化（Pinia / Router / Element Plus / Theme）
│   ├── App.vue                  # 桌面壳层布局（侧边栏 + 顶部状态栏 + 主视口）
│   ├── styles/
│   │   ├── tokens.css           # 深色/浅色主题设计令牌（1080P/2K 响应式）
│   │   └── global.css           # 滚动条、终端字体、桌面布局样式
│   ├── types/                   # 前后端 IPC 类型契约
│   │   ├── network.ts           # 网卡、路由、ARP、连接、流量快照类型
│   │   ├── diagnostics.ts       # 白名单命令请求、流式事件、解析结果类型
│   │   └── learning.ts          # 课程、命令库、子网计算、历史记录类型
│   ├── api/                     # Tauri invoke / listen 封装层
│   │   ├── tauri.ts             # 安全 IPC 封装与错误统一处理
│   │   ├── network.ts           # 本机网络信息、连接、实时流量接口
│   │   ├── diagnostics.ts       # 诊断命令执行、取消、历史查询接口
│   │   └── learning.ts          # 学习进度、测验、实验记录 SQLite 接口
│   ├── stores/                  # Pinia 状态仓库
│   │   ├── app.ts               # 主题切换、侧边栏折叠、本机状态摘要
│   │   ├── diagnostics.ts       # 当前诊断会话、流式日志缓冲、历史记录
│   │   └── learning.ts          # 课程进度、命令闯关状态、统计数据
│   ├── data/                    # 离线知识库与课程/命令/故障案例静态元数据
│   │   ├── commands.ts          # Windows 网络命令百科、参数说明、练习题库
│   │   ├── curriculum.ts        # 五阶段网络工程课程体系（含实操任务）
│   │   └── troubleshooting.ts   # 八大企业网络排障案例剧本
│   ├── utils/
│   │   ├── subnet.ts            # IPv4/CIDR 解析、子网掩码、VLSM 子网划分引擎
│   │   └── format.ts            # 字节速率、延迟、时间戳格式化
│   ├── components/
│   │   ├── layout/
│   │   │   ├── SidebarNav.vue   # 左侧专业导航栏
│   │   │   └── TopStatusBar.vue # 顶部本机网络状态与管理员权限指示条
│   │   ├── common/
│   │   │   ├── TerminalOutput.vue # 支持实时流式滚动、stdout/stderr 着色的终端组件
│   │   │   └── MonacoCommandBox.vue # Monaco 命令预览与高亮编辑器
│   │   └── charts/
│   │       └── TrafficChart.vue # ECharts 实时收发速率趋势图
│   └── views/
│       ├── DashboardView.vue    # 1. 首页仪表盘
│       ├── NetworkInfoView.vue  # 2. 网络信息中心（网卡/IP/DNS/路由表/ARP）
│       ├── DiagnosticsView.vue  # 3. 网络诊断中心（多工具表单 + 实时终端 + 解析 + 历史）
│       ├── MonitorView.vue      # 4. 网络连接监控（TCP/UDP + PID/进程名 + 变化对比）
│       ├── LearningView.vue     # 5. 网络学习中心（5 阶段课程 + 进度落库）
│       ├── SubnetLabView.vue    # 6. 交互式实验室（IP/子网划分计算器 + 协议模拟）
│       ├── CommandsView.vue     # 7. 命令学习中心（百科 + 练习闯关 + 一键执行）
│       └── TroubleshootView.vue # 8. 故障排查中心（8 大企业案例分步实操）
└── src-tauri/                   # Rust 桌面端核心
    ├── Cargo.toml
    ├── build.rs
    ├── tauri.conf.json
    ├── capabilities/
    │   └── default.json         # Tauri 2 ACL 最小权限声明
    ├── icons/                   # Windows .ico / .png 应用图标
    └── src/
        ├── main.rs              # Windows GUI 入口
        ├── lib.rs               # Tauri Builder、状态注入、命令注册
        ├── error.rs             # 统一可序列化错误模型
        ├── security/
        │   ├── mod.rs
        │   └── validator.rs     # 白名单命令定义、主机/IP/端口/参数严格校验、风险分级
        ├── system/
        │   ├── mod.rs
        │   ├── encoding.rs      # Windows 控制台 OEM/CP936/UTF-8 自动解码
        │   ├── net_info.rs      # Win32 IP Helper 获取网卡、IP、网关、DNS、流量计数器
        │   ├── connections.rs   # Win32 GetExtendedTcpTable / GetExtendedUdpTable + 进程名
        │   └── privilege.rs     # 当前进程提权状态检测（默认非管理员）
        ├── commands/
        │   ├── mod.rs
        │   ├── runner.rs        # 受控异步命令执行器（超时/输出上限/取消/stdout-stderr分离）
        │   └── parser.rs        # Ping/Tracert/Nslookup/Ipconfig/Netstat 结构化结果与错因分析
        └── db/
            ├── mod.rs
            ├── schema.rs        # SQLite 表结构迁移与初始化
            └── repository.rs    # 执行历史、学习进度、实验成绩、测验记录 CRUD
```

---

## 4. 系统命令安全模型

1. **禁止任意 Shell 执行**：前端无法传递任意命令行字符串给 `cmd.exe` 或 `powershell.exe`。所有 IPC 均通过强类型 `DiagnosticRequest` 枚举（Tagged Union）传入。
2. **参数独立校验与无 Shell 启动**：
   - `ping.exe`、`tracert.exe`、`pathping.exe`、`nslookup.exe`、`ipconfig.exe`、`arp.exe`、`route.exe`、`netstat.exe` 全部通过 `tokio::process::Command::new(exe).arg(...)` 逐参数传递，不经过 `cmd /c`。
   - PowerShell 只读查询（`Test-NetConnection`、`Get-NetTCPConnection`、`Get-NetIPConfiguration`）使用 `-NoProfile -NonInteractive -ExecutionPolicy Bypass`，并强制 `[Console]::OutputEncoding = [System.Text.Encoding]::UTF8`，且目标参数必须通过 `RFC-1123 Hostname / IP` 严格正则白名单。
3. **超时、截断与流分离**：
   - 默认超时 15s~60s（按命令分级），支持前端主动取消（Abort/Kill）。
   - stdout 上限 512 KB，stderr 上限 128 KB，超限安全截断并标记 `truncated: true`。
   - stdout 与 stderr 通过独立字段与独立事件流回传，界面分层着色。
4. **编码兼容（Windows 差异处理）**：
   - 中文 Windows 下 `ping`/`ipconfig`/`tracert` 默认输出 GBK (CP936)，Rust 后端调用 `GetConsoleOutputCP()` / `GetOEMCP()` 并使用 `encoding_rs` 解码为 UTF-8，彻底消除乱码。
5. **最小权限与二次确认**：
   - 应用默认以普通用户权限运行（不嵌入 `requireAdministrator` manifest）。
   - 涉及修改系统配置或敏感扫描的命令强制标注风险等级与影响说明，要求用户二次确认后方可执行；所有执行记录（时间、命令、参数、耗时、状态、摘要）自动写入本地 SQLite。

---

## 5. SQLite 数据模型（MVP + 扩展）

- `command_history`：命令执行记录（id, tool, command_line, target, status, exit_code, duration_ms, stdout, stderr, error_hint, created_at）
- `learning_progress`：课程章节学习状态（module_id, lesson_id, status, notes, updated_at）
- `command_mastery`：命令练习与闯关得分（command_id, attempts, best_score, last_practiced_at）
- `lab_records`：实验与故障排查记录（lab_id, lab_type, score, summary_json, completed_at）
- `app_preferences`：主题、默认 DNS、超时偏好等本地配置
