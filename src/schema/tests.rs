use super::*;

#[test]
fn normalize_names() {
    let cases = [
        // The same name in each common style.
        ("createdAt", "created_at"),
        ("CreatedAt", "created_at"),
        ("created_at", "created_at"),
        ("created-at", "created_at"),
        ("CREATED_AT", "created_at"),
        // Acronyms.
        ("id", "id"),
        ("ID", "id"),
        ("userID", "user_id"),
        ("userId", "user_id"),
        ("userIDType", "user_id_type"),
        ("HTTPServer", "http_server"),
        // Digits.
        ("addressLine1", "address_line_1"),
        ("address_line_1", "address_line_1"),
        ("line1Text", "line_1_text"),
        // Leading, trailing and repeated separators.
        ("_id", "id"),
        ("__typename", "typename"),
        ("a__b_", "a_b"),
    ];
    for (name, want) in cases {
        assert_eq!(normalize(name), want, "normalize({name:?})");
    }
}

#[test]
fn new_field_is_required_and_not_null() {
    let f = Field::new("createdAt", Type::String, 4);
    assert_eq!(
        f,
        Field {
            name: "createdAt".into(),
            key: "created_at".into(),
            ty: Type::String,
            optional: false,
            nullable: false,
            line: 4,
            ref_to: None,
            skip_flags: false,
        }
    );
}

/// The shape a parser would build for this block:
///
/// ```ts
/// // agree: id=user.ui against=user.api mode=total
/// interface User {
///   name: string;
///   tags: string[];
///   spouse: User | null;
///   billing?: BillingAddress;
///   address: {
///     city: string;
///     geo: { lat: number; lng: number };
///   };
/// }
/// // agree: end
/// ```
#[test]
fn shapes_nest() {
    let geo = Type::Inline(Kind::Object(vec![
        Field::new("lat", Type::Number, 9),
        Field::new("lng", Type::Number, 9),
    ]));
    let address = Type::Inline(Kind::Object(vec![
        Field::new("city", Type::String, 8),
        Field::new("geo", geo, 9),
    ]));
    let user = Shape {
        id: "user.ui".into(),
        name: "User".into(),
        file: "web/user.ts".into(),
        line: 2,
        kind: Kind::Object(vec![
            Field::new("name", Type::String, 3),
            Field::new("tags", Type::List(Box::new(Type::String)), 4),
            Field {
                nullable: true,
                ..Field::new("spouse", Type::Ref("User".into()), 5)
            },
            Field {
                optional: true,
                ..Field::new("billing", Type::Ref("BillingAddress".into()), 6)
            },
            Field::new("address", address, 7),
        ]),
    };

    // Walk down to user.address.geo.lat.
    let Kind::Object(fields) = &user.kind;
    let Type::Inline(Kind::Object(address_fields)) = &fields[4].ty else {
        panic!("address is not inline: {:?}", fields[4].ty);
    };
    let Type::Inline(Kind::Object(geo_fields)) = &address_fields[1].ty else {
        panic!("geo is not inline: {:?}", address_fields[1].ty);
    };
    assert_eq!(geo_fields[0].key, "lat");
    assert_eq!(geo_fields[0].ty, Type::Number);
}
