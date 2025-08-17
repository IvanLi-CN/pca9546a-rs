# Contributing to PCA9546A Driver

Thank you for your interest in contributing to the PCA9546A driver! This document provides guidelines and information for contributors.

## 🚀 Getting Started

### Prerequisites

- Rust (latest stable version)
- Git
- Node.js or Bun (for development tools)

### Setup Development Environment

1. Clone the repository:
   ```bash
   git clone https://github.com/IvanLi-CN/pca9546a-rs.git
   cd pca9546a-rs
   ```

2. Install development tools:
   ```bash
   ./setup-code-quality.sh
   ```

3. Verify everything works:
   ```bash
   cargo test --no-default-features
   cargo test --features async
   ```

## 📝 Development Workflow

### Code Style

- Use `cargo fmt` to format your code
- Run `cargo clippy` to check for common issues
- Follow Rust naming conventions
- Add documentation for all public APIs

### Testing

- Write tests for new functionality
- Ensure both sync and async modes are tested
- Run the full test suite before submitting:
  ```bash
  cargo test --no-default-features
  cargo test --features async
  ```

### Documentation

- Add doc comments for all public APIs
- Include examples in documentation
- Update README.md if adding new features
- Ensure `cargo doc` builds without warnings

## 🔄 Submitting Changes

### Commit Messages

We use [Conventional Commits](https://www.conventionalcommits.org/). Format your commits as:

```
type(scope): description

[optional body]

[optional footer]
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes
- `refactor`: Code refactoring
- `test`: Test changes
- `chore`: Maintenance tasks

Examples:
```
feat: add support for multiple channel selection
fix: handle invalid channel values correctly
docs: update README with new examples
```

### Pull Request Process

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/your-feature-name`
3. Make your changes
4. Add tests for new functionality
5. Ensure all tests pass
6. Update documentation if needed
7. Commit your changes with conventional commit messages
8. Push to your fork: `git push origin feature/your-feature-name`
9. Create a Pull Request

### Pull Request Guidelines

- Provide a clear description of the changes
- Reference any related issues
- Include tests for new functionality
- Ensure CI passes
- Update documentation if needed

## 🐛 Reporting Issues

When reporting issues, please include:

- Rust version
- Operating system
- Hardware setup (if relevant)
- Minimal code example that reproduces the issue
- Expected vs actual behavior

## 💡 Feature Requests

We welcome feature requests! Please:

- Check if the feature already exists
- Describe the use case clearly
- Provide examples of how it would be used
- Consider if it fits the scope of this library

## 📚 Code Organization

```
src/
├── lib.rs          # Main library code
tests/              # Integration tests (if any)
examples/           # Usage examples (if any)
.github/
├── workflows/      # CI/CD configuration
docs/               # Additional documentation (if any)
```

## 🔧 Development Tools

The project uses several tools to maintain code quality:

- **rustfmt**: Code formatting
- **clippy**: Linting
- **lefthook**: Git hooks
- **commitlint**: Commit message validation
- **markdownlint**: Markdown formatting
- **cargo-tarpaulin**: Code coverage

These are automatically installed by the setup script and run via git hooks.

## 📄 License

By contributing to this project, you agree that your contributions will be licensed under the MIT License.

## 🙏 Recognition

Contributors will be recognized in the project's documentation and release notes.

## ❓ Questions

If you have questions about contributing, feel free to:

- Open an issue for discussion
- Check existing issues and discussions
- Review the documentation

Thank you for contributing! 🎉
