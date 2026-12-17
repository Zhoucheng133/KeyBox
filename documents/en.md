# KeyBox

<img src="../src-tauri/icons/icon.png" width="100" alt="KeyBox icon" />

English | [简体中文](../README.md)

A local-first desktop password manager. Each vault is a standalone encrypted SQLite file that you can store wherever you want.

> [!NOTE]
> This project was mainly built through **vibe coding**. If you find an issue, feel free to open an Issue or PR.

## Features

- **Local vaults**: Create or open local `.sqlite` / `.db` / `.sqlite3` vault files.
- **Master password protection**: Unlock vaults with a master password; change the master password from within the app.
- **Password entry management**: Add, edit, delete, and search entries with name, username, email, and password fields.
- **Convenient actions**: Copy username/email/password with one click, and show/hide passwords.
- **Startup experience**: Keeps recently opened vaults and can optionally reopen the last vault on startup (the master password is still required).
- **Drag and drop**: Drop a vault file onto the startup screen to open it.
- **Appearance & language**: Light / Dark / System theme, with English, Simplified Chinese, and Traditional Chinese built in.
- **Desktop app**: Built with Tauri 2. Data stays on your device, with no cloud service required.

## Screenshots

<img src="../screenshots/en/en1.png" width="600px" alt="Screenshot EN 1">

<img src="../screenshots/en/en2.png" width="600px" alt="Screenshot EN 1">

## Security Notes

- Vault files use an app-specific format (`KBX1`).
- The master password derives a wrapping key with Argon2id to protect the vault data key.
- Record contents are encrypted with XChaCha20-Poly1305 and stored in SQLite.
- Keep your master password safe. If it is lost, the data in the vault cannot be recovered.

> Security note: KeyBox is designed for local encrypted storage. You should still back up your vault files regularly and use it on trusted devices.

## Tech Stack

- **Frontend**: Vue 3, TypeScript, Vite, Pinia, Vue I18n, Tailwind CSS
- **Desktop**: Tauri 2
- **Backend**: Rust, SQLite (rusqlite), Argon2, XChaCha20-Poly1305

## Prerequisites

Before you start, make sure you have:

- [Bun](https://bun.sh/)
- [Rust](https://www.rust-lang.org/tools/install)
- [Tauri system dependencies](https://tauri.app/start/prerequisites/)

## Local Development

```bash
# Install dependencies
bun install

# Start desktop development mode
bun run tauri dev
```

## Build

```bash
# Build frontend
bun run build

# Build desktop bundles
bun run tauri build
```

Build artifacts are produced by Tauri and the output location depends on the target platform.

## Project Structure

```text
.
├── src/                 # Vue frontend (UI, state, i18n)
├── src-tauri/           # Tauri / Rust backend (window, commands, crypto, database)
├── public/              # Static assets
└── package.json
```

## Usage

1. Launch the app and choose **Create vault** or **Open vault**.
2. Set a master password when creating a vault, or enter it to unlock an existing vault.
3. Add records to the vault and copy/edit fields as needed.
4. Lock the vault manually before leaving.

## License

This project is licensed under the [MIT License](./LICENSE).
