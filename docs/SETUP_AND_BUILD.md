# NetLab Desktop 启动与 Windows 打包指南

## 1. 运行与构建前置条件（Windows 10 / Windows 11）

1. **Node.js 20+**：用于构建 Vue 3 + Vite + TypeScript 前端与 Tauri CLI。
2. **Microsoft Edge WebView2 Runtime**：Windows 11 默认内置；Windows 10 若缺失可安装 Evergreen Bootstrapper。
3. **Rust 工具链 (`rustup` / `rustc` / `cargo`)**：
   ```powershell
   winget install Rustlang.Rustup
   ```
   安装后重启终端执行 `rustc --version` 验证。
4. **Visual Studio C++ Build Tools (MSVC + Windows 10/11 SDK)**：
   Tauri 2 与 `rusqlite (bundled)` 需要 MSVC 编译器与 Windows SDK：
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
   > 注意：安装 Visual Studio Build Tools 需要管理员 UAC 授权及约 3~4 GB 磁盘空间。

---

## 2. 本地开发启动

```powershell
# 1. 安装前端与 Tauri CLI 依赖
npm install

# 2. 前端类型检查与构建测试
npm run build

# 3. 启动桌面端开发模式（热重载 Vue 3 + 编译启动 Rust 窗口）
npm run tauri:dev
```

---

## 3. 运行单元测试

### Rust 后端安全校验与 SQLite 单元测试
```powershell
cd src-tauri
cargo test
```

### 子网计算引擎测试（Node 22+）
```powershell
node --experimental-strip-types tests/subnet.test.ts
```

---

## 4. 打包生成 Windows `.exe` / `.msi` 安装包

```powershell
npm run tauri:build
```

构建成功后，安装包输出位置：
- **NSIS 安装向导 (`.exe`)**：`src-tauri/target/release/bundle/nsis/NetLab Desktop_0.1.0_x64-setup.exe`
- **WiX 安装包 (`.msi`)**：`src-tauri/target/release/bundle/msi/NetLab Desktop_0.1.0_x64_zh-CN.msi`

---

## 5. 本地数据与安全说明

- 本地 SQLite 数据库自动创建于：`%LOCALAPPDATA%\NetLabDesktop\netlab.db`（或 Tauri 应用局部数据目录）。
- 应用默认以**标准用户权限**运行，不强制请求管理员权限。
- 所有系统命令（`ping`、`tracert`、`pathping`、`nslookup`、`ipconfig`、`arp`、`route`、`netstat`、`Test-NetConnection` 等）均通过 Rust 后端白名单与独立参数校验后直调系统可执行文件，杜绝任意 Shell 注入。
