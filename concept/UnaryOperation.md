# Unary Operations

# Basic Syntax

The basic syntax for unary operations remains the same as in **Rust**.

# Unary operators

# NOT

The unary NOT operator (`!`) will be context-dependent, which means it will derive its meaning based off the expression's type.

For example:

A number literal being applied a NOT operator:

```rs
!1
```

would transpile to the following in Luau:

```luau
bit32.bnot(1)
```

Every other expression will be transpiled into a not operation:

```rs
!true
```

->

```luau
not true
```

Operators that involve memory borrowing are not planned _yet_.
