# PVM: Stack-Based Virtual Machine in Rust

![Rust Logo](https://img.shields.io/badge/Rust-1.80.1-orange?style=flat&logo=rust)
[![GitHub release](https://img.shields.io/badge/Javier_Prieto-PVM-darkred?logo=github)](https://github.com/Javi-Prieto)

PVM (PO Virtual Machine) es una máquina virtual basada en pila implementada en Rust, diseñada para simular el comportamiento de una CPU simple ejecutando un lenguaje de máquina personalizado. Este proyecto forma parte de la hoja de ruta "Zero to Emulator", enfocada en aprender programación de bajo nivel, manejo de memoria y ciclos de ejecución de instrucciones (fetch-decode-execute). 

Inspirado en conceptos de máquinas virtuales como la JVM o arquitecturas de pila. Soporta operaciones aritméticas, lógicas, de flujo de control y gestión de memoria RAM limitada (0-255 índices).

## 📋 Descripción

PVM ejecuta programas escritos en un lenguaje ensamblador personalizado (archivos `.pasm`), que se interpretan y convierten en un vector de opcodes para su ejecución en la CPU virtual. 

### Componentes Principales:
- **CPU Virtual (`cpu.rs`)**: Maneja el ciclo de ejecución, pila de operandos y operaciones como `PUSH`, `ADD`, `JMP`, etc.
- **RAM (`ram.rs`)**: Un mapa simple (`HashMap<i32, i32>`) para almacenar valores en memoria, con soporte para índices de 0 a 255.
- **Intérprete de Archivos (`interpreter.rs`)**: Parsea archivos `.pasm` y traduce instrucciones a opcodes, manejando saltos basados en números de línea.
- **Definiciones (`definitions.rs`)**: Constantes para opcodes (e.g., `PUSH = 0xFF`).
- **Entrada Principal (`main.rs`)**: Punto de entrada que recibe un archivo `.pasm` como argumento y ejecuta el programa.

### Conjunto de Instrucciones Soportadas:
| Categoría          | Instrucciones                          | Descripción |
|--------------------|----------------------------------------|-------------|
| **Gestión de Pila** | PUSH N, POP, DUP                      | Apila/desapila valores o duplica el tope de la pila. |
| **Aritméticas**    | ADD, SUB, MUL, DIV                    | Operaciones binarias sobre los dos valores superiores de la pila. |
| **Lógicas**        | NOT, AND, OR, ISEQ, ISGT, ISGE        | Operaciones booleanas y comparaciones (0 = falso, >0 = verdadero). |
| **Flujo de Control**| JMP N, JIF N                         | Salto incondicional o condicional (si tope de pila ≠ 0). |
| **Memoria**        | LOAD N, STORE N                       | Carga/almacena valores desde/hacia RAM en índice N. |
| **Terminación**    | END                                   | Finaliza la ejecución. |

La pila usa un `Vec<i32>` para eficiencia, y la RAM devuelve 0 por defecto para índices no inicializados.

## 🛠 Instalación

Para poder instalar el proyecto primero debe tener rust instalado.

1. Clona el repositorio:
   ```
   git clone https://github.com/tu-usuario/pvm-stack-vm.git
   cd pvm-stack-vm
   ```

2. Compila el proyecto:
   ```
   cargo build
   ```

## 📖 Uso

Ejecuta PVM pasando un archivo `.pasm` como argumento. El programa interpretará el archivo, ejecutará las instrucciones y mostrará la pila resultante (o errores si ocurren).

### Comando Básico:
```
cargo run <archivo.pasm>
```

- Si no se proporciona un archivo, se muestra un mensaje de error.
- Salida: Imprime la pila final como un vector (e.g., `[10, 20]`) o errores detallados (e.g., "Not enough arguments in the stack").

### Formato de Archivos `.pasm`:
Cada línea representa una instrucción, seguida de un operando si es necesario (separado por espacio). Ejemplo de archivo `test.pasm`:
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

- Líneas vacías se ignoran.
- Saltos (`JMP N`, `JIF N`) usan números de línea del archivo (el intérprete los traduce a índices de opcodes).

## 🔍 Ejemplos Avanzados

### Programa con Salto Condicional:
Archivo `test_loop.pasm` (incrementa un valor hasta ≥10):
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
Ejecuta con `cargo run test_loop.pasm`. Resultado: Pila [255], y RAM vacía.

## 📝 Notas Finales

Este proyecto es un paso educativo hacia emuladores más complejos como CHIP-8 o Game Boy.
