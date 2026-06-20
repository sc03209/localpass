# LocalPass Windows 本地开发指南

## 🛠️ 环境设置

### 1. 安装依赖

#### 必需
1. **Rust**：https://www.rust-lang.org/tools/install
   ```powershell
   # 下载 rustup-init.exe 并安装
   # 选择 "Visual Studio Community 2022" 工作负载
   ```

2. **Node.js (18+)**：https://nodejs.org/
   ```powershell
   # 下载安装包，按向导安装
   ```

3. **Visual Studio Build Tools**：https://visualstudio.microsoft.com/visual-cpp-build-tools/
   ```powershell
   # 安装时勾选 "桌面开发使用 C++"
   # 确保勾选 "Windows 10/11 SDK"
   ```

4. **Git**：https://git-scm.com/

#### 可选（推荐）
- **VS Code**：https://code.visualstudio.com/
- **pnpm**（更快的包管理器）：
  ```powershell
  npm install -g pnpm
  ```

---

## 📥 克隆项目

```powershell
# 克隆仓库
cd D:\
git clone https://github.com/sc03209/localpass.git
cd localpass

# 安装前端依赖
pnpm install
```

---

## 🚀 开发模式

### 方式 1：同时启动前端和后端（推荐）

打开 **2 个 PowerShell 窗口**：

**窗口 1：启动前端（Vite）**
```powershell
cd D:\localpass
pnpm dev
```
→ 访问 http://localhost:5173 查看前端

**窗口 2：启动 Tauri 后端**
```powershell
cd D:\localpass
pnpm tauri dev
```
→ 会打开 LocalPass 桌面窗口

---

### 方式 2：只开发前端（不需要 Rust 编译）

```powershell
cd D:\localpass
pnpm dev
```
→ 访问 http://localhost:5173
→ 前端可以独立运行（但调用 Tauri 命令时会失败，这是正常的）

---

## 🔧 修复编译错误（当前状态）

### 已知编译错误

运行 `pnpm tauri dev` 时，可能会看到 Rust 编译错误。常见原因：

1. **Tauri v2 API 变化快**
   - 解决：查看 [Tauri v2 官方文档](https://v2.tauri.app/)
   - 或等待社区提交 PR 修复

2. **`#[tauri::command]` 异步函数用法错误**
   - 确保函数签名返回 `Result<T, String>`
   - 示例：
     ```rust
     #[tauri::command]
     async fn my_command() -> Result<String, String> {
         Ok("hello".to_string())
     }
     ```

3. **`serde_json::Value` 未实现 `serde::Serialize`**
   - 解决：不要直接在 Tauri 命令中使用 `serde_json::Value`
   - 改用具体类型，或返回 JSON 字符串

---

## 📦 构建生产版本

```powershell
cd D:\localpass

# 构建前端
pnpm build

# 打包应用
pnpm tauri build
```
→ 构建产物在 `src-tauri/target/release/` 目录

---

## 🐛 调试

### 前端调试
1. 启动 `pnpm dev`
2. 打开浏览器访问 http://localhost:5173
3. 按 `F12` 打开开发者工具

### 后端调试
1. 在 Rust 代码中添加 `dbg!(...);` 或 `eprintln!(...);`
2. 运行 `pnpm tauri dev`
3. 查看终端输出的日志

### 查看 Tauri 日志
```powershell
$env:RUST_LOG="debug"
pnpm tauri dev
```

---

## 📂 项目结构说明

```
localpass/
├── src-tauri/           # Rust 后端
│   ├── src/
│   │   ├── main.rs          # 应用入口
│   │   ├── commands.rs     # Tauri 命令（前端调用）
│   │   ├── crypto.rs       # 加密模块（⚠️ 当前为简化版）
│   │   ├── vault.rs        # 密码库管理
│   │   ├── autofill.rs    # 自动填入逻辑
│   │   └── error.rs        # 错误类型
│   ├── Cargo.toml        # Rust 依赖
│   └── tauri.conf.json   # Tauri 配置
│
├── src/                  # Svelte 前端
│   ├── components/        # UI 组件
│   ├── stores/          # 状态管理
│   ├── lib/              # 工具库
│   └── App.svelte       # 主应用
│
├── README.md            # 项目说明
└── package.json         # 前端依赖
```

---

## ⚠️ 当前限制（需要修复）

### 1. 加密模块为简化版
- `crypto.rs` 中的 `generate_password()` 函数可用
- 但 **Argon2id 密钥派生** 和 **AES-256-GCM 加密** 还未正确实现
- **需要**：集成 `sqlcipher` 或使用 Rust 加密库

### 2. 自动填入为占位实现
- `autofill.rs` 中的 `simulate_keyboard_input()` 在 Windows 上会复制到剪贴板
- **需要**：使用 Windows `SendInput` API 实现真正的键盘模拟

### 3. SQLCipher 集成
- 当前使用原生 SQLite（**未加密！**）
- **需要**：编译 SQLCipher 并静态链接

---

## ✅ 可以先做的任务（即使有编译错误）

### 前端开发（不需要 Rust 编译）
1. 完善 `src/components/` 中的 UI 组件
2. 实现完整的密码库管理流程（前端部分）
3. 添加设置页面
4. 实现主题切换（浅色/深色/系统）

### 设计贡献
1. 创建 UI/UX 设计稿（Figma/Sketch）
2. 导出图标和静态资源
3. 更新 `README.md` 添加截图

---

## 🤝 贡献流程

1. **Fork 仓库**（如果不直接有写权限）
2. **创建分支**：
   ```powershell
   git checkout -b fix/compilation-errors
   ```
3. **修复错误**
4. **提交**：
   ```powershell
   git add .
   git commit -m "fix: Resolve compilation errors"
   ```
5. **推送**：
   ```powershell
   git push origin fix/compilation-errors
   ```
6. **创建 Pull Request**

---

## 📞 联系

- GitHub Issues：https://github.com/sc03209/localpass/issues
- 讨论区：https://github.com/sc03209/localpass/discussions

---

**Happy coding! 🦀💻**
