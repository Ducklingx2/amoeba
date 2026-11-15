use crate::parser::{BinaryOp, Expr, Mutability, Parameter, Stmt, UnaryOp};

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

// =========================
// RUNTIME VALUES
// =========================

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    String(String),
    Boolean(bool),
    List(Vec<Value>),
    Tuple(Vec<Value>),
    Void,
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Number(n) => write!(f, "{}", n),
            Value::String(s) => write!(f, "{}", s),
            Value::Boolean(b) => write!(f, "{}", b),

            Value::List(items) => {
                write!(f, "[")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", item)?;
                }
                write!(f, "]")
            }

            Value::Tuple(items) => {
                write!(f, "(")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", item)?;
                }
                write!(f, ")")
            }

            Value::Void => write!(f, "nothing"),
        }
    }
}

// =========================
// VARIABLES AND FUNCTIONS
// =========================

#[derive(Debug, Clone)]
struct Variable {
    value: Value,
    mutability: Mutability,
}

#[derive(Debug)]
struct Function {
    return_type: Option<String>,
    parameters: Vec<Parameter>,
    body: Vec<Stmt>,
    inferred_type: RefCell<Option<String>>,
}

#[derive(Debug)]
enum Flow {
    Continue,
    Return(Value),
}

// =========================
// INTERPRETER
// =========================

pub struct Interpreter {
    // Each function call gets its own variable scope.
    // Rc allows aliases to reference the same variable.
    scopes: Vec<HashMap<String, Rc<RefCell<Variable>>>>,

