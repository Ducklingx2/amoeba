use std::fmt;

// =========================
// SOURCE LOCATIONS
// =========================

#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

impl Span {
    pub fn point(line: usize, column: usize) -> Self {
        Self {
            start: Position { line, column },
            end: Position {
                line,
                column: column + 1,
            },
        }
    }

    pub fn new(start_line: usize, start_column: usize, end_line: usize, end_column: usize) -> Self {
        Self {
            start: Position {
                line: start_line,
                column: start_column,
            },
            end: Position {
                line: end_line,
                column: end_column,
            },
        }
    }
}

// =========================
// DIAGNOSTIC SEVERITY
// =========================

#[derive(Debug, Clone, Copy)]
pub enum Severity {
    Error,
    Warning,
    Help,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Error => write!(f, "error"),
            Severity::Warning => write!(f, "warning"),
            Severity::Help => write!(f, "help"),
        }
    }
}

// =========================
// DIAGNOSTIC
// =========================

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: String,
    pub title: String,
    pub message: String,
    pub span: Option<Span>,
}

impl Diagnostic {
    pub fn new(
        severity: Severity,
        code: impl Into<String>,
        title: impl Into<String>,
        message: impl Into<String>,
        span: Option<Span>,
    ) -> Self {
        Self {
            severity,
            code: code.into(),
            title: title.into(),
            message: message.into(),
            span,
        }
    }

    pub fn error(
        code: impl Into<String>,
        title: impl Into<String>,
        message: impl Into<String>,
        span: Option<Span>,
    ) -> Self {
        Self::new(Severity::Error, code, title, message, span)
    }

    pub fn warning(
        code: impl Into<String>,
        title: impl Into<String>,
        message: impl Into<String>,
        span: Option<Span>,
    ) -> Self {
        Self::new(Severity::Warning, code, title, message, span)
    }

    // =========================
    // RENDERING
    // =========================

    pub fn render(&self, filename: &str, source: &str) -> String {
        let mut output = format!("{}[{}]: {}\n", self.severity, self.code, self.title);

        if let Some(span) = self.span {
            let line_number = span.start.line;
            let column = span.start.column;

            output.push_str(&format!("  --> {}:{}:{}\n", filename, line_number, column));

            let lines: Vec<&str> = source.lines().collect();

            if let Some(source_line) = lines.get(line_number.saturating_sub(1)) {
                let width = line_number.to_string().len();

                output.push_str(&format!("{:>width$} |\n", "", width = width));

                output.push_str(&format!(
                    "{:>width$} | {}\n",
                    line_number,
                    source_line,
                    width = width
                ));

                let marker_length = if span.start.line == span.end.line {
                    span.end.column.saturating_sub(column).max(1)
                } else {
                    1
                };

                output.push_str(&format!(
                    "{:>width$} | {}{} {}\n",
                    "",
                    " ".repeat(column.saturating_sub(1)),
                    "~".repeat(marker_length),
                    self.message,
                    width = width
                ));
            }
        }

        output.push_str(&format!("\n{}\n", self.message));

        output
    }
}
