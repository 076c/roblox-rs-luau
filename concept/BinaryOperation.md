# Binary Operation

# Basic syntax

The basic syntax of binary operations remains the same as in **Rust**, with a few exceptions (will be listed below):

```rs
1 + 1
```

would be equivelant to the Luau expression:

```rs
1 + 1
```

# Binary operators

# Addition | Subtraction | Multiplication | Divistion | Modulo

The operator will transpile normally into it's Luau variant.

Exceptions are:

# XOR operator

The `^` operator (also known as the XOR-operator) will take the Luau variant (exponential), simply because the XOR variant doesn't have a big use
case when working with Luau. To represent XOR, you call the macro `xor!(...)`, which performs a XOR operation between two expressions.

# Bitwise AND | Bitwise OR | Shift left | Shift right

The `&`, `|` (patterns using the `|` operator are excluded), `>>` and the `<<` operators transpile into their Luau variant, which calls the bit32 library.

```rs
1 | 2 & 3 << 4 >> 5
```

would be equivelant to

```luau
bit32.rshift(bit32.lshift(bit32.band(bit32.bor(1, 2), 3), 4), 5)
```

in Luau.

# Logical AND | Logical OR

The logical AND (`&&`) and the logical OR (`||`) transpile respectively into their Luau variants `and` and `or`.

# Equality operators

The equality operators transpile respectively into their Luau variants.
