# sealenv

A lightweight, local encrypted CLI secret manager built in Rust. `sealenv` keeps your environment variables encrypted at rest using AES-256-GCM in a centralized SQLite database and injects them into child processes at runtime without ever writing plaintext `.env` files to disk.

## Features

- **Project-scoped encryption:** Every project gets its own randomly generated 256-bit master key.
- **Key verification:** Stores an encrypted `__verify__` entry (`"OK"`) to validate your master key before any read/write operation.
- **Silent input:** Uses `rpassword` so your master key is never echoed to the terminal.
- **Memory hygiene:** Uses `zeroize` to wipe master keys from memory as soon as they are no longer needed.
- **Centralized storage:** Keeps all projects in a single SQLite database inside your OS local data directory (`~/.local/share/sealenv/sealenv.db` on Linux, `%LOCALAPPDATA%\sealenv\sealenv.db` on Windows) so secrets are never accidentally committed to Git.
- **Safe execution:** Decrypts secrets in memory and injects them directly into the target command's environment.

## Installation

Make sure you have [Rust](https://rustup.rs/) installed, then clone and install locally:

```bash
cargo install --git [https://github.com/thegears/sealenv](https://github.com/thegears/sealenv)
```

## Usage

### 1. Initialize a project

Generates a new 256-bit master key for the current directory/project and prints it once in hex format.

```bash
sealenv setup
```

> **Note:** Save this master key somewhere safe. It is not stored anywhere and cannot be recovered if lost.

### 2. Add a secret

Prompts for your master key silently, verifies it, encrypts the value, and saves it to the database.

```bash
sealenv add API_KEY your_secret_value
```

### 3. Run a command with secrets

Decrypts all secrets for the current project and passes them as environment variables to your command.

```bash
sealenv run -- npm run dev
```

_(Use `--` before the target command so flags like `-p` or `--port` are passed directly to it instead of `sealenv`.)_

## Tech Stack

- [Rust](https://www.rust-lang.org/)
- [`clap`](https://crates.io/crates/clap) — CLI argument parsing
- [`rusqlite`](https://crates.io/crates/rusqlite) — SQLite persistence
- [`aes-gcm`](https://crates.io/crates/aes-gcm) — Authenticated encryption
- [`zeroize`](https://crates.io/crates/zeroize) — Secure memory wiping
- [`rpassword`](https://crates.io/crates/rpassword) — Hidden password prompts
- [`dirs`](https://crates.io/crates/dirs) — Cross-platform local data paths
- [`hex`](https://crates.io/crates/hex) — Key encoding/decoding
- [`color-eyre`](https://crates.io/crates/color-eyre) — Error reporting

## Security Notes

- Master keys are generated randomly per project and never saved to disk.
- Master keys and intermediate key buffers are zeroized in memory after use.
- Each secret uses a unique 12-byte nonce.
- Secrets are only decrypted in memory right before spawning the child process.

## License

MIT
