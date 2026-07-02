# Match expression

# Basic syntax

Match expressions will be transpile in one of two ways:

# 1. If-statement with a variable binding

This will declare a mutable variable binding assigned to `nil` (the Luau literal) and transpile each match case into a condition for the if-statement.

Example:

```rs
let foo = match bar {
    1 => "this is a one",
    "hey" => "this is hey"

    _ => ()
};
```

will transpile into the following:

```luau
local foo; -- mutable binding declared
-- `do` avoids overshadowing any variables
do
    local _condition = bar; -- immutable binding
    if _condition == 1 then
        foo = "this is a one";
    elseif _condition == "hey" then
        foo = "this is hey";
    else
        foo = nil;
    end
end
```

# 2. If-else expression chain

This will declare an immutable binding at the start which makes sure the condition gets evaluated only once. Then it executes the condition similarly writes the block code:

```luau
local condition = bar
local foo = if condition == 1 then "this is a one" elseif condition == "hey" then "this is hey" else nil;
```

The shortened expression version was more compact than the statement version although both were valid.
