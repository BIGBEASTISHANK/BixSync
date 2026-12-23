# Contributing to BixSync

First of all, thank you for considering contributing to BixSync! Every contribution, whether it's a bug fix, feature enhancement, documentation improvement, or suggestion, is appreciated.

We welcome contributions from everyone and aim to maintain a friendly, respectful, and collaborative community.

## Getting Started

Before contributing, make sure you have:

- A GitHub account.
- Git installed on your system.
- The necessary development environment for BixSync.
- A basic understanding of the project.

## How to Contribute

### 1. Fork the Repository

Fork the BixSync repository to your GitHub account.

### 2. Clone Your Fork

Clone your fork to your local machine:

```bash
git clone https://github.com/YOUR-USERNAME/BixSync.git
cd BixSync
```

### 3. Create a Branch

Create a new branch for your changes:

```bash
git checkout -b feature/your-feature-name
```

Use descriptive branch names, such as:

- `feature/add-new-feature`
- `fix/resolve-sync-issue`
- `docs/update-readme`

### 4. Make Your Changes

- Follow the existing project structure and coding conventions.
- Keep changes focused and easy to review.
- Write clean, readable, and maintainable code.
- Update documentation when necessary.
- Test your changes before submitting.

### 5. Commit Your Changes

Use the commit keywords defined in the [Commit Messages](#commit-messages) section.

Example:

```bash
git add .
git commit -m "[FEAT] Add file synchronization"
```

### 6. Push Your Changes

Push your branch to your fork:

```bash
git push origin feature/your-feature-name
```

### 7. Open a Pull Request

- Open the BixSync repository on GitHub.
- Create a pull request from your branch.
- Provide a clear and descriptive title.
- Explain what you changed and why.
- Link any related issues.
- Wait for review and address feedback if needed.

## Coding Standards

Please follow these naming conventions to maintain consistency and readability across BixSync.

### Variables

- `camelCase`: Mutable variables.
- `SCREAMING_SNAKE_CASE`: Constants and immutable variables.

### Functions

- `PascalCase`: User-defined functions.
- SCREAMING_SNAKE_CASE: User-defined function used as const variable
- `camelCase`: Built-in functions (when necessary).

### Classes and Types

- `PascalCase`: Classes, constructors, and types.

### Files

- `camelCase`

### General Guidelines

- Prefer readable and maintainable code over unnecessary complexity.
- Avoid duplicate or redundant code.
- Use meaningful names for variables, functions, classes, and files.
- Follow the conventions of the language or framework where applicable.
- Do not introduce unrelated changes in your contributions.

## Commit Messages

Use the following keywords at the beginning of commit messages:

| Keyword      | Description                                             |
| ------------ | ------------------------------------------------------- |
| `[FEAT]`     | New feature                                             |
| `[FIX]`      | Minor bug fix                                           |
| `[PATCH]`    | Major bug fix                                           |
| `[UPDATE]`   | Update existing functionality                           |
| `[REFACTOR]` | Code improvement without behavior changes               |
| `[DOCS]`     | Documentation updates                                   |
| `[CRITICAL]` | High-severity or urgent changes, often security-related |
| `[OTHER]`    | Changes that don't fit into the above categories        |

**Examples:**

```bash
[FEAT] Add file synchronization
[FIX] Resolve sync status issue
[PATCH] Fix major synchronization failure
[UPDATE] Improve sync performance
[REFACTOR] Simplify configuration handling
[DOCS] Update installation guide
[CRITICAL] Address security vulnerability
[OTHER] Update project metadata
```

Keep commit messages short, meaningful, and descriptive.

## Documentation Contributions

Documentation improvements are always welcome!

You can help by:

- Fixing typos and grammatical errors.
- Improving explanations.
- Adding examples and instructions.
- Updating outdated information.
- Improving existing documentation structure.

## Code of Conduct

By participating in BixSync, you agree to follow our [Code of Conduct](CODE_OF_CONDUCT.md).

Please be respectful, constructive, and considerate when interacting with other contributors.

## Thank You!

Thank you for taking the time to contribute to BixSync. Every contribution helps improve the project and makes it better for everyone.

**Happy Contributing!** ❤️
