# Contributing to Dear ImRust

Thank you for your interest in contributing to Dear ImRust! This document provides guidelines for contributing to the project.

## Code of Conduct

This project follows the [Contributor Covenant Code of Conduct](https://www.contributor-covenant.org/version/2/1/code_of_conduct/). By participating, you are expected to uphold this code.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/ale-ratalife/Dear-ImRust.git`
3. Create a branch: `git checkout -b my-feature`
4. Make your changes
5. Run tests: `cargo test`
6. Run clippy: `cargo clippy --all-targets --all-features`
7. Format code: `cargo fmt --all`
8. Commit your changes
9. Push to your fork
10. Create a Pull Request

## Development Setup

### Prerequisites

- Rust 1.75+
- Cargo
- Git

### Building

```bash
# Build all crates
cargo build --workspace

# Build with all features
cargo build --workspace --all-features

# Run tests
cargo test --workspace

# Run examples
cargo run --example basic
```

## Contribution Guidelines

### Code Style

- Follow Rust standard formatting (`cargo fmt`)
- Pass clippy checks (`cargo clippy`)
- Write documentation for public APIs
- Use meaningful variable and function names
- Keep functions small and focused

### Commit Messages

Follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `perf`: Performance improvements
- `test`: Adding tests
- `chore`: Maintenance tasks

Example:
```
feat(widgets): add new slider widget with logarithmic scale

Adds a new slider widget that supports logarithmic scaling
for better handling of wide value ranges.

Closes #123
```

### Pull Requests

1. Ensure your PR targets the `main` branch
2. Keep PRs focused on a single change
3. Write clear PR descriptions
4. Link related issues
5. Ensure all CI checks pass
6. Request review from maintainers

### Testing

- Add tests for new functionality
- Run existing tests before submitting
- Test with multiple backends if possible
- Test on different platforms if possible

### Documentation

- Update README.md for new features
- Add doc comments to public APIs
- Update CHANGELOG.md for notable changes
- Consider adding examples for complex features

## Architecture

Dear ImRust follows the same architecture as Dear ImGui:

```
Application
    │
    ▼
imgui-core (Context, UI, Widgets, Drawing, Fonts, Tables)
    │
    ├── Platform Backend (Winit, SDL, GLFW, etc.)
    │
    └── Renderer Backend (Vulkan, OpenGL, WebGPU, etc.)
```

### Core Principles

1. **Immediate Mode**: No retained state between frames
2. **Minimal Dependencies**: Core has minimal external dependencies
3. **Portability**: Works with any rendering backend
4. **Performance**: Optimized for real-time applications
5. **Flexibility**: Highly customizable styling and behavior

## Porting from Dear ImGui

When porting features from Dear ImGui:

1. Maintain API compatibility where possible
2. Adapt C++ patterns to Rust idioms
3. Use Rust's type system for safety
4. Leverage Rust's ownership model
5. Document any deviations from the original API

## Reporting Issues

- Use the issue tracker
- Provide minimal reproduction cases
- Include version information
- Specify platform and backend
- Include relevant logs/error messages

## Feature Requests

- Open an issue with the `enhancement` label
- Describe the use case
- Consider implementation complexity
- Discuss API design before implementing

## License

By contributing, you agree that your contributions will be licensed under the MIT License.

## Questions?

- Open a discussion on GitHub
- Check existing issues and PRs
- Review the documentation

Thank you for contributing to Dear ImRust!