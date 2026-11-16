# 🦠 Amoeba

**The Single-Celled Language**

Amoeba is a general-purpose programming language built around readable syntax, flexibility, and a foundation for future performance.

Designed to make programming expressive without making the syntax unnecessarily complicated, Amoeba is currently powered by a Rust-based interpreter.

**Version:** `0.1.0`  
**Status:** Early Development  
**Implementation Language:** Rust  
**File Extension:** `.ameba`

---

## ✨ Features

### Variables and Types
- Mutable and immutable declarations.
- Explicit type annotations.
- Runtime type checking.
- Support for numbers, strings, booleans, lists, and tuples.

### Control Flow
- Conditional statements.
- Else-if and else branches.
- Boolean logic with `and`, `or`, and `not`.

### Functions
- Function declarations and calls.
- Multiple parameters.
- Typed and inferred parameters.
- Default parameter values.
- Optional return type declarations.
- Return statements.
- Local function scopes.

### Aliases
- Variable aliases with `valias`.
- Function aliases with `falias`.

### Operators
- Arithmetic: `+`, `-`, `*`, `/`, `%`, `**`
- Comparison: `==`, `!=`, `<`, `>`, `<=`, `>=`
- Logical: `and`, `or`, `not`

### Collections
- Lists.
- Tuples.

---

## 🚀 Getting Started

### Requirements

- [Rust](https://www.rust-lang.org/tools/install)
- Cargo (included with Rust)

### Clone the repository

```bash
git clone https://github.com/Ducklingx2/amoeba.git
cd amoeba
```

### Run an Amoeba program

```bash
cargo run test.ameba
```

Amoeba source files use the `.ameba` extension.

---

## 📖 Syntax

### Variables

```ameba
v int age = 14
v str name = "Vihaan"

>p name
>p age
```

`v` declares a mutable variable.

### Conditionals

```ameba
? (age >= 18)
    >p "Adult"

/ (age >= 13)
    >p "Teenager"

/ 
    >p "Child"
```

### Functions

```ameba
f int Addition(int x, int y = 10)
    r x + y

v int result = Addition(20)

>p result
```

Output:

```text
30
```

### Function Aliases

```ameba
f int Multiply(int x, int y)
    r x * y

falias Multiply as Times

>p Times(5, 4)
```

### Variable Aliases

```ameba
v int score = 100
valias score as points

>p points
```

---

## 🏗️ How It Works

Amoeba currently uses an interpreter written in Rust.

Its execution pipeline consists of three main stages:

1. **Lexer:** Converts source code into tokens.
2. **Parser:** Converts tokens into an Abstract Syntax Tree (AST).
3. **Interpreter:** Executes the resulting statements and expressions.

```text
Amoeba Source (.ameba)
        |
        v
      Lexer
        |
        v
      Parser
        |
        v
       AST
        |
        v
   Interpreter
        |
        v
      Output
```

---

## 🗺️ Roadmap

Amoeba is actively being developed. Planned areas of development include:

- Expanded standard library.
- More advanced collection types.
- Improved error reporting.
- Advanced operators and hyperoperations.
- More powerful type-system features.
- Improved runtime performance.
- Native compilation.
- Embedding support for other applications and languages.

These are development goals, not necessarily features available in this release.

---

## 📦 Release

**Current Version:** `v0.1.0`

This is the initial development release of Amoeba. Expect breaking changes as the language evolves.

---

## 📄 License

See [LICENSE](LICENSE) for licensing information.

---

**Amoeba**  
*Small language. Big ambitions.*
