use derive_more::{Display, Error};

use crate::{
    span::Span,
    syntax::{Token, TokenKind},
};

#[derive(Debug, Display, Error)]
pub enum TokenizeError {
    #[display("{_0} could not be tokenized as an operator")]
    InvalidOperator(#[error(not(source))] String),

    #[display("Tried getting the next character but it didn't exist")]
    MissingChar,

    #[display("Multiple periods were found in the number")]
    MultiplePeriods,

    #[display("`{_0}` is not understood by the lexer")]
    UnrecognizedChar(#[error(not(source))] char),

    #[display("Character literal must be only one character long")]
    MultiCharChar(#[error(not(source))] String),

    #[display("You must use a trailing backslash in order to make the string \"{_0}\" multiline")]
    UnescapedMultilineString(#[error(not(source))] String),
}

#[derive(Debug)]
pub struct Lexer {
    span: Span<char>,
}

impl Lexer {
    pub fn new(s: Vec<char>) -> Self {
        Self {
            span: Span::new(s.into()),
        }
    }

    pub fn pos(&self) -> usize {
        self.span.pos()
    }

    fn peek(&mut self) -> Option<char> {
        self.span.peek().copied()
    }

    fn peek_ok(&mut self) -> Result<char, TokenizeError> {
        self.peek().ok_or(TokenizeError::MissingChar)
    }

    #[allow(dead_code)]
    fn peek_nth(&mut self, idx: usize) -> Option<char> {
        self.span.peek_nth(idx).copied()
    }

    fn next(&mut self) -> Option<char> {
        self.span.next()
    }

    fn next_ok(&mut self) -> Result<char, TokenizeError> {
        self.next().ok_or(TokenizeError::MissingChar)
    }

    fn advance_to_next_line(&mut self) {
        while let Some(ch) = self.next()
            && ch != '\n'
        {}
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, TokenizeError> {
        let mut tokens = vec![];

        while let Some(ch) = self.peek() {
            let token_kind = match ch {
                'a'..='z' | 'A'..='Z' => self.tokenize_iden_or_keyword()?,

                '0'..='9' => self.tokenize_number()?,

                '"' => self.tokenize_string()?,

                '\'' => self.tokenize_char()?,

                ch => {
                    self.next();

                    match ch {
                        ':' if self.peek() == Some(':') => {
                            self.next();
                            TokenKind::DoubleColon
                        }

                        ':' => TokenKind::Colon,

                        ',' => TokenKind::Comma,

                        '.' => TokenKind::Dot,

                        '{' => TokenKind::LeftCurly,

                        '(' => TokenKind::LeftParen,

                        '[' => TokenKind::LeftSquare,

                        '}' => TokenKind::RightCurly,

                        ')' => TokenKind::RightParen,

                        ']' => TokenKind::RightSquare,

                        ';' => TokenKind::Semicolon,

                        '/' if self.peek() == Some('/') => {
                            // indicates a comment
                            self.advance_to_next_line();
                            continue;
                        }

                        '/' | '=' | '-' | '*' | '+' | '&' | '!' | '|' | '<' | '>' | '^' => {
                            self.tokenize_operator(ch)?
                        }

                        ch if ch.is_whitespace() => continue,

                        ch => return Err(TokenizeError::UnrecognizedChar(ch)),
                    }
                }
            };

            tokens.push(Token::new(token_kind, self.span.pos()))
        }

        Ok(tokens)
    }

    fn tokenize_iden_or_keyword(&mut self) -> Result<TokenKind, TokenizeError> {
        let mut acc = String::from(self.next_ok()?);

        while let Some(ch) = self.peek() {
            match ch {
                '0'..='9' | 'A'..='Z' | '_' | 'a'..='z' => {
                    acc.push(ch);
                    self.next();
                }
                _ => break,
            }
        }

        Ok(match TokenKind::parse_keyword(&acc) {
            Some(keyword) => keyword,
            None => TokenKind::Identifier(acc),
        })
    }

    fn tokenize_operator(&mut self, ch: char) -> Result<TokenKind, TokenizeError> {
        let mut acc = String::from(ch);

        loop {
            let next_char = self.peek_ok()?;

            match next_char {
                '>' | '<' => {
                    self.next();
                    acc.push(next_char);
                }
                '=' => {
                    self.next();
                    acc.push(next_char);
                    break;
                }
                _ => {
                    break;
                }
            }
        }

        TokenKind::parse_operator(&acc).ok_or(TokenizeError::InvalidOperator(acc))
    }

    fn tokenize_number(&mut self) -> Result<TokenKind, TokenizeError> {
        let mut period = false;

        let mut acc = String::from(self.next_ok()?);

        while let Some(ch) = self.peek() {
            match ch {
                '0'..='9' => {
                    acc.push(ch);
                }
                '.' => {
                    if period {
                        return Err(TokenizeError::MultiplePeriods);
                    }

                    period = true;
                    acc.push('.');
                }
                _ => break,
            }

            self.next();
        }

        Ok(if period {
            TokenKind::Float(acc)
        } else {
            TokenKind::Integer(acc)
        })
    }

    fn tokenize_string(&mut self) -> Result<TokenKind, TokenizeError> {
        let mut acc = String::new();
        let mut backslash = false;

        // skip the quotation mark
        self.next();

        loop {
            let ch = self.next_ok()?;

            if backslash {
                acc.push(ch);
                backslash = false;
            } else {
                match ch {
                    '"' => break,

                    '\n' => return Err(TokenizeError::UnescapedMultilineString(acc)),

                    '\\' => backslash = true,

                    ch => acc.push(ch),
                }
            }
        }

        Ok(TokenKind::StringLiteral(acc))
    }

    fn tokenize_char(&mut self) -> Result<TokenKind, TokenizeError> {
        // remove the leading ' quotation char
        self.next();

        let mut first_ch = self.next_ok()?;
        let mut second_ch = self.next_ok()?;

        if first_ch == '\\' {
            first_ch = second_ch;
            second_ch = self.next_ok()?;
        }

        if second_ch == '\'' {
            Ok(TokenKind::CharLiteral(first_ch))
        } else {
            Err(TokenizeError::MultiCharChar(
                [first_ch, second_ch].iter().collect(),
            ))
        }
    }
}
