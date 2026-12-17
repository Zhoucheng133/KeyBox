# KeyBox

<img src="src-tauri/icons/icon.png" width="100" alt="KeyBox icon" />

[English](./documents/en.md) | 简体中文

一个本地优先的桌面密码管理器。每个密码库都是独立的加密 SQLite 文件，你可以把它保存在自己选择的位置。

> [!NOTE]
> 本项目主要由 **Vibe Coding** 完成。如果你发现问题，欢迎提交 Issue 或 PR。

## 功能特性

- **本地密码库**：创建或打开本地 `.sqlite` / `.db` / `.sqlite3` 密码库文件。
- **主密码保护**：使用主密码解锁密码库；主密码可在应用内修改。
- **密码记录管理**：新增、编辑、删除、搜索记录，支持名称、用户名、邮箱和密码字段。
- **便捷操作**：一键复制用户名/邮箱/密码，支持显示/隐藏密码。
- **启动体验**：记录最近打开的密码库，可选启动时自动打开上次使用的密码库（仍需输入主密码）。
- **拖拽打开**：可将密码库文件拖拽到启动页直接打开。
- **外观与语言**：支持浅色 / 深色 / 跟随系统主题，内置 English、简体中文、繁體中文。
- **桌面应用**：基于 Tauri 2 构建，数据保存在本机，不依赖云服务。

## 截图

<img src="screenshots/cn/cn1.png" width="600px" alt="Screenshot CN 1">

<img src="screenshots/cn/cn2.png" width="600px" alt="Screenshot CN 1">

## 安全说明

- 密码库文件使用应用专用格式（`KBX1`）存储。
- 主密码通过 Argon2id 派生包装密钥，用于保护密码库的数据密钥。
- 记录内容使用 XChaCha20-Poly1305 加密后存储在 SQLite 中。
- 请妥善保管主密码；主密码丢失后，密码库中的数据无法恢复。

> 安全提示：KeyBox 旨在提供本地加密存储，但仍建议你定期备份密码库文件，并在可信设备上使用。

## 技术栈

- **前端**：Vue 3、TypeScript、Vite、Pinia、Vue I18n、Tailwind CSS
- **桌面端**：Tauri 2
- **后端**：Rust、SQLite（rusqlite）、Argon2、XChaCha20-Poly1305

## 开发环境

开始前请先准备：

- [Bun](https://bun.sh/)
- [Rust](https://www.rust-lang.org/tools/install)
- [Tauri 系统依赖](https://tauri.app/start/prerequisites/)

## 本地运行

```bash
# 安装依赖
bun install

# 启动桌面开发模式
bun run tauri dev
```

## 构建

```bash
# 构建前端
bun run build

# 构建桌面应用安装包
bun run tauri build
```

构建产物由 Tauri 生成，具体输出目录取决于目标平台。

## 项目结构

```text
.
├── src/                 # Vue 前端（界面、状态、i18n）
├── src-tauri/           # Tauri / Rust 后端（窗口、命令、加密与数据库）
├── public/              # 静态资源
└── package.json
```

## 使用说明

1. 启动应用后，选择“创建密码库”或“打开密码库”。
2. 创建时设置主密码；打开已有密码库时输入主密码解锁。
3. 在密码库中添加记录，并按需复制或编辑字段。
4. 离开前可手动锁定密码库。

## 许可证

本项目基于 [MIT License](./LICENSE) 开源。
