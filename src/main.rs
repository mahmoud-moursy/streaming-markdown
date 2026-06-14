use crate::tokenizer::tokens::Token;
use crate::tokenizer::{IteratingTokenizer, StreamingTokenizer};
use futures::StreamExt;

pub mod parser;
pub mod tokenizer;

fn main() {
    let string = "12. Hello world!\n\n2. Hello world!\n- Hello world!\n+ Hello world!\n* Hello world!";

    let chars = string.chars();
    let tokenizer = IteratingTokenizer::new(chars);

    let tokens: Vec<Token> = tokenizer.collect();

    for token in tokens {
        print!("({token:?}){}", String::from(token))
    }
}
