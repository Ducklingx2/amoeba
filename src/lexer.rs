#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Values
    Identifier(String),
    Number(String),
    String(String),
    Type(String),
    Return,

    // Variable declarations
    Mutable,
    Immutable,
    CollectionImmutable,
    FullyImmutable,

    // Keywords
    And,
    Or,
    Not,
    True,
    False,
    Print,
    Function,
    VariableAlias,
    FunctionAlias,
    Random,

    // Operators
    Plus,
    Minus,
    Multiply,
    Modulo,
    Power,
    HyperOp(usize),
    Assign,
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,

    // Delimiters
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    LeftBrace,
    RightBrace,
    Comma,
    Colon,
    Dot,

    // Conditions
    If,
    Slash,

    // Layout
    Indent,
    Dedent,
    Newline,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

pub struct Lexer<'a> {
    source: &'a str,
    position: usize, // Byte offset into source; always on a UTF-8 boundary.
    line: usize,
    column: usize,

    indentation: Vec<usize>,
    at_line_start: bool,
    expect_indent: bool,
    line_has_token: bool,
    line_opens_block: bool,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            position: 0,
            line: 1,
            column: 1,
            indentation: vec![0],
            at_line_start: true,
            expect_indent: false,
            line_has_token: false,
            line_opens_block: false,
        }
    }

    fn current(&self) -> Option<char> {
        self.source.get(self.position..)?.chars().next()
    }

    fn peek(&self) -> Option<char> {
        self.peek_n(1)
    }

    fn peek_n(&self, n: usize) -> Option<char> {
        self.source.get(self.position..)?.chars().nth(n)
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.current()?;

        // Treat Windows CRLF as one newline.
        if ch == '\r' && self.source.as_bytes().get(self.position + 1) == Some(&b'\n') {
            self.position += 2;
            self.line += 1;
            self.column = 1;
            return Some('\n');
        }

        self.position += ch.len_utf8();

        if ch == '\n' || ch == '\r' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        Some(ch)
    }

    fn make_token(&self, kind: TokenKind, line: usize, column: usize) -> Token {
        Token { kind, line, column }
    }

    fn error_at(&self, message: &str, line: usize, column: usize) -> String {
        format!("{message} at line {line}, column {column}.")
    }

    fn read_number(&mut self) -> Result<TokenKind, String> {
        let start = self.position;
        let start_line = self.line;
        let start_column = self.column;
        let mut seen_decimal = false;

        while let Some(ch) = self.current() {
            if ch.is_ascii_digit() {
                self.advance();
            } else if ch == '.' && self.peek().is_some_and(|next| next.is_ascii_digit()) {
                if seen_decimal {
                    return Err(self.error_at(
                        "Invalid number (multiple decimal points)",
                        self.line,
                        self.column,
                    ));
                }

                seen_decimal = true;
                self.advance();
            } else {
                break;
            }
        }

        // Keep the original spelling; numeric conversion belongs to later stages.
        let value = self.source[start..self.position].to_owned();

        if value.is_empty() {
            return Err(self.error_at("Invalid number", start_line, start_column));
        }

        Ok(TokenKind::Number(value))
    }

    fn read_identifier(&mut self) -> TokenKind {
        let start = self.position;

        while let Some(ch) = self.current() {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                self.advance();
            } else {
                break;
            }
        }

        let word = &self.source[start..self.position];

        match word {
            "v" => TokenKind::Mutable,
            "viv" => TokenKind::Immutable,
            "civ" => TokenKind::CollectionImmutable,
            "cviv" => TokenKind::FullyImmutable,

            "and" => TokenKind::And,
            "or" => TokenKind::Or,
            "not" => TokenKind::Not,
            "true" => TokenKind::True,
            "false" => TokenKind::False,

            "f" => TokenKind::Function,
            "valias" => TokenKind::VariableAlias,
            "falias" => TokenKind::FunctionAlias,
            "rdm" => TokenKind::Random,

            "r" => TokenKind::Return,

            "int" | "bigint" | "flt" | "dec" | "bool" | "str" | "tpl" | "lst" | "dict" | "set"
            | "bytes" => TokenKind::Type(word.to_owned()),

            _ => TokenKind::Identifier(word.to_owned()),
        }
    }

    fn read_string(&mut self) -> Result<TokenKind, String> {
        let start_line = self.line;
        let start_column = self.column;
        self.advance(); // Opening quote.

        let mut value = String::new();

        while let Some(ch) = self.current() {
            match ch {
                '"' => {
                    self.advance();
                    return Ok(TokenKind::String(value));
                }
                '\\' => {
                    self.advance();

                    let escaped = self.current().ok_or_else(|| {
                        self.error_at("Unterminated escape sequence", self.line, self.column)
                    })?;

                    match escaped {
                        'n' => value.push('\n'),
                        't' => value.push('\t'),
                        'r' => value.push('\r'),
                        '"' => value.push('"'),
                        '\\' => value.push('\\'),
                        other => {
                            return Err(format!(
                                "Unknown escape sequence '\\{other}' at line {}, column {}.",
                                self.line, self.column
                            ));
                        }
                    }

                    self.advance();
                }
                '\n' | '\r' => {
                    return Err(self.error_at(
                        &format!("Unterminated string starting at line {start_line}"),
                        self.line,
                        self.column,
                    ));
                }
                other => {
                    value.push(other);
                    self.advance();
                }
            }
        }

        Err(self.error_at(
            &format!("Unterminated string starting at line {start_line}"),
            start_line,
            start_column,
        ))
    }

    fn handle_indentation(&mut self, tokens: &mut Vec<Token>) -> Result<(), String> {
        let line = self.line;
        let mut spaces = 0;

        while self.current() == Some(' ') {
            self.advance();
            spaces += 1;
        }

        if self.current() == Some('\t') {
            return Err(self.error_at("Tabs are not allowed for indentation", line, 1));
        }

        // Blank lines do not change indentation or cancel a pending block.
        if matches!(self.current(), Some('\n' | '\r')) {
            let column = self.column;
            self.advance();
            tokens.push(self.make_token(TokenKind::Newline, line, column));
            return Ok(());
        }

        // EOF is handled by tokenize(), which can report a missing block.
        if self.current().is_none() {
            return Ok(());
        }

        let current_indent = *self
            .indentation
            .last()
            .expect("indentation always has a root");

        if self.expect_indent {
            let expected = current_indent + 4;

            if spaces != expected {
                return Err(format!(
                    "Expected {expected} spaces of indentation at line {line}, found {spaces}."
                ));
            }

            self.indentation.push(spaces);
            tokens.push(self.make_token(TokenKind::Indent, line, 1));
            self.expect_indent = false;
        } else if spaces > current_indent {
            return Err(format!(
                "Unexpected indentation at line {line}: expected {current_indent} spaces, found {spaces}."
            ));
        } else if spaces < current_indent {
            while spaces < *self.indentation.last().expect("root indentation exists") {
                self.indentation.pop();
                tokens.push(self.make_token(TokenKind::Dedent, line, 1));
            }

            if spaces != *self.indentation.last().expect("root indentation exists") {
                return Err(format!("Inconsistent indentation at line {line}."));
            }
        }

        self.at_line_start = false;
        self.line_has_token = false;
        self.line_opens_block = false;
        Ok(())
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        while self.position < self.source.len() {
            if self.at_line_start {
                self.handle_indentation(&mut tokens)?;

                // A blank line was consumed. Stay in line-start mode and
                // process the next physical line on the next iteration.
                if self.at_line_start {
                    continue;
                }

                if self.current().is_none() {
                    break;
                }
            }

            let ch = match self.current() {
                Some(ch) => ch,
                None => break,
            };

            let line = self.line;
            let column = self.column;

            let kind = match ch {
                ' ' => {
                    self.advance();
                    continue;
                }
                '\t' => {
                    return Err(self.error_at("Tabs are not allowed", line, column));
                }
                '\n' | '\r' => {
                    self.advance();

                    if self.line_has_token {
                        self.expect_indent = self.line_opens_block;
                    }

                    self.at_line_start = true;
                    self.line_has_token = false;
                    self.line_opens_block = false;
                    TokenKind::Newline
                }

                '0'..='9' => self.read_number()?,
                '"' => self.read_string()?,

                'a'..='z' | 'A'..='Z' | '_' => self.read_identifier(),

                '>' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        self.advance();
                        TokenKind::GreaterEqual
                    } else if self.peek() == Some('p')
                        && self.peek_n(2).map_or(true, |next| next.is_whitespace())
                    {
                        self.advance();
                        self.advance();
                        TokenKind::Print
                    } else {
                        self.advance();
                        TokenKind::Greater
                    }
                }
                '<' => {
                    self.advance();
                    if self.current() == Some('=') {
                        self.advance();
                        TokenKind::LessEqual
                    } else {
                        TokenKind::Less
                    }
                }
                '=' => {
                    self.advance();
                    if self.current() == Some('=') {
                        self.advance();
                        TokenKind::Equal
                    } else {
                        TokenKind::Assign
                    }
                }
                '!' => {
                    self.advance();
                    if self.current() == Some('=') {
                        self.advance();
                        TokenKind::NotEqual
                    } else {
                        return Err(self.error_at(
                            "Unexpected '!'; did you mean '!='?",
                            line,
                            column,
                        ));
                    }
                }

                '+' => {
                    self.advance();
                    TokenKind::Plus
                }
                '-' => {
                    self.advance();
                    TokenKind::Minus
                }
                '*' => {
                    self.advance();
                    if self.current() == Some('*') {
                        self.advance();
                        TokenKind::Power
                    } else {
                        TokenKind::Multiply
                    }
                }
                '/' => {
                    self.advance();
                    TokenKind::Slash
                }
                '%' => {
                    self.advance();
                    TokenKind::Modulo
                }
                '^' => {
                    let mut count = 0;
                    while self.current() == Some('^') {
                        self.advance();
                        count += 1;
                    }
                    TokenKind::HyperOp(count)
                }

                '?' => {
                    self.advance();
                    TokenKind::If
                }

                '(' => {
                    self.advance();
                    TokenKind::LeftParen
                }
                ')' => {
                    self.advance();
                    TokenKind::RightParen
                }
                '[' => {
                    self.advance();
                    TokenKind::LeftBracket
                }
                ']' => {
                    self.advance();
                    TokenKind::RightBracket
                }
                '{' => {
                    self.advance();
                    TokenKind::LeftBrace
                }
                '}' => {
                    self.advance();
                    TokenKind::RightBrace
                }
                ',' => {
                    self.advance();
                    TokenKind::Comma
                }
                ':' => {
                    self.advance();
                    TokenKind::Colon
                }
                '.' => {
                    self.advance();
                    TokenKind::Dot
                }

                other => {
                    return Err(self.error_at(
                        &format!("Unexpected character '{other}'"),
                        line,
                        column,
                    ));
                }
            };

            if !self.line_has_token {
                // A leading slash is the language's else / else-if marker.
                self.line_opens_block =
                    matches!(kind, TokenKind::If | TokenKind::Function | TokenKind::Slash);
            }

            self.line_has_token = true;
            tokens.push(self.make_token(kind, line, column));
        }

        if self.expect_indent || self.line_opens_block {
            return Err(format!(
                "Expected an indented block after line {}.",
                self.line
            ));
        }

        // Close all still-open indentation levels at EOF.
        while self.indentation.len() > 1 {
            self.indentation.pop();
            tokens.push(self.make_token(TokenKind::Dedent, self.line, self.column));
        }

        tokens.push(self.make_token(TokenKind::Eof, self.line, self.column));
        Ok(tokens)
    }
}
