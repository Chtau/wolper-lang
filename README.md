# Wolper(dinger) Language

Wolper is a sample programming language implementation to show how different concepts can be
used to implement a fully functional language that uses a stack-based virtual machine and
compiles source code into instructions (which can be easily translated to bytecode).

The language in its current state is not meant to be used in production, but as a starting point
or for reference when creating a domain-specific programming language.

You can check out the `test_scripts` folder to see the syntax and some features of the language in action.

## Features

- Variables, integer and string values, arithmetic, and comparisons
- Conditional statements and `while` loops
- Functions with parameters and return values
- Classes with fields, methods, and private members
- Error handling with `throw` and `try`/`catch`
- Built-in input, output, assertions, and file operations
- Source mapping and optional compiler and VM traces

## Getting started

Install a Rust toolchain that supports the 2024 edition, then run an example from the repository root:

```sh
cargo run -- test_scripts/increment.wo
```

You can also pass source code directly:

```sh
cargo run -- 'print("Hello, Wolper!");'
```

Run `cargo run -- --help` for the available options, and `cargo test` to run the test suite.

## Thoughts

Wolper has the parser and compiler in the runtime. This allows for an easier development
workflow, but a split between the parser, compiler and VM could make the VM run faster because
the compiler would not need to run before every code execution. At the same time, this raises
the question of whether the language should get some sort of reflection, because in this case
the runtime would need to be able to interpret the code again.

A type system could be integrated by extending the source map with real field, class and function
types and checking them at each call site in the compiler.

## License

Wolper is available under the [MIT License](LICENSE). Copyright Christoph Taucher.
