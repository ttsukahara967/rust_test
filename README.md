# Rust Sample Project (Mac)

This repository shows how to install Rust on macOS and run a simple sample program.

## Prerequisites

- macOS
- Homebrew is recommended for easy installation

## 1. Install Rust

Open Terminal and run these commands:

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
brew install rustup
rustup default stable
```

## 2. Verify `cargo` and `rustc`

Confirm that Rust is installed correctly:

```bash
cargo --version
rustc --version
```

## 3. Run the project

From the repository root, run:

```bash
cd path/to/your/project
cargo run
```

## 4. Expected output

Running the project should produce output similar to this:

```text
Rust language quick tour examples
-- control examples --
if: x < 10 (x = 5)
if-else: y is even (y = 6)
for: n = 1
for: n = 2
for: n = 3
for: n = 4
match: two
array: first = 10, len = 3
array by index: arr[0] = 10
array by index: arr[1] = 20
array by index: arr[2] = 30
slice from array: len = 3
slice value: 10
slice value: 20
slice value: 30
slice from vec: [5, 6]
sum slice_all = 60
sum mid_slice = 11
greet: Hello, Alice!
before increment: 3
after increment: 4
-- ownership examples --
moved s2 = hello
s3 = world, s4 = world
mutable borrow changed num = 15
after borrow, num = 15
got ownership back: owned
returned ownership: owned here, len = 10
person: Bob is 30 years old
after birthday: Bob is 31 years old
-- enum examples --
Color is Red
Debug print c2: Blue(10, 20, 30)
```

## 5. Notes

`cargo run` builds and runs the project in one step. Each run rebuilds the latest source.

To build only:

```bash
cargo build
```

To run only:

```bash
cargo run
```
