use crate::tokenizer::tokens::{Token, UnorderedFamily};
use std::collections::VecDeque;
use std::num::NonZeroU16;
use unwrap_enum::{EnumAs, EnumIs};

#[derive(Default, Copy, Clone, Debug, Hash, PartialEq, Eq, EnumAs, EnumIs)]
/// Tracks the relevant state needed when resuming the parsing process.
pub enum StateTracker {
    #[default]
    Consumed,
    Break(BreakType),
    Whitespace(NonZeroU16),
    Brace(BraceFamily, BraceDirection),
    Backticks(NonZeroU16),
    /// An exclamation may be part of !\[alt text](image_link)
    Exclamation,
    /// Escapes any one of ``\`*_{}[]<>()#+-.!|``, otherwise registers as `\{character}`
    Escape,
    StarChar,
    UnderscoreChar,
    Pipe,
    Colon,
    Bullet {
        state: BulletState,
        closed: bool,
    },
    Blockquote,
    SubheadingSign,
    PlainChar(char),
    /// If this token is repeated until EOL
    UntilEol(Token),
    /// Returns inner value only if next token is whitespace (of any kind)
    AndWhitespace(Token),
    EOF,
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub enum BreakType {
    /// Single line break.
    Line,
    /// Two or more line breaks in a row.
    Paragraph,
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub enum BraceFamily {
    /// Resource link; the part enclosed by ( )
    Resource,
    /// Inner text of a link; the part enclosed by [ ] or ![ ].
    Text,
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub enum BraceDirection {
    /// Including `(`, `[`
    Opening,
    /// Including `)`, `]`
    Closing,
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub enum BulletState {
    ///
    Unordered(UnorderedFamily),
    /// Ordered: `1.`, `2.`, etc...
    Ordered { number: usize, done: bool },
    /// Checkbox: `- [x]`, `- [ ]`
    Checkbox {
        state: CheckState,
        family: UnorderedFamily,
    },
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub enum BulletType {
    Unordered(UnorderedFamily),
    Ordered(usize),
    Task(bool),
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub enum CheckState {
    Open(Option<bool>),
    Done(bool),
}

impl CheckState {
    pub(crate) fn unwrap(self) -> CheckState {
        match self {
            CheckState::Open(d) => CheckState::Done(d.unwrap()),
            CheckState::Done(_) => self,
        }
    }
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
#[repr(u8)]
pub enum HeadingLevel {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6, // sevennnnn six sevennnn hehehehaha
}

impl From<StateTracker> for String {
    fn from(value: StateTracker) -> Self {
        match value {
            StateTracker::Escape => "\\".to_string(),
            StateTracker::StarChar => "*".to_string(),
            StateTracker::UnderscoreChar => "_".to_string(),
            StateTracker::Colon => ":".to_string(),
            StateTracker::Blockquote => ">".to_string(),
            StateTracker::Pipe => "|".to_string(),
            StateTracker::Brace(BraceFamily::Resource, BraceDirection::Opening) => "(".to_string(),
            StateTracker::Brace(BraceFamily::Resource, BraceDirection::Closing) => ")".to_string(),
            StateTracker::Brace(BraceFamily::Text, BraceDirection::Opening) => "[".to_string(),
            StateTracker::Brace(BraceFamily::Text, BraceDirection::Closing) => "]".to_string(),
            StateTracker::Break(BreakType::Line) => "\n".to_string(),
            StateTracker::Break(BreakType::Paragraph) => "\n\n".to_string(),
            StateTracker::Whitespace(n) => " ".repeat(n.get() as usize),
            StateTracker::Backticks(n) => "`".repeat(n.get() as usize),
            StateTracker::Exclamation => "!".to_string(),
            StateTracker::Bullet {
                state,
                closed: false,
            } => String::from(state),
            StateTracker::Bullet {
                state,
                closed: true,
            } => String::from(state) + " ",
            StateTracker::SubheadingSign => "-".to_string(),
            StateTracker::PlainChar(c) => c.to_string(),
            StateTracker::UntilEol(t) => String::from(t),
            StateTracker::AndWhitespace(t) => String::from(t),
            StateTracker::EOF | StateTracker::Consumed => "".to_string(),
        }
    }
}

impl From<BulletState> for String {
    fn from(value: BulletState) -> Self {
        match value {
            BulletState::Unordered(family) => char::from(family).to_string(),
            BulletState::Ordered {
                number,
                done: false,
            } => number.to_string(),
            BulletState::Ordered { number, done: true } => number.to_string() + ".",
            BulletState::Checkbox { state, family } => {
                char::from(family).to_string() + " " + &String::from(state)
            }
        }
    }
}

impl From<CheckState> for String {
    fn from(value: CheckState) -> Self {
        match value {
            CheckState::Open(None) => String::from("["),
            CheckState::Open(Some(true)) => String::from("[x"),
            CheckState::Open(Some(false)) => String::from("[ "),
            CheckState::Done(true) => String::from("[x]"),
            CheckState::Done(false) => String::from("[ ]"),
        }
    }
}

impl StateTracker {
    pub fn dump_onto(&self, queue: &mut VecDeque<Token>) {
        let characters = String::from(*self);
        queue.extend(characters.chars().map(Token::Character));
    }
}
