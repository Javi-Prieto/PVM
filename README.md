# PVM: Stack-Based Virtual Machine in Rust

![Rust Logo](https://img.shields.io/badge/Rust-1.80.1-orange?style=flat&logo=rust)
[![GitHub release](https://img.shields.io/badge/Javier_Prieto-PVM-darkred?logo=github)](https://github.com/Javi-Prieto)

If you want to read the spanish version [README_ES.md](README_ES.md)

PVM (PO Virtual Machine) is a stack-based virtual machine implemented in Rust, designed to simulate the behavior of a simple CPU executing a custom machine language. This project is part of the "Zero to Emulator" roadmap, focused on learning low-level programming, memory management, and instruction execution cycles (fetch-decode-execute).

Inspired by virtual machine concepts like the JVM or stack architectures. It supports arithmetic, logical, control flow operations, and limited RAM management (0-255 indices).

## 📋 Description

PVM executes programs written in a custom assembly language (`.pasm` files), which are interpreted and converted into an opcode vector for execution on the virtual CPU.

### Main Components:
- **Virtual CPU (`cpu.rs`)**: Handles the execution cycle, operand stack, and operations like `PUSH`, `ADD`, `JMP`, etc.
- **RAM (`ram.rs`)**: A simple map (`HashMap<i32, i32>`) to store values in memory, with support for indices from 0 to 255.
- **File Interpreter (`interpreter.rs`)**: Parses `.pasm` files and translates instructions to opcodes, handling jumps based on line numbers.
- **Definitions (`definitions.rs`)**: Constants for opcodes (e.g., `PUSH = 0xFF`).
- **Main Entry (`main.rs`)**: Entry point that receives a `.pasm` file as argument and executes the program.

### Supported Instruction Set:
| Category           | Instructions                           | Description |
|--------------------|----------------------------------------|-------------|
| **Stack Management** | PUSH N, POP, DUP                    | Push/pop values or duplicate the top of the stack. |
| **Arithmetic**     | ADD, SUB, MUL, DIV                    | Binary operations on the top two stack values. |
| **Logic**          | NOT, AND, OR, ISEQ, ISGT, ISGE        | Boolean operations and comparisons (0 = false, >0 = true). |
| **Control Flow**   | JMP N, JIF N                          | Unconditional or conditional jump (if stack top ≠ 0). |
| **Memory**         | LOAD N, STORE N                       | Load/store values from/to RAM at index N. |
| **Termination**    | END                                   | Ends execution. |

The stack uses a `Vec<i32>` for efficiency, and RAM returns 0 by default for uninitialized indices.

## 🛠 Installation

To install the project, you must first have Rust installed.

1. Clone the repository:
   ```
   git clone https://github.com/your-username/pvm-stack-vm.git
   cd pvm-stack-vm
   ```

2. Compile the project:
   ```
   cargo build
   ```

## 📖 Usage

Run PVM by passing a `.pasm` file as an argument. The program will interpret the file, execute the instructions, and display the resulting stack (or errors if they occur).

### Basic Command:
```
cargo run <file.pasm>
```

- If no file is provided, an error message is displayed.
- Output: Prints the final stack as a vector (e.g., `[10, 20]`) or detailed errors (e.g., "Not enough arguments in the stack").

### `.pasm` File Format:
Each line represents an instruction, followed by an operand if necessary (separated by space). Example `test.pasm` file:
```
PUSH 5
PUSH 3
ADD
PUSH 2
MUL
STORE 0
LOAD 0
END
```

- Empty lines are ignored.
- Jumps (`JMP N`, `JIF N`) use file line numbers (the interpreter translates them to opcode indices).

## 🔍 Advanced Examples

### Program with Conditional Jump:
`test_loop.pasm` file (increments a value until ≥10):
```
PUSH 0
STORE 0
LOAD 0
PUSH 10
ISGE
JIF 9
LOAD 234
JMP 17 
PUSH 1
PUSH 15
ADD
STORE 0
PUSH 255
STORE 234
PUSH 1
JIF 3
END
```
Execute with `cargo run test_loop.pasm`. Result: Stack [255], and empty RAM.

## 📝 Final Notes

This project is an educational step towards more complex emulators like CHIP-8 or Game Boy.
