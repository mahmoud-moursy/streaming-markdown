mod controller;
pub mod state;
pub mod tokens;

use crate::tokenizer::controller::TokenizerController;
use futures::StreamExt;
use futures::stream::Stream;
use pin_project::pin_project;
use std::collections::VecDeque;
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
use std::task;
use std::task::{Context, Poll};
use tokens::Token;

#[pin_project]
pub struct StreamingTokenizer<S> {
    #[pin]
    stream: S,
    tokenizer: TokenizerController,
}

impl<S: Stream<Item = char>> Stream for StreamingTokenizer<S> {
    type Item = Token;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.project();

        let Some(c) = task::ready!(this.stream.poll_next(cx)) else {
            return Poll::Ready(this.tokenizer.eof());
        };

        match this.tokenizer.consume(c) {
            None => Poll::Pending,
            Some(token) => Poll::Ready(Some(token)),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.stream.size_hint()
    }
}

pub struct IteratingTokenizer<I> {
    iterator: I,
    tokenizer: TokenizerController,
}

impl<I: Iterator<Item = char>> Iterator for IteratingTokenizer<I> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        let mut output_token = None;

        while output_token.is_none() {
            let Some(c) = self.iterator.next() else {
                return self.tokenizer.eof();
            };
            output_token = self.tokenizer.consume(c);
        }

        Some(output_token.unwrap())
    }
}

impl<S> StreamingTokenizer<S> {
    pub fn new(stream: S) -> Self {
        Self {
            stream,
            tokenizer: TokenizerController::default(),
        }
    }
}

impl<I> IteratingTokenizer<I> {
    pub fn new(iterator: I) -> Self {
        Self {
            iterator,
            tokenizer: TokenizerController::default(),
        }
    }
}
