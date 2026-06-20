# LocalPass

> 本地优先、开源、安全的密码管理器

![License: AGPL v3](https://img.shields.io/badge/license-AGPL%20v3-blue.svg)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg)

## ✨ 特性

- 🔒 **本地优先**：所有密码数据保存在本地，不联网，不上传
- 🛡️ **安全可靠**：使用 Rust 编写核心模块，内存安全；AES-256-GCM 加密
- 🚀 **全局自动填入**：无需浏览器插件，在任意应用中均可自动填入密码
- 🎨 **现代化界面**：Svelte + Tailwind CSS，支持自定义主题
- 📂 **无缝迁移**：支持从 1Password / Bitwarden / LastPass 导入数据
- 🔑 **物理恢复密钥**：不使用「用密码管密码」的不安全设计
- 🌐 **开源可审计**：AGPL v3 许可证，代码完全透明

## 📸 截图

（待添加）

## 🚀 快速开始

###  prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (1.77+)
- [Node.js](https://nodejs.org/) (18+)
- [pnpm](https://pnpm.io/) (推荐)

### 开发模式

```bash
# 克隆仓库
git clone https://github.com/yourusername/localpass.git
cd localpass

# 安装前端依赖
pnpm install

# 启动开发模式（会自动启动 Vite + Tauri）
pnpm tauri dev
```

### 构建生产版本

```bash
# 构建前端
pnpm build

# 打包应用
pnpm tauri build
```

## 📚 技术栈

| 层级 | 技术 |
|------|------|
| **桌面框架** | Tauri v2 |
| **前端** | Svelte + TypeScript + Tailwind CSS |
| **后端** | Rust |
| **加密** | Argon2id (密钥派生) + AES-256-GCM (数据加密) |
| **数据库** | SQLCipher (加密 SQLite) |

## 🔧 配置

配置文件位于：`~/.localpass/config.json`

```json
{
  "auto_lock_timeout": 300,
  "clipboard_clear_timeout": 30,
  "global_hotkey": "Ctrl+Shift+Space",
  "theme": "system",
  "language": "zh-CN"
}
```

## 📦 数据迁移

支持从以下密码管理器导入数据：

- 1Password (`.1pux` 导出文件)
- Bitwarden (`.json` 导出文件)
- LastPass (`.csv` 导出文件)
- KeePassXC (`.csv` 通用导出)
- Chrome / Edge (`.csv` 导出)

## 🤝 贡献

欢迎贡献！请阅读 [CONTRIBUTING.md](CONTRIBUTING.md) 了解详情。

## 📄 许可证

本项目采用 **AGPL v3** 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情。

## 🙏 致谢

- [Tauri](https://tauri.app/) - 优秀的桌面应用框架
- [KeePassXC](https://keepassxc.org/) - 本地密码管理器的先驱
- [1Password](https://1password.com/) - 自动填入体验的标杆
