# nestrs-class-validator-macros

Proc macro for `nestrs-class-validator`. Applications typically import
`class_validator::Validate`, deriving it on named-field DTO structs and enums. The
generated code uses the runtime's trait and JSON rule functions; DTO crates
need `serde_json` when using JSON-backed rules. Supported rule names are
implemented by the runtime, not by the derive. In particular, the `Min`,
`Max` and `Each` rules below require the runtime's DTO parity changes; the
published runtime 0.1.3 predates them.

```rust
use class_validator::Validate;
use serde::Serialize;

#[derive(Serialize, Validate)]
struct Line {
    #[validate(Min(1), Max(100))]
    quantity: u32,
}

#[derive(Validate)]
struct CreateOrder<T> {
    #[validate(ValidateNested)]
    lines: Vec<T>,
    #[validate(IsOptional, IsIn(["vi", "en"]))]
    locale: Option<String>,
    #[validate(IsArray, ArrayMinSize(1), Each("IsUUID", "4"))]
    ids: Vec<String>,
}
```

The derive keeps existing lifetime, type and const parameters and their
bounds. JSON rules require serializable fields; serialization failures produce
a field error even if `IsOptional` is present. Optional nulls still skip the
other JSON rules.

`ValidateNested` calls the child DTO's Rust `Validate` implementation directly.
Nested DTOs may be wrapped in standard `Option`, `Vec`, `Box`, arrays, slices
or references; `None` is skipped. Errors retain the child constraint and add
a dotted field/index path, e.g. `lines.1.quantity`. Use this marker instead of
`Each("ValidateNested")`: `Each` runs JSON rules, not the typed child derive.
This does not provide TypeScript reflection, automatic nested class conversion,
or validation groups.

```sh
cargo test --locked --all-targets
```

## Enum fields

Version 0.1.4 validates fields on the active variant. Put the rule on the
field, for example `Inline(#[validate(ValidateNested)] TagDto)` or
`Existing { #[validate(IsUUID)] id: String }`. Unit variants have no fields.
Named fields use their Rust names in error paths. Tuple fields use zero-based
positions, so the first field of the second item can report `tags.1.0.name`.
