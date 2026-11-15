use crate::lexer::{Token, TokenKind};
use std::mem::discriminant;

// =========================
// ABSTRACT SYNTAX TREE
// =========================

#[derive(Debug, Clone)]
pub enum Expr {
    Number(String),
    String(String),
    Boolean(bool),
    Identifier(String),

    Call {
        callee: Box<Expr>,
        arguments: Vec<Expr>,
    },

    Unary {
        operator: UnaryOp,
        right: Box<Expr>,
    },

    Binary {
        left: Box<Expr>,
        operator: BinaryOp,
        right: Box<Expr>,
    },

    List(Vec<Expr>),
    Tuple(Vec<Expr>),

    Random {
        count: usize,
        source: RandomSource,
    },
}

#[derive(Debug, Clone)]
pub struct Parameter {
    pub name: String,
    pub declared_type: Option<String>,
    pub default_value: Option<Expr>,
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    Negate,
    Not,
}

#[derive(Debug, Clone)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Power,
    HyperOp(usize),

    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,

    And,
    Or,
}

#[derive(Debug, Clone)]
pub enum RandomSource {
    Range(Box<Expr>, Box<Expr>),
    Collection(Box<Expr>),
}

#[derive(Debug, Clone)]
pub enum Mutability {
    Mutable,
    Immutable,
    CollectionImmutable,
    FullyImmutable,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    VariableDeclaration {
        mutability: Mutability,
        declared_type: Option<String>,
        name: String,
        initializer: Expr,
    },

    Print(Expr),

    If {
        branches: Vec<(Expr, Vec<Stmt>)>,
        else_branch: Option<Vec<Stmt>>,
    },

    Function {
        name: String,
        return_type: Option<String>,
        parameters: Vec<Parameter>,
        body: Vec<Stmt>,
    },

    Return(Option<Expr>),

    VariableAlias {
        original: String,
        alias: String,
    },

    FunctionAlias {
        original: String,
        alias: String,
    },

    Expression(Expr),
}

// =========================
// PARSER
// =========================

