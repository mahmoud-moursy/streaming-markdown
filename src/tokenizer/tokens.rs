use crate::tokenizer::state::{BraceDirection, BraceFamily, BulletState, HeadingLevel};
use std::num::NonZeroU16;

#[derive(Default, Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub enum Token {
    // Whitespace
    #[default]
    ParagraphBreak,
    LineBreak,
    Whitespace(NonZeroU16),
    // Braces (Special tokenizer state)
    Brace(BraceFamily, BraceDirection),
    // Token-delimited styles
    Italic,
    Bold,
    Strikethrough,
    Subscript,
    Superscript,
    Highlight,
    // Tokens which are valid only at the start of a new line
    TablePipe,
    Definition,
    Blockquote,         // Note: Blockquotes can be repeated multiple times (to nest)
    Bullet(BulletType), // Note: Bullets can also nest via whitespace.
    Heading(HeadingLevel),
    EqualRule,      // Note: Means line above is main heading (#) only.
    HorizontalRule, // Note: Horizontal rule if preceded by ParagraphBreak, but means line above is subheading (##) else.
    // Other characters (plaintext, or text in special state)
    Character(char),
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub enum BulletType {
    Unordered(UnorderedFamily),
    Ordered(usize),
    Checkbox {
        checked: bool,
        family: UnorderedFamily,
    },
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
#[repr(u8)]
pub enum UnorderedFamily {
    Star = '*' as u8,
    Dash = '-' as u8,
    Plus = '+' as u8,
}

impl From<UnorderedFamily> for char {
    fn from(f: UnorderedFamily) -> char {
        match f {
            UnorderedFamily::Star => '*',
            UnorderedFamily::Dash => '-',
            UnorderedFamily::Plus => '+',
        }
    }
}

impl From<Token> for String {
    fn from(token: Token) -> String {
        match token {
            Token::ParagraphBreak => "\n\n".to_string(),
            Token::LineBreak => "\n".to_string(),
            Token::Whitespace(n) => " ".repeat(n.get() as usize),
            Token::Brace(BraceFamily::Text, BraceDirection::Opening) => "[".to_string(),
            Token::Brace(BraceFamily::Text, BraceDirection::Closing) => "]".to_string(),
            Token::Brace(BraceFamily::Resource, BraceDirection::Opening) => "(".to_string(),
            Token::Brace(BraceFamily::Resource, BraceDirection::Closing) => ")".to_string(),
            Token::Italic => "*".to_string(),
            Token::Bold => "**".to_string(),
            Token::Strikethrough => "~~".to_string(),
            Token::Subscript => "~".to_string(),
            Token::Superscript => "^".to_string(),
            Token::Highlight => "==".to_string(),
            Token::TablePipe => "|".to_string(),
            Token::Definition => ":".to_string(),
            Token::Blockquote => ">".to_string(),
            Token::Bullet(BulletType::Unordered(family)) => char::from(family).to_string() + " ",
            Token::Bullet(BulletType::Checkbox {
                checked: false,
                family,
            }) => char::from(family).to_string() + " [ ]",
            Token::Bullet(BulletType::Checkbox {
                checked: true,
                family,
            }) => char::from(family).to_string() + " [x]",
            Token::Bullet(BulletType::Ordered(n)) => format!("{n}. "),
            Token::Heading(h) => "#".repeat(h as usize) + " ",
            Token::HorizontalRule => "---".to_string(),
            Token::EqualRule => "===".to_string(),
            Token::Character(c) => c.to_string(),
        }
    }
}