    // Rc allows function aliases to reference the same function.
    functions: HashMap<String, Rc<Function>>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            functions: HashMap::new(),
        }
    }

    // =========================
    // RUN PROGRAM
    // =========================

    pub fn interpret(&mut self, statements: &[Stmt]) -> Result<(), String> {
        match self.execute_block(statements)? {
            Flow::Continue => Ok(()),
            Flow::Return(_) => Err("'r' cannot be used outside a function".to_string()),
        }
    }

    fn execute_block(&mut self, statements: &[Stmt]) -> Result<Flow, String> {
        for statement in statements {
            match self.execute(statement)? {
                Flow::Continue => {}
                returned @ Flow::Return(_) => return Ok(returned),
            }
        }

        Ok(Flow::Continue)
    }

    // =========================
    // VARIABLE HELPERS
    // =========================

    fn find_variable(&self, name: &str) -> Option<Rc<RefCell<Variable>>> {
        for scope in self.scopes.iter().rev() {
            if let Some(variable) = scope.get(name) {
                return Some(Rc::clone(variable));
            }
        }

        None
    }

    fn declare_variable(
        &mut self,
        name: String,
        variable: Rc<RefCell<Variable>>,
    ) -> Result<(), String> {
        let scope = self.scopes.last_mut().unwrap();

        if scope.contains_key(&name) {
            return Err(format!(
                "Variable '{}' is already declared in this scope",
                name
            ));
        }

        scope.insert(name, variable);
        Ok(())
    }

    // =========================
    // EXECUTE STATEMENTS
    // =========================

    fn execute(&mut self, statement: &Stmt) -> Result<Flow, String> {
        match statement {
            Stmt::VariableDeclaration {
                mutability,
                declared_type,
                name,
                initializer,
            } => {
                let value = self.evaluate(initializer)?;

                if let Some(expected) = declared_type {
                    if !self.matches_type(&value, expected) {
                        return Err(format!(
                            "Type error: variable '{}' expects '{}', but received {:?}",
                            name, expected, value
                        ));
                    }
                }

                let variable = Rc::new(RefCell::new(Variable {
                    value,
                    mutability: mutability.clone(),
                }));

                self.declare_variable(name.clone(), variable)?;
            }

            Stmt::Print(expression) => {
                let value = self.evaluate(expression)?;
                println!("{}", value);
            }

            Stmt::If {
                branches,
                else_branch,
            } => {
                let mut executed = false;

                for (condition, body) in branches {
                    match self.evaluate(condition)? {
                        Value::Boolean(true) => {
                            match self.execute_block(body)? {
                                Flow::Continue => {}
                                returned @ Flow::Return(_) => {
                                    return Ok(returned);
                                }
                            }

                            executed = true;
                            break;
                        }

                        Value::Boolean(false) => {}

                        _ => {
                            return Err("Condition must evaluate to a boolean".to_string());
                        }
                    }
                }

                if !executed {
                    if let Some(body) = else_branch {
                        match self.execute_block(body)? {
                            Flow::Continue => {}
                            returned @ Flow::Return(_) => {
                                return Ok(returned);
                            }
                        }
                    }
                }
            }

            Stmt::Function {
                name,
                return_type,
                parameters,
                body,
            } => {
                if self.functions.contains_key(name) {
                    return Err(format!("Function '{}' is already declared", name));
                }

                let function = Rc::new(Function {
                    return_type: return_type.clone(),
                    parameters: parameters.clone(),
                    body: body.clone(),
                    inferred_type: RefCell::new(None),
                });

                self.functions.insert(name.clone(), function);
            }

            Stmt::Return(expression) => {
                let value = match expression {
                    Some(expression) => self.evaluate(expression)?,
                    None => Value::Void,
                };

                return Ok(Flow::Return(value));
            }

            Stmt::VariableAlias { original, alias } => {
                let variable = self.find_variable(original).ok_or_else(|| {
                    format!(
                        "Cannot create alias '{}': variable '{}' does not exist",
                        alias, original
                    )
                })?;

                self.declare_variable(alias.clone(), variable)?;
            }

            Stmt::FunctionAlias { original, alias } => {
                if self.functions.contains_key(alias) {
                    return Err(format!("Function '{}' is already declared", alias));
                }

                let function = self.functions.get(original).cloned().ok_or_else(|| {
                    format!(
                        "Cannot create alias '{}': function '{}' does not exist",
                        alias, original
                    )
                })?;

                self.functions.insert(alias.clone(), function);
            }

            Stmt::Expression(expression) => {
                self.evaluate(expression)?;
            }
        }

        Ok(Flow::Continue)
    }

    // =========================
    // EVALUATE EXPRESSIONS
    // =========================

    fn evaluate(&mut self, expression: &Expr) -> Result<Value, String> {
        match expression {
            Expr::Number(number) => {
                let value = number
                    .parse::<f64>()
                    .map_err(|_| format!("Invalid number: {}", number))?;

                Ok(Value::Number(value))
            }

            Expr::String(value) => Ok(Value::String(value.clone())),

            Expr::Boolean(value) => Ok(Value::Boolean(*value)),

            Expr::Identifier(name) => match self.find_variable(name) {
                Some(variable) => Ok(variable.borrow().value.clone()),

                None => Err(format!("Undefined variable: '{}'", name)),
            },

            Expr::Call { callee, arguments } => self.call_function(callee, arguments),

            Expr::List(elements) => {
                let mut values = Vec::new();

                for element in elements {
                    values.push(self.evaluate(element)?);
                }

                Ok(Value::List(values))
            }

            Expr::Tuple(elements) => {
                let mut values = Vec::new();

                for element in elements {
                    values.push(self.evaluate(element)?);
                }

                Ok(Value::Tuple(values))
            }

            Expr::Unary { operator, right } => {
                let value = self.evaluate(right)?;

                match operator {
                    UnaryOp::Negate => match value {
                        Value::Number(n) => Ok(Value::Number(-n)),

                        _ => Err("Cannot negate a non-number".to_string()),
                    },

                    UnaryOp::Not => match value {
                        Value::Boolean(b) => Ok(Value::Boolean(!b)),

                        _ => Err("'not' requires a boolean".to_string()),
                    },
                }
            }

            Expr::Binary {
                left,
                operator,
                right,
            } => {
                // Short-circuit AND.
                if matches!(operator, BinaryOp::And) {
                    match self.evaluate(left)? {
                        Value::Boolean(false) => {
                            return Ok(Value::Boolean(false));
                        }

                        Value::Boolean(true) => {}

                        _ => {
                            return Err("'and' requires boolean operands".to_string());
                        }
                    }
                }

                // Short-circuit OR.
                if matches!(operator, BinaryOp::Or) {
                    match self.evaluate(left)? {
                        Value::Boolean(true) => {
                            return Ok(Value::Boolean(true));
                        }

                        Value::Boolean(false) => {}

                        _ => {
                            return Err("'or' requires boolean operands".to_string());
                        }
                    }
                }

                let left_value = self.evaluate(left)?;
                let right_value = self.evaluate(right)?;

                self.evaluate_binary(left_value, operator, right_value)
            }

            Expr::Random { .. } => Err("Random expressions are not implemented yet".to_string()),
        }
    }

    // =========================
    // FUNCTION CALLS
    // =========================

    fn call_function(&mut self, callee: &Expr, arguments: &[Expr]) -> Result<Value, String> {
        let name = match callee {
            Expr::Identifier(name) => name,

            _ => {
                return Err("Only named functions can currently be called".to_string());
            }
        };

        let function = self
            .functions
            .get(name)
            .cloned()
            .ok_or_else(|| format!("Undefined function: '{}'", name))?;

        // Evaluate supplied arguments in the caller's scope.
        let mut argument_values = Vec::new();

        for argument in arguments {
            argument_values.push(self.evaluate(argument)?);
        }

        let required_count = function
            .parameters
            .iter()
            .filter(|parameter| parameter.default_value.is_none())
            .count();

        if argument_values.len() < required_count
            || argument_values.len() > function.parameters.len()
        {
            return Err(format!(
                "Function '{}' expects between {} and {} arguments, but received {}",
                name,
                required_count,
                function.parameters.len(),
                argument_values.len()
            ));
        }

        // Create a new local scope.
        self.scopes.push(HashMap::new());

        let execution = (|| -> Result<Value, String> {
            // Insert parameters one by one.
            // This allows default values to use earlier parameters.
            for (index, parameter) in function.parameters.iter().enumerate() {
                let value = if index < argument_values.len() {
                    argument_values[index].clone()
                } else {
                    let default = parameter.default_value.as_ref().ok_or_else(|| {
                        format!("Missing argument for parameter '{}'", parameter.name)
                    })?;

                    self.evaluate(default)?
                };

                if let Some(expected) = &parameter.declared_type {
                    if !self.matches_type(&value, expected) {
                        return Err(format!(
                            "Type error: parameter '{}' expects '{}', but received {:?}",
                            parameter.name, expected, value
                        ));
                    }
                }

                let variable = Rc::new(RefCell::new(Variable {
                    value,
                    mutability: Mutability::Mutable,
                }));

                self.declare_variable(parameter.name.clone(), variable)?;
            }

            let result = match self.execute_block(&function.body)? {
                Flow::Continue => Value::Void,
                Flow::Return(value) => value,
            };

            // Check explicitly declared return types.
            if let Some(expected) = &function.return_type {
                if !self.matches_type(&result, expected) {
                    return Err(format!(
                        "Return type error in '{}': expected '{}', but received {:?}",
                        name, expected, result
                    ));
                }
            } else {
                // Infer and consistently enforce the return type at runtime.
                let actual_type = self.type_name(&result);

                let mut inferred = function.inferred_type.borrow_mut();

                match inferred.as_ref() {
                    Some(previous) if previous != &actual_type => {
                        return Err(format!(
                            "Inconsistent return type in '{}': previously returned '{}', now returned '{}'",
                            name, previous, actual_type
                        ));
                    }

                    None => {
                        *inferred = Some(actual_type);
                    }

                    _ => {}
                }
            }

            Ok(result)
        })();

        // Always remove the function's local scope.
        self.scopes.pop();

        execution
    }

    // =========================
    // BINARY OPERATIONS
    // =========================

    fn evaluate_binary(
        &self,
        left: Value,
        operator: &BinaryOp,
        right: Value,
    ) -> Result<Value, String> {
        match operator {
            BinaryOp::Add => match (left, right) {
                (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),

                (Value::String(a), Value::String(b)) => Ok(Value::String(a + &b)),

                _ => Err("Invalid operands for addition".to_string()),
            },

            BinaryOp::Subtract => {
                let (a, b) = self.number_pair(left, right)?;
                Ok(Value::Number(a - b))
            }

            BinaryOp::Multiply => {
                let (a, b) = self.number_pair(left, right)?;
                Ok(Value::Number(a * b))
            }

            BinaryOp::Divide => {
                let (a, b) = self.number_pair(left, right)?;

                if b == 0.0 {
                    return Err("Division by zero".to_string());
                }

                Ok(Value::Number(a / b))
            }

            BinaryOp::Modulo => {
                let (a, b) = self.number_pair(left, right)?;

                if b == 0.0 {
                    return Err("Modulo by zero".to_string());
                }

                Ok(Value::Number(a % b))
            }

            BinaryOp::Power => {
                let (a, b) = self.number_pair(left, right)?;
                Ok(Value::Number(a.powf(b)))
            }

            BinaryOp::Equal => Ok(Value::Boolean(left == right)),

            BinaryOp::NotEqual => Ok(Value::Boolean(left != right)),

            BinaryOp::Less => {
                let (a, b) = self.number_pair(left, right)?;
                Ok(Value::Boolean(a < b))
            }

            BinaryOp::Greater => {
                let (a, b) = self.number_pair(left, right)?;
                Ok(Value::Boolean(a > b))
            }

            BinaryOp::LessEqual => {
                let (a, b) = self.number_pair(left, right)?;
                Ok(Value::Boolean(a <= b))
            }

            BinaryOp::GreaterEqual => {
                let (a, b) = self.number_pair(left, right)?;
                Ok(Value::Boolean(a >= b))
            }

            BinaryOp::And => match (left, right) {
                (Value::Boolean(a), Value::Boolean(b)) => Ok(Value::Boolean(a && b)),

                _ => Err("'and' requires boolean operands".to_string()),
            },

            BinaryOp::Or => match (left, right) {
                (Value::Boolean(a), Value::Boolean(b)) => Ok(Value::Boolean(a || b)),

                _ => Err("'or' requires boolean operands".to_string()),
            },

            BinaryOp::HyperOp(_) => Err("Hyperoperations are not implemented yet".to_string()),
        }
    }

    // =========================
    // TYPE CHECKING
    // =========================

    fn matches_type(&self, value: &Value, expected: &str) -> bool {
        match expected {
            "int" | "bigint" => {
                matches!(value, Value::Number(n) if n.fract() == 0.0)
            }

            "flt" | "dec" => {
                matches!(value, Value::Number(_))
            }

            "bool" => matches!(value, Value::Boolean(_)),
            "str" => matches!(value, Value::String(_)),
            "lst" => matches!(value, Value::List(_)),
            "tpl" => matches!(value, Value::Tuple(_)),
            "void" => matches!(value, Value::Void),

            _ => false,
        }
    }

    fn type_name(&self, value: &Value) -> String {
        match value {
            Value::Number(n) if n.fract() == 0.0 => "int".to_string(),
            Value::Number(_) => "flt".to_string(),
            Value::String(_) => "str".to_string(),
            Value::Boolean(_) => "bool".to_string(),
            Value::List(_) => "lst".to_string(),
            Value::Tuple(_) => "tpl".to_string(),
            Value::Void => "void".to_string(),
        }
    }

    // =========================
    // NUMBER HELPER
    // =========================

    fn number_pair(&self, left: Value, right: Value) -> Result<(f64, f64), String> {
        match (left, right) {
            (Value::Number(a), Value::Number(b)) => Ok((a, b)),

            _ => Err("This operation requires two numbers".to_string()),
        }
    }
}