pub struct Parser<'a> {
    tokens: &'a [Token],
    current: usize,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Result<Vec<Stmt>, String> {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            if self.matches(&TokenKind::Newline) {
                continue;
            }

            if self.matches(&TokenKind::Dedent) {
                continue;
            }

            statements.push(self.parse_statement()?);
        }

        Ok(statements)
    }

    // =========================
    // STATEMENTS
    // =========================

    fn parse_statement(&mut self) -> Result<Stmt, String> {
        if self.matches(&TokenKind::Mutable) {
            return self.parse_variable(Mutability::Mutable);
        }

        if self.matches(&TokenKind::Immutable) {
            return self.parse_variable(Mutability::Immutable);
        }

        if self.matches(&TokenKind::CollectionImmutable) {
            return self.parse_variable(Mutability::CollectionImmutable);
        }

        if self.matches(&TokenKind::FullyImmutable) {
            return self.parse_variable(Mutability::FullyImmutable);
        }

        if self.matches(&TokenKind::Print) {
            return self.parse_print();
        }

        if self.matches(&TokenKind::If) {
            return self.parse_if();
        }

        if self.matches(&TokenKind::Function) {
            return self.parse_function();
        }

        if self.matches(&TokenKind::Return) {
            return self.parse_return();
        }

        if self.matches(&TokenKind::VariableAlias) {
            return self.parse_alias(false);
        }

        if self.matches(&TokenKind::FunctionAlias) {
            return self.parse_alias(true);
        }

        // Expression statements, including function calls.
        let expression = self.parse_expression()?;

        Ok(Stmt::Expression(expression))
    }

    // =========================
    // VARIABLES
    // =========================

    fn parse_variable(&mut self, mutability: Mutability) -> Result<Stmt, String> {
        let mut declared_type = None;

        if let TokenKind::Type(name) = self.peek().kind.clone() {
            declared_type = Some(name);
            self.advance();
        }

        let name = self.consume_identifier("Expected variable name")?;

        self.consume(&TokenKind::Assign, "Expected '=' after variable name")?;

        let mut initializer = self.parse_expression()?;

        // v str name = Vihaan
        if declared_type.as_deref() == Some("str") {
            if let Expr::Identifier(value) = initializer {
                initializer = Expr::String(value);
            }
        }

        Ok(Stmt::VariableDeclaration {
            mutability,
            declared_type,
            name,
            initializer,
        })
    }

    // =========================
    // PRINT
    // =========================

    fn parse_print(&mut self) -> Result<Stmt, String> {
        let expression = self.parse_expression()?;

        Ok(Stmt::Print(expression))
    }

    // =========================
    // RETURN
    // =========================

    fn parse_return(&mut self) -> Result<Stmt, String> {
        // Bare return.
        if self.check(&TokenKind::Newline) || self.check(&TokenKind::Dedent) || self.is_at_end() {
            return Ok(Stmt::Return(None));
        }

        let value = self.parse_expression()?;

        Ok(Stmt::Return(Some(value)))
    }

    // =========================
    // IF / ELSE IF / ELSE
    // =========================

    fn parse_if(&mut self) -> Result<Stmt, String> {
        let condition = self.parse_parenthesized_condition()?;
        let body = self.parse_required_block()?;

        let mut branches = vec![(condition, body)];
        let mut else_branch = None;

        while self.matches(&TokenKind::Slash) {
            if self.check(&TokenKind::LeftParen) {
                let condition = self.parse_parenthesized_condition()?;
                let body = self.parse_required_block()?;

                branches.push((condition, body));
            } else {
                else_branch = Some(self.parse_required_block()?);
                break;
            }
        }

        Ok(Stmt::If {
            branches,
            else_branch,
        })
    }

    fn parse_parenthesized_condition(&mut self) -> Result<Expr, String> {
        self.consume(&TokenKind::LeftParen, "Expected '(' before condition")?;

        let condition = self.parse_expression()?;

        self.consume(&TokenKind::RightParen, "Expected ')' after condition")?;

        Ok(condition)
    }

    // =========================
    // FUNCTIONS
    // =========================

    fn parse_function(&mut self) -> Result<Stmt, String> {
        let mut return_type = None;

        // Optional return type:
        // f int Addition(...)
        if let TokenKind::Type(name) = self.peek().kind.clone() {
            return_type = Some(name);
            self.advance();
        }

        let name = self.consume_identifier("Expected function name")?;

        self.consume(&TokenKind::LeftParen, "Expected '(' after function name")?;

        let mut parameters = Vec::new();
        let mut found_default = false;

        // Parse parameters.
        if !self.check(&TokenKind::RightParen) {
            loop {
                let mut declared_type = None;

                // Optional parameter type.
                if let TokenKind::Type(name) = self.peek().kind.clone() {
                    declared_type = Some(name);
                    self.advance();
                }

                let parameter_name = self.consume_identifier("Expected parameter name")?;

                // Optional default value.
                let default_value = if self.matches(&TokenKind::Assign) {
                    found_default = true;
                    Some(self.parse_expression()?)
                } else {
                    if found_default {
                        return Err(
                            self.error("Required parameters cannot follow default parameters")
                        );
                    }

                    None
                };

                parameters.push(Parameter {
                    name: parameter_name,
                    declared_type,
                    default_value,
                });

                if !self.matches(&TokenKind::Comma) {
                    break;
                }
            }
        }

        self.consume(
            &TokenKind::RightParen,
            "Expected ')' after function parameters",
        )?;

        let body = self.parse_required_block()?;

        Ok(Stmt::Function {
            name,
            return_type,
            parameters,
            body,
        })
    }

    // =========================
    // ALIASES
    // =========================

    fn parse_alias(&mut self, function: bool) -> Result<Stmt, String> {
        let original = self.consume_identifier("Expected original name")?;

        self.consume_identifier_as("as")?;

        let alias = self.consume_identifier("Expected alias name")?;

        if function {
            Ok(Stmt::FunctionAlias { original, alias })
        } else {
            Ok(Stmt::VariableAlias { original, alias })
        }
    }

    // =========================
    // INDENTED BLOCKS
    // =========================

    fn parse_required_block(&mut self) -> Result<Vec<Stmt>, String> {
        self.consume(&TokenKind::Newline, "Expected a new line before block")?;

        self.consume(&TokenKind::Indent, "Expected an indented block")?;

        let mut statements = Vec::new();

        while !self.check(&TokenKind::Dedent) && !self.is_at_end() {
            if self.matches(&TokenKind::Newline) {
                continue;
            }

            statements.push(self.parse_statement()?);
        }

        self.consume(&TokenKind::Dedent, "Expected the end of the block")?;

        Ok(statements)
    }

    // =========================
    // EXPRESSIONS
    // =========================

    fn parse_expression(&mut self) -> Result<Expr, String> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut expression = self.parse_and()?;

        while self.matches(&TokenKind::Or) {
            let right = self.parse_and()?;

            expression = self.binary(expression, BinaryOp::Or, right);
        }

        Ok(expression)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut expression = self.parse_equality()?;

        while self.matches(&TokenKind::And) {
            let right = self.parse_equality()?;

            expression = self.binary(expression, BinaryOp::And, right);
        }

        Ok(expression)
    }

    fn parse_equality(&mut self) -> Result<Expr, String> {
        let mut expression = self.parse_comparison()?;

        loop {
            let operator = if self.matches(&TokenKind::Equal) {
                Some(BinaryOp::Equal)
            } else if self.matches(&TokenKind::NotEqual) {
                Some(BinaryOp::NotEqual)
            } else {
                None
            };

            let Some(operator) = operator else {
                break;
            };

            let right = self.parse_comparison()?;

            expression = self.binary(expression, operator, right);
        }

        Ok(expression)
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut expression = self.parse_term()?;

        loop {
            let operator = if self.matches(&TokenKind::Less) {
                Some(BinaryOp::Less)
            } else if self.matches(&TokenKind::Greater) {
                Some(BinaryOp::Greater)
            } else if self.matches(&TokenKind::LessEqual) {
                Some(BinaryOp::LessEqual)
            } else if self.matches(&TokenKind::GreaterEqual) {
                Some(BinaryOp::GreaterEqual)
            } else {
                None
            };

            let Some(operator) = operator else {
                break;
            };

            let right = self.parse_term()?;

            expression = self.binary(expression, operator, right);
        }

        Ok(expression)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut expression = self.parse_factor()?;

        loop {
            let operator = if self.matches(&TokenKind::Plus) {
                Some(BinaryOp::Add)
            } else if self.matches(&TokenKind::Minus) {
                Some(BinaryOp::Subtract)
            } else {
                None
            };

            let Some(operator) = operator else {
                break;
            };

            let right = self.parse_factor()?;

            expression = self.binary(expression, operator, right);
        }

        Ok(expression)
    }

    fn parse_factor(&mut self) -> Result<Expr, String> {
        let mut expression = self.parse_unary()?;

        loop {
            let operator = if self.matches(&TokenKind::Multiply) {
                Some(BinaryOp::Multiply)
            } else if self.matches(&TokenKind::Slash) {
                Some(BinaryOp::Divide)
            } else if self.matches(&TokenKind::Modulo) {
                Some(BinaryOp::Modulo)
            } else {
                None
            };

            let Some(operator) = operator else {
                break;
            };

            let right = self.parse_unary()?;

            expression = self.binary(expression, operator, right);
        }

        Ok(expression)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        if self.matches(&TokenKind::Minus) {
            let right = self.parse_unary()?;

            return Ok(Expr::Unary {
                operator: UnaryOp::Negate,
                right: Box::new(right),
            });
        }

        if self.matches(&TokenKind::Not) {
            let right = self.parse_unary()?;

            return Ok(Expr::Unary {
                operator: UnaryOp::Not,
                right: Box::new(right),
            });
        }

        self.parse_power()
    }

    fn parse_power(&mut self) -> Result<Expr, String> {
        let expression = self.parse_primary()?;

        if self.matches(&TokenKind::Power) {
            let right = self.parse_unary()?;

            return Ok(self.binary(expression, BinaryOp::Power, right));
        }

        if let TokenKind::HyperOp(count) = self.peek().kind.clone() {
            self.advance();

            let right = self.parse_unary()?;

            return Ok(self.binary(expression, BinaryOp::HyperOp(count), right));
        }

        Ok(expression)
    }

    // =========================
    // PRIMARY EXPRESSIONS
    // =========================

    fn parse_primary(&mut self) -> Result<Expr, String> {
        let token = self.advance().clone();

        let mut expression = match token.kind {
            TokenKind::Number(value) => Expr::Number(value),

            TokenKind::String(value) => Expr::String(value),

            TokenKind::True => Expr::Boolean(true),

            TokenKind::False => Expr::Boolean(false),

            TokenKind::Identifier(name) => Expr::Identifier(name),

            TokenKind::LeftParen => {
                if self.matches(&TokenKind::RightParen) {
                    Expr::Tuple(Vec::new())
                } else {
                    let first = self.parse_expression()?;

                    if self.matches(&TokenKind::Comma) {
                        let mut elements = vec![first];

                        while !self.check(&TokenKind::RightParen) {
                            elements.push(self.parse_expression()?);

                            if !self.matches(&TokenKind::Comma) {
                                break;
                            }
                        }

                        self.consume(&TokenKind::RightParen, "Expected ')' after tuple")?;

                        Expr::Tuple(elements)
                    } else {
                        self.consume(&TokenKind::RightParen, "Expected ')' after expression")?;

                        first
                    }
                }
            }

            TokenKind::LeftBracket => {
                let mut elements = Vec::new();

                if !self.check(&TokenKind::RightBracket) {
                    loop {
                        elements.push(self.parse_expression()?);

                        if !self.matches(&TokenKind::Comma) {
                            break;
                        }
                    }
                }

                self.consume(&TokenKind::RightBracket, "Expected ']' after list")?;

                Expr::List(elements)
            }

            TokenKind::Random => self.parse_random()?,

            _ => {
                return Err(format!(
                    "Unexpected token at line {}, column {}",
                    token.line, token.column
                ));
            }
        };

        // Function calls and nested calls.
        // Example: Addition(10, Multiply(2, 3))
        while self.matches(&TokenKind::LeftParen) {
            let mut arguments = Vec::new();

            if !self.check(&TokenKind::RightParen) {
                loop {
                    arguments.push(self.parse_expression()?);

                    if !self.matches(&TokenKind::Comma) {
                        break;
                    }
                }
            }

            self.consume(
                &TokenKind::RightParen,
                "Expected ')' after function arguments",
            )?;

            expression = Expr::Call {
                callee: Box::new(expression),
                arguments,
            };
        }

        Ok(expression)
    }

    // =========================
    // RANDOM
    // =========================

    fn parse_random(&mut self) -> Result<Expr, String> {
        let mut count = 1;

        if self.matches(&TokenKind::Dot) {
            let token = self.advance().clone();

            if let TokenKind::Number(value) = token.kind {
                count = value
                    .parse::<usize>()
                    .map_err(|_| "Invalid random count".to_string())?;
            } else {
                return Err(self.error("Expected count after rdm."));
            }
        }

        self.consume(&TokenKind::LeftParen, "Expected '(' after rdm")?;

        let first = self.parse_expression()?;

        let source = if self.matches(&TokenKind::Colon) {
            let second = self.parse_expression()?;

            RandomSource::Range(Box::new(first), Box::new(second))
        } else {
            RandomSource::Collection(Box::new(first))
        };

        self.consume(
            &TokenKind::RightParen,
            "Expected ')' after random expression",
        )?;

        Ok(Expr::Random { count, source })
    }

    // =========================
    // HELPERS
    // =========================

    fn binary(&self, left: Expr, operator: BinaryOp, right: Expr) -> Expr {
        Expr::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }
    }

    fn consume_identifier(&mut self, message: &str) -> Result<String, String> {
        match self.advance().kind.clone() {
            TokenKind::Identifier(name) => Ok(name),
            _ => Err(self.error(message)),
        }
    }

    fn consume_identifier_as(&mut self, expected: &str) -> Result<(), String> {
        match self.advance().kind.clone() {
            TokenKind::Identifier(name) if name == expected => Ok(()),
            _ => Err(self.error(&format!("Expected '{}'", expected))),
        }
    }

    fn consume(&mut self, expected: &TokenKind, message: &str) -> Result<(), String> {
        if self.matches(expected) {
            Ok(())
        } else {
            Err(self.error(message))
        }
    }

    fn matches(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn check(&self, kind: &TokenKind) -> bool {
        if self.is_at_end() {
            return false;
        }

        discriminant(&self.peek().kind) == discriminant(kind)
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }

        &self.tokens[self.current - 1]
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn is_at_end(&self) -> bool {
        matches!(self.tokens[self.current].kind, TokenKind::Eof)
    }

    fn error(&self, message: &str) -> String {
        let token = self.peek();

        format!(
            "Parser error at line {}, column {}: {}",
            token.line, token.column, message
        )
    }
}
