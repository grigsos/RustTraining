`Debug`, `Display` and `PartialEq` are all traits. Use this table to look up the others when you need them:

| Python | Rust | Purpose |
|--------|------|---------|
| `__init__` | `fn new()` (convention) | Constructor |
| `__str__` | `impl Display` | Human-readable string |
| `__repr__` | `#[derive(Debug)]` | Debug representation |
| `__eq__` | `#[derive(PartialEq)]` | Equality comparison |
| `__hash__` | `#[derive(PartialEq, Eq, Hash)]` | Hashable (for `HashMap` keys / `HashSet`); not with float fields |
| `__lt__`, `__le__`, etc. | `#[derive(PartialEq, PartialOrd)]` | `<`, `<=`, field by field from the top |
| Sorting with `sorted()` | Add `Eq` and `Ord` to those two | Needed by `.sort()`; not with float fields |
| `__add__` | `impl Add` | `+` operator |
| `__iter__` | `impl IntoIterator` | Can be used in a `for` loop |
| `__next__` | `impl Iterator` | Produces the next item |
| `__len__` | `.len()` method | Length |
| `__getitem__` | `impl Index` | Indexing with `[]` |
| `__contains__` | `.contains()` method | `in` operator |
| `__enter__`/`__exit__` | `impl Drop` | Cleanup runs when the owner goes out of scope, no `with` needed |

> **Why not with floats?** `NaN` is not equal to itself, so `f64` has `PartialEq` but not `Eq`.
> A struct with an `f64` field, like `Rectangle`, can't be a `HashMap` key.

