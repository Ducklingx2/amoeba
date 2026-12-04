use crate::errors::{Diagnostic, Span};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Identifier(String),
    Number(String),
    String(String),
    Type(String),
    Return,

    Immutable,
    Mutable,
    CollectionMutable,
    CompletelyMutable,

    And,
    Or,
    Not,
    True,
    False,
    Print,
    Function,
    Random,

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

    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    LeftBrace,
    RightBrace,
    Comma,
    Colon,
    Dot,
    Pipe,

    If,
    Slash,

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
    position: usize,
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

    // ==========================================
    // CHARACTER ACCESS
    // ==========================================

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

        // Handle Windows-style line endings.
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

    // ==========================================
    // LEXICAL DIAGNOSTICS
    // ==========================================

    fn error_at(
        &self,
        code: &str,
        message: impl Into<String>,
        line: usize,
        column: usize,
    ) -> Diagnostic {
        Diagnostic::error(
            code,
            "Lexical error",
            message,
            Some(Span::point(line, column)),
        )
    }

    // ==========================================
    // NUMBERS
    // ==========================================

    fn read_number(&mut self) -> Result<TokenKind, Diagnostic> {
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
                        "L001",
                        "Invalid number: multiple decimal points",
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

        let value = self.source[start..self.position].to_owned();

        if value.is_empty() {
            return Err(self.error_at("L001", "Invalid number", start_line, start_column));
        }

        Ok(TokenKind::Number(value))
    }

    // ==========================================
    // IDENTIFIERS AND KEYWORDS
    // ==========================================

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
            // Mutability
            "v" => TokenKind::Immutable,
            "mv" => TokenKind::Mutable,
            "cmv" => TokenKind::CollectionMutable,
            "cvmv" => TokenKind::CompletelyMutable,

            // Logical operators
            "and" => TokenKind::And,
            "or" => TokenKind::Or,
            "not" => TokenKind::Not,

            // Boolean values
            "true" => TokenKind::True,
            "false" => TokenKind::False,

            // Language keywords
            "f" => TokenKind::Function,
            "r" => TokenKind::Return,
            "rdm" => TokenKind::Random,

            // Types
            "int" | "bigint" | "flt" | "dec" | "bool" | "str" | "tpl" | "lst" | "dict" | "set"
            | "bytes" => TokenKind::Type(word.to_owned()),

            _ => TokenKind::Identifier(word.to_owned()),
        }
    }

    // ==========================================
    // STRINGS
    // ==========================================

    fn read_string(&mut self) -> Result<TokenKind, Diagnostic> {
        let start_line = self.line;
        let start_column = self.column;

        // Opening quotation mark
        self.advance();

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
                        self.error_at(
                            "L002",
                            "Unterminated escape sequence",
                            self.line,
                            self.column,
                        )
                    })?;

                    match escaped {
                        'n' => value.push('\n'),
                        't' => value.push('\t'),
                        'r' => value.push('\r'),
                        '"' => value.push('"'),
                        '\\' => value.push('\\'),

                        other => {
                            return Err(self.error_at(
                                "L002",
                                format!("Unknown escape sequence '\\{other}'"),
                                self.line,
                                self.column,
                            ));
                        }
                    }

                    self.advance();
                }

                '\n' | '\r' => {
                    return Err(self.error_at(
                        "L002",
                        format!("Unterminated string starting at line {start_line}"),
                        start_line,
                        start_column,
                    ));
                }

                other => {
                    value.push(other);
                    self.advance();
                }
            }
        }

        Err(self.error_at(
            "L002",
            format!("Unterminated string starting at line {start_line}"),
            start_line,
            start_column,
        ))
    }

    // ==========================================
    // COMMENTS
    // ==========================================

    fn skip_comment(&mut self) {
        while let Some(ch) = self.current() {
            if ch == '\n' || ch == '\r' {
                break;
            }

            self.advance();
        }
    }

    // ==========================================
    // INDENTATION
    // ==========================================

    fn handle_indentation(&mut self, tokens: &mut Vec<Token>) -> Result<(), Diagnostic> {
        let line = self.line;
        let mut spaces = 0;

        while self.current() == Some(' ') {
            self.advance();
            spaces += 1;
        }

        if self.current() == Some('\t') {
            return Err(self.error_at(
                "L003",
                "Tabs are not allowed for indentation",
                self.line,
                self.column,
            ));
        }

        // Comment-only lines do not affect indentation.
        if self.current() == Some('#') {
            self.skip_comment();

            if matches!(self.current(), Some('\n' | '\r')) {
                self.advance();
            }

            self.at_line_start = true;
            return Ok(());
        }

        // Blank lines do not affect indentation.
        if matches!(self.current(), Some('\n' | '\r')) {
            let column = self.column;
            self.advance();

            tokens.push(self.make_token(TokenKind::Newline, line, column));

            return Ok(());
        }

        if self.current().is_none() {
            return Ok(());
        }

        let current_indent = *self
            .indentation
            .last()
            .expect("Indentation always has a root");

        if self.expect_indent {
            let expected = current_indent + 4;

            if spaces != expected {
                return Err(self.error_at(
                    "L003",
                    format!("Expected {expected} spaces of indentation, found {spaces}"),
                    line,
                    1,
                ));
            }

            self.indentation.push(spaces);

            tokens.push(self.make_token(TokenKind::Indent, line, 1));

            self.expect_indent = false;
        } else if spaces > current_indent {
            return Err(self.error_at(
                "L003",
                format!("Unexpected indentation: expected {current_indent} spaces, found {spaces}"),
                line,
                1,
            ));
        } else if spaces < current_indent {
            while spaces < *self.indentation.last().expect("Root indentation exists") {
                self.indentation.pop();

                tokens.push(self.make_token(TokenKind::Dedent, line, 1));
            }

            if spaces != *self.indentation.last().expect("Root indentation exists") {
                return Err(self.error_at("L003", "Inconsistent indentation", line, 1));
            }
        }

        self.at_line_start = false;
        self.line_has_token = false;
        self.line_opens_block = false;

        Ok(())
    }

    // ==========================================
    // TOKENIZATION
    // ==========================================

    pub fn tokenize(&mut self) -> Result<Vec<Token>, Diagnostic> {
        let mut tokens = Vec::new();

        while self.position < self.source.len() {
            // Handle indentation before processing a new line.
            if self.at_line_start {
                self.handle_indentation(&mut tokens)?;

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
                // Spaces between tokens
                ' ' => {
                    self.advance();
                    continue;
                }

                // Inline comments
                '#' => {
                    self.skip_comment();
                    continue;
                }

                // Tabs
                '\t' => {
                    return Err(self.error_at("L003", "Tabs are not allowed", line, column));
                }

                // Newlines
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

                // Literals and identifiers
                '0'..='9' => self.read_number()?,
                '"' => self.read_string()?,

                'a'..='z' | 'A'..='Z' | '_' => self.read_identifier(),

                // ==================================
                // COMPARISON AND PRINT
                // ==================================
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
                            "L004",
                            "Unexpected '!'; did you mean '!='?",
                            line,
                            column,
                        ));
                    }
                }

                // ==================================
                // ARITHMETIC
                // ==================================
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

                // ==================================
                // LANGUAGE SYMBOLS
                // ==================================
                '?' => {
                    self.advance();
                    TokenKind::If
                }

                '|' => {
                    self.advance();
                    TokenKind::Pipe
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

                // ==================================
                // UNKNOWN CHARACTERS
                // ==================================
                other => {
                    return Err(self.error_at(
                        "L004",
                        format!("Unexpected character '{other}'"),
                        line,
                        column,
                    ));
                }
            };

            // Determine whether this line opens a block.
            if !self.line_has_token {
                self.line_opens_block =
                    matches!(kind, TokenKind::If | TokenKind::Function | TokenKind::Slash);
            }

            self.line_has_token = true;

            tokens.push(self.make_token(kind, line, column));
        }

        // A block-opening line must be followed by an indented block.
        if self.expect_indent || self.line_opens_block {
            return Err(self.error_at(
                "L003",
                format!("Expected an indented block after line {}", self.line),
                self.line,
                self.column,
            ));
        }

        // Close any remaining indentation levels.
        while self.indentation.len() > 1 {
            self.indentation.pop();

            tokens.push(self.make_token(TokenKind::Dedent, self.line, self.column));
        }

        tokens.push(self.make_token(TokenKind::Eof, self.line, self.column));

        Ok(tokens)
    }
}
