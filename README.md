sealenv

A lightweight, secure CLI tool written in Rust for managing and encrypting environment variables locally using a project-specific master key.

Secrets are encrypted at rest in a centralized SQLite database and decrypted only in memory when injected into a child process.

Features

Project-Specific Encryption: Each project is initialized with its own 256-bit master key.

Key Verification: Stores an encrypted **verify** entry to validate the master key before any operation.

Silent Password Input: Prompts for the master key securely without echoing it to the terminal.

Centralized Storage: Stores all encrypted secrets in your local data directory (~/.local/share/sealenv/sealenv.db on Linux, AppData/Local/sealenv/sealenv.db on Windows) so nothing leaks into your Git repositories.

Safe Execution: Injects decrypted environment variables directly into the target command without writing .env files to disk.

Installation

Make sure you have Rust installed, then clone and install locally:

git clone https://github.com/<your-username>/sealenv.git
cd sealenv
cargo install --path .

Usage

1. Initialize a Project

Run setup inside your project directory to generate a new master key:

sealenv setup

Important: Save the generated hex master key somewhere safe. It cannot be recovered if lost.

2. Add a Secret

Add or update an encrypted environment variable for the current project:

sealenv add API_KEY your_secret_value

You will be prompted to enter the project's master key.

3. Run a Command with Secrets

Decrypt your project's secrets and inject them as environment variables into any command:

sealenv run -- npm run dev

(If running via Cargo during development, use cargo run -- run -- npm run dev.)

Security Note

Your master key is never saved to disk.

Values are decrypted only for the lifetime of the child process.

The centralized database only contains ciphertexts and nonces.
