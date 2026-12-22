use class_validator::Validate as ValidateDto;
use nestrs_class_validator_macros::Validate;

#[derive(Validate)]
struct Label {
    #[validate(MinLength(2))]
    name: String,
}

#[derive(Validate)]
enum Tag<T> {
    Existing {
        #[validate(IsUUID)]
        id: String,
    },
    Inline(#[validate(ValidateNested)] T),
    Many {
        #[validate(IsOptional, ValidateNested)]
        tags: Option<Vec<T>>,
    },
    Pair(#[validate(IsEmail)] String, #[validate(ValidateNested)] T),
    Empty,
}

#[derive(Validate)]
struct Product {
    #[validate(ValidateNested)]
    tags: Vec<Tag<Label>>,
}

#[test]
fn checks_only_active_fields_and_keeps_nested_paths() {
    let label = || Label { name: "x".into() };
    let dto = Product {
        tags: vec![
            Tag::Empty,
            Tag::Many { tags: None },
            Tag::Existing { id: "bad".into() },
            Tag::Inline(label()),
            Tag::Many {
                tags: Some(vec![label()]),
            },
            Tag::Pair("bad".into(), label()),
        ],
    };
    let errors = dto.validate().unwrap_err();
    assert_eq!(
        errors
            .iter()
            .map(|e| e.property.as_str())
            .collect::<Vec<_>>(),
        [
            "tags.2.id",
            "tags.3.0.name",
            "tags.4.tags.0.name",
            "tags.5.0",
            "tags.5.1.name"
        ]
    );
    assert!(
        Product {
            tags: vec![
                Tag::Empty,
                Tag::Inline(Label {
                    name: "valid".into()
                })
            ]
        }
        .validate()
        .is_ok()
    );
}
