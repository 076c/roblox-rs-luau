# Basic Expressions

This concept file covers every basic expression (Atom, Primary Expression)

# Nil literal | Void literal

Nil is representable in 2 different ways, which evaluate to the same expression in Luau

```rs
()
```

and

```rs
nil
```

both transpile to the Luau `nil` literal.

# Number literals

Number literals (excluding range literals) remain the same as in **Luau**.

# String literals

String literals also remain the same as in **Luau** with the exception of single-quote strings.
Single-quote string literals can only contain one character.

# Boolean literal

Boolean literals remain the same as in **Luau**.

# Struct literal

The struct literal constructor expression

```rs
MyStruct {
    foo: 0,
    bar: "Hello world",
}
```

will be converted into a `.fromStruct()` call contained within user-defined structs, which also makes sure that only structs can be created with this syntax.
The example code shown above would transpile to the following:

```luau
MyStruct.fromStruct({
    foo = 0,
    bar = "Hello world"
})
```

which would return a struct object with the implementations derived from the struct.

# Block expression

A block expression

```rs
{
    let mut v = Some(());

    v
}
```

can be converted into a function literal while also preserving the return semantics from the code. We implement that by declaring 2 mutable bindings at the start
`shouldReturn` and `returnValue` which get assigned in the block incase of a return. Because `return` statements can also return Void (nil), we have to also assign a new flag that says whether we should return or not.
