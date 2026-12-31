//! The shapes agree compares. Each language's parser turns the model inside
//! an agree block into a [`Shape`], so comparing two blocks never depends on
//! the language either was written in.
//!
//! A shape is a tree: fields hold types, and an inline type holds more
//! fields. A [`Type::Ref`] ends the tree by naming another block's shape.

/// The model declared inside one agree block, such as `interface User`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shape {
    /// The block's id, from its `agree: id=...` marker.
    pub id: String,
    /// The model's name as declared, such as "User".
    pub name: String,
    pub file: String,
    /// Line of the declaration, 1-based.
    pub line: usize,
    pub kind: Kind,
}

/// What a shape, named or inline, contains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An object with named fields.
    Object(Vec<Field>),
}

/// One field of an object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// The name as written, such as "createdAt".
    pub name: String,
    /// The name normalized for comparison, such as "created_at".
    pub key: String,
    pub ty: Type,
    /// Whether the field may be left out.
    pub optional: bool,
    /// Whether the field may be null.
    pub nullable: bool,
    /// Line of the field, 1-based.
    pub line: usize,
    /// The block its type means, from a `// agree: ref=id` comment on the
    /// field's line.
    pub ref_to: Option<String>,
    /// Whether to skip comparing optional and nullable, from a
    /// `// agree: skip=flags` comment on the field's line.
    pub skip_flags: bool,
}

impl Field {
    /// A required, non-null field named name.
    pub fn new(name: &str, ty: Type, line: usize) -> Field {
        Field {
            name: name.to_string(),
            key: normalize(name),
            ty,
            optional: false,
            nullable: false,
            line,
            ref_to: None,
            skip_flags: false,
        }
    }
}

/// The type of a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    /// Text, including dates and times, which travel as strings.
    String,
    /// Any number, integer or not.
    Number,
    Boolean,
    /// A list of the given type.
    List(Box<Type>),
    /// A named shape declared in another agree block, such as "Address".
    Ref(String),
    /// A shape written in place, such as `{ city: string }`.
    Inline(Kind),
    /// A type agree doesn't understand, as written.
    Unknown(String),
}

impl Type {
    /// The type in words, such as "list of string" or "→ address.ui".
    pub fn describe(&self) -> String {
        match self {
            Type::String => "string".to_string(),
            Type::Number => "number".to_string(),
            Type::Boolean => "boolean".to_string(),
            Type::List(element) => format!("list of {}", element.describe()),
            Type::Ref(name) => format!("→ {name}"),
            Type::Inline(Kind::Object(_)) => "object".to_string(),
            Type::Unknown(text) => format!("unknown: {text}"),
        }
    }
}

/// Reduces a field name to lowercase words joined by underscores, so that
/// "createdAt", "CreatedAt", "created_at" and "created-at" all become
/// "created_at". Words start at a change from lower to upper case, before
/// the last capital of an acronym ("userIDType" is "user_id_type"), and
/// between letters and digits ("line1" is "line_1").
pub fn normalize(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_alphanumeric() {
            // A separator such as _ or - ends the word.
            if !word.is_empty() {
                words.push(word);
                word = String::new();
            }
            continue;
        }
        if !word.is_empty() && starts_word(chars[i - 1], c, chars.get(i + 1).copied()) {
            words.push(word);
            word = String::new();
        }
        word.extend(c.to_lowercase());
    }
    if !word.is_empty() {
        words.push(word);
    }
    words.join("_")
}

/// Whether c starts a new word, given the character before it and the one
/// after it, if any.
fn starts_word(prev: char, c: char, next: Option<char>) -> bool {
    let lower_to_upper = prev.is_lowercase() && c.is_uppercase();
    let acronym_end =
        prev.is_uppercase() && c.is_uppercase() && next.is_some_and(|n| n.is_lowercase());
    let digit_boundary = prev.is_ascii_digit() != c.is_ascii_digit();
    lower_to_upper || acronym_end || digit_boundary
}

#[cfg(test)]
mod tests;
