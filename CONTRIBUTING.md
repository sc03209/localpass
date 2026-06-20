# Contributing to LocalPass

Thank you for your interest in contributing to LocalPass! This document provides guidelines and instructions for contributing.

## 📋 Code of Conduct

By participating in this project, you agree to abide by our [Code of Conduct](CODE_OF_CONDUCT.md).

## 🚀 Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/yourusername/localpass.git`
3. Create a new branch: `git checkout -b feature/your-feature-name`
4. Make your changes
5. Commit: `git commit -m "Add: your feature description"`
6. Push: `git push origin feature/your-feature-name`
7. Create a Pull Request

## 📝 Commit Message Format

We follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

- `feat:` - A new feature
- `fix:` - A bug fix
- `docs:` - Documentation only changes
- `style:` - Changes that do not affect the meaning of the code
- `refactor:` - A code change that neither fixes a bug nor adds a feature
- `test:` - Adding missing tests or correcting existing tests
- `chore:` - Changes to the build process or auxiliary tools

## 🔒 Security

**⚠️ NEVER commit sensitive data:**
- No real passwords or personal data
- No API keys or tokens
- No database files with real data

If you discover a security vulnerability, please email [security@localpass.app](mailto:security@localpass.app) instead of creating a public issue.

## 🧪 Testing

Before submitting your PR:
1. Run existing tests: `cargo test` (backend) / `pnpm test` (frontend)
2. Test manually in dev mode: `pnpm tauri dev`
3. Ensure the app builds successfully: `pnpm tauri build`

## 📂 Project Structure

```
localpass/
├── src-tauri/       # Rust backend
│   ├── src/
│   │   ├── main.rs          # App entry
│   │   ├── commands.rs     # Tauri commands
│   │   ├── crypto.rs       # Encryption module
│   │   ├── vault.rs        # Password vault
│   │   └── autofill.rs    # Autofill logic
│   └── Cargo.toml
├── src/               # Svelte frontend
│   ├── components/    # UI components
│   ├── stores/        # State management
│   ├── lib/           # Utilities
│   └── types.ts       # TypeScript types
├── static/            # Static assets
└── README.md
```

## 💬 Discussion

- Use [GitHub Discussions](https://github.com/yourusername/localpass/discussions) for questions
- Use [GitHub Issues](https://github.com/yourusername/localpass/issues) for bug reports and feature requests

## 📄 License

By contributing, you agree that your contributions will be licensed under the AGPL v3 license.
