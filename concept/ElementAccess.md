# Element Access Expression

Element Access expressions will be transpiled into their respective Luau version:

```luau
foo.bar
```

**unless** the type of the member is a function that borrows self, then the code will errored unless an immediate call is performed:

```rs
let fn_that_borrows_self = workspace.find_first_child; // borrows self
```

```
1 | let fn_that_borrows_self = workspace.find_first_child;
  |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^
  | cannot use function that borrows self unless immediately called
  | hint: try wrapping it in a closure like so:
  | + let fn_that_borrows_self = |...| workspace.find_first_child(...);
```
