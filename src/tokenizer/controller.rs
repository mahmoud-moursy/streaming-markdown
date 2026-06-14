use crate::tokenizer::state::BreakType::{Line, Paragraph};
use crate::tokenizer::state::{BreakType, BulletState, CheckState, StateTracker};
use crate::tokenizer::tokens::{BulletType, Token, UnorderedFamily};
use std::assert_matches;
use std::collections::VecDeque;
use std::num::NonZeroU16;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TokenizerController {
    token_queue: VecDeque<Token>,
    state_tracker: StateTracker,
}

impl Default for TokenizerController {
    fn default() -> Self {
        Self {
            token_queue: VecDeque::default(),
            state_tracker: StateTracker::Break(BreakType::Paragraph),
        }
    }
}

impl TokenizerController {
    pub fn consume(&mut self, c: char) -> Option<Token> {
        println!(" === PASS ===");
        println!("{:?} before character {c:?}", self.state_tracker);
        println!("With queue: {:?}", self.token_queue);

        match (&mut self.state_tracker, c) {
            // LISTS
            // // UNORDERED LIST (plus)
            (StateTracker::Break(_), '+') => {
                self.state_tracker = StateTracker::Bullet {
                    state: BulletState::Unordered(UnorderedFamily::Plus),
                    closed: false,
                }
            }
            // // UNORDERED LIST (dash)
            (StateTracker::Break(_), '-') => {
                self.state_tracker = StateTracker::Bullet {
                    state: BulletState::Unordered(UnorderedFamily::Dash),
                    closed: false,
                }
            }
            // // UNORDERED LIST (star)
            (StateTracker::Break(_), '*') => {
                self.state_tracker = StateTracker::Bullet {
                    state: BulletState::Unordered(UnorderedFamily::Star),
                    closed: false,
                }
            }
            // // CHECKED LIST
            (
                StateTracker::Bullet {
                    state: BulletState::Unordered(family),
                    closed: _,
                },
                '[',
            ) => {
                self.state_tracker = StateTracker::Bullet {
                    state: BulletState::Checkbox {
                        family: *family,
                        state: CheckState::Open(None),
                    },
                    closed: false,
                }
            }
            (
                StateTracker::Bullet {
                    state:
                        BulletState::Checkbox {
                            state: state @ CheckState::Open(None),
                            ..
                        },
                    closed: false,
                },
                ' ',
            ) => *state = CheckState::Open(Some(false)),
            (
                StateTracker::Bullet {
                    state:
                        BulletState::Checkbox {
                            state: state @ CheckState::Open(None),
                            ..
                        },
                    closed: false,
                },
                'x',
            ) => *state = CheckState::Open(Some(true)),
            (
                StateTracker::Bullet {
                    state:
                        BulletState::Checkbox {
                            state: state @ CheckState::Open(Some(_)),
                            ..
                        },
                    closed: false,
                },
                ']',
            ) => *state = state.unwrap(),
            // // ORDERED LIST
            (StateTracker::Break(_), '0'..='9') => {
                self.state_tracker = StateTracker::Bullet {
                    state: BulletState::Ordered {
                        number: c.to_digit(10).unwrap() as usize,
                        done: false,
                    },
                    closed: false,
                }
            }
            (
                StateTracker::Bullet {
                    state:
                        BulletState::Ordered {
                            number: n,
                            done: false,
                        },
                    closed: false,
                },
                '0'..='9',
            ) => {
                *n = n.saturating_mul(10);
                *n = n.saturating_add(c.to_digit(10).unwrap() as usize);
            }
            (
                StateTracker::Bullet {
                    state:
                        BulletState::Ordered {
                            number: _,
                            done: done @ false,
                        },
                    closed: false,
                },
                '.',
            ) => *done = true,
            // // ALL LISTS
            (StateTracker::Bullet { state, closed }, c) if c.is_whitespace() => *closed = true,
            (
                StateTracker::Bullet {
                    closed: true,
                    state: bullet,
                },
                c,
            ) => {
                match *bullet {
                    BulletState::Unordered(family) => self
                        .token_queue
                        .push_back(Token::Bullet(BulletType::Unordered(family))),
                    BulletState::Ordered { number, done: true } => self
                        .token_queue
                        .push_back(Token::Bullet(BulletType::Ordered(number))),
                    BulletState::Checkbox {
                        state: CheckState::Done(checked),
                        family,
                    } => self
                        .token_queue
                        .push_back(Token::Bullet(BulletType::Checkbox { checked, family })),
                    incomplete => StateTracker::Bullet {
                        closed: true,
                        state: incomplete,
                    }
                    .dump_onto(&mut self.token_queue),
                }
                self.after(c);
            }
            // HORIZONTAL RULE
            (
                StateTracker::Bullet {
                    state: BulletState::Unordered(UnorderedFamily::Dash),
                    closed: false,
                },
                '-',
            ) => self.state_tracker = StateTracker::UntilEol(Token::HorizontalRule),
            // LINE BREAKS
            (StateTracker::Break(_), '\n') => {
                if self.token_queue.front() == Some(&Token::LineBreak) {
                    self.token_queue.pop_front();
                    self.token_queue.push_back(Token::ParagraphBreak);
                }
                self.state_tracker = StateTracker::Break(Paragraph);
            }
            (_other, '\n') => {
                self.token_queue.push_back(Token::LineBreak);
                self.state_tracker = StateTracker::Break(Line);
            }
            (StateTracker::Break(break_type), nonbreak) => {
                match break_type {
                    Line => {}
                    Paragraph => self.token_queue.push_back(Token::ParagraphBreak),
                }
                self.after(nonbreak);
            }
            // WHITESPACES
            (StateTracker::Whitespace(n), '\t') => {
                self.state_tracker = StateTracker::Whitespace(n.saturating_add(4))
            }
            (StateTracker::Whitespace(n), c) if c.is_whitespace() => {
                self.state_tracker = StateTracker::Whitespace(n.saturating_add(1))
            }
            (_other, c) if c.is_whitespace() => {
                if c == '\t' {
                    self.state_tracker = StateTracker::Whitespace(NonZeroU16::new(4).unwrap());
                } else {
                    self.state_tracker = StateTracker::Whitespace(NonZeroU16::new(1).unwrap());
                }
            }
            (StateTracker::Whitespace(n), nonbreak) => {
                self.token_queue.push_back(Token::Whitespace(*n));
                self.after(nonbreak);
            }
            // CONSUMED FALLTHROUGH
            (StateTracker::Consumed, c) => {
                self.token_queue.push_back(Token::Character(c));
            }
            // TOTAL FALLTHROUGH
            (fallthrough, c) => {
                fallthrough.dump_onto(&mut self.token_queue);
                self.after(c);
            }
        }

        println!("{:?} after character {c:?}", self.state_tracker);

        let output = self.token_queue.pop_front();

        if output.is_some() {
            println!("Output: {:?}", output.unwrap());
        }

        output
    }

    fn after(&mut self, c: char) {
        self.state_tracker = StateTracker::Consumed;
        let next = self.consume(c);
        next.map(|x| self.token_queue.push_front(x));
    }

    /// Set the controller to EOF mode (if it isn't already)
    /// and pop the front of the queue
    pub fn eof(&mut self) -> Option<Token> {
        self.state_tracker.dump_onto(&mut self.token_queue);
        self.state_tracker = StateTracker::EOF;

        self.token_queue.pop_front()
    }
}
