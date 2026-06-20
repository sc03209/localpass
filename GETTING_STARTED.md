# LocalPass 开发指南

## 🛠️ 环境设置

### 1. 安装 Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 2. 安装 Node.js 和 pnpm

```bash
# 安装 Node.js (18+)
# macOS
brew install node

# 安装 pnpm
npm install -g pnpm
```

### 3. 安装 Tauri CLI

```bash
cargo install tauri-cli --version "^2.0"
```

### 4. 安装系统依赖

#### macOS
```bash
# 安装 Xcode Command Line Tools
xcode-select --install

# 安装 WebKit2 (如果需要)
brew install webkit2gtk
```

#### Windows
- 安装 [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
- 安装 [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)

#### Linux (Ubuntu/Debian)
```bash
sudo apt update
sudo apt install libwebkit2gtk-4.0-dev \
    build-essential \
    curl \
    wget \
    libssl-dev \
    libgtk-3-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev
```

---

## 🚀 启动开发模式

```bash
# 克隆仓库
git clone https://github.com/yourusername/localpass.git
cd localpass

# 安装前端依赖
pnpm install

# 启动开发模式（Vite + Tauri）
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
│   │   ├── crypto.rs       # 加密/解密模块
│   │   ├── vault.rs        # 密码库管理
│   │   ├── autofill.rs    # 自动填入逻辑
│   │   └── error.rs        # 错误类型定义
│   ├── Cargo.toml        # Rust 依赖配置
│   └── tauri.conf.json   # Tauri 配置文件
│
├── src/                  # Svelte 前端
│   ├── components/        # UI 组件
│   │   ├── LockScreen.svelte   # 主密码输入界面
│   │   ├── Header.svelte       # 顶部导航栏
│   │   ├── Sidebar.svelte      # 侧边栏
│   │   └── MainContent.svelte  # 主内容区
│   ├── stores/            # 状态管理（Svelte stores）
│   │   └── vault.ts          # 密码库状态
│   ├── lib/              # 工具库
│   │   └── tauri.ts         # Tauri API 封装
│   ├── types.ts          # TypeScript 类型定义
│   ├── App.svelte       # 主应用组件
│   ├── main.ts           # 前端入口
│   └── styles/
│       └── global.css    # 全局样式
│
├── static/               # 静态资源（待添加图标等）
├── dist/                 # 构建产物（gitignore）
├── README.md            # 项目说明
├── CONTRIBUTING.md     # 贡献指南
├── CODE_OF_CONDUCT.md   # 行为准则
├── LICENSE              # AGPL v3 许可证
├── package.json         # 前端依赖配置
├── vite.config.ts      # Vite 配置
├── tailwind.config.js   # Tailwind CSS 配置
├── tsconfig.json       # TypeScript 配置
└── svelte.config.js   # Svelte 配置
```

---

## 🔧 常用命令

### 前端开发

```bash
# 启动 Vite 开发服务器（仅前端）
pnpm dev

# 构建前端（生产模式）
pnpm build

# 预览构建产物
pnpm preview
```

### Tauri 开发

```bash
# 启动开发模式（前端 + 后端）
pnpm tauri dev

# 构建生产版本
pnpm tauri build

# 仅构建前端并嵌入 Tauri
pnpm build && pnpm tauri build
```

---

## 🐛 调试

### 前端调试

1. 启动 `pnpm dev`
2. 打开浏览器访问 `http://localhost:5173`
3. 使用浏览器开发者工具（F12）

### 后端调试

1. 启动 `pnpm tauri dev`
2. 在 Rust 代码中添加 `dbg!()` 或 `tracing::debug!()`
3. 日志会输出到终端

### 查看 Tauri 日志

```bash
# macOS
RUST_LOG=debug pnpm tauri dev

# Windows (PowerShell)
$env:RUST_LOG="debug"; pnpm tauri dev

# Linux
RUST_LOG=debug pnpm tauri dev
```

---

## 📝 代码规范

### Rust

- 使用 `rustfmt` 格式化代码：`cargo fmt`
- 使用 `clippy` 检查代码：`cargo clippy`

### TypeScript / Svelte

- 使用 `eslint` 检查代码（待配置）
- 使用 Prettier 格式化代码（待配置）

---

## 🤝 贡献流程

1. Fork 仓库
2. 创建功能分支：`git checkout -b feature/your-feature`
3. 提交变更：`git commit -m "feat: add your feature"`
4. 推送到 Fork：`git push origin feature/your-feature`
5. 创建 Pull Request

---

## 📞 联系我们

- GitHub Issues: [Report bugs](https://github.com/yourusername/localpass/issues)
- GitHub Discussions: [Ask questions](https://github.com/yourusername/localpass/discussions)
- Email: hello@localpass.app

---

**Happy coding! 🦀💻**
