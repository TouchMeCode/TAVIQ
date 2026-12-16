use std::collections::HashMap;
use std::fmt;
use std::io::Write;

use crate::ast::{BinaryOperator, Expression, Statement};

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Text(String),
    Integer(i64),
}

impl Value {
    fn type_name(&self) -> &'static str {
        match self {
            Value::Text(_) => "Text",
            Value::Integer(_) => "Integer",
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Text(text) => write!(formatter, "{}", text),
            Value::Integer(number) => write!(formatter, "{}", number),
        }
    }
}

pub fn interpret(statements: &[Statement]) -> Result<(), String> {
    let mut output = std::io::stdout();
    interpret_with_output(statements, &mut output)
}

fn interpret_with_output<W: Write>(statements: &[Statement], output: &mut W) -> Result<(), String> {
    let mut variables: HashMap<String, Value> = HashMap::new();

    for statement in statements {
        match statement {
            Statement::CreateIntelligence { name } => {
                write_line(output, &format!("Intelligence '{}' created.", name))?;
            }

            Statement::VariableDeclaration { name, value } => {
                let evaluated = evaluate(value, &variables)?;
                variables.insert(name.clone(), evaluated);
            }

            Statement::Show { value } => {
                let evaluated = evaluate(value, &variables)?;
                write_line(output, &evaluated.to_string())?;
            }
        }
    }

    Ok(())
}

fn evaluate(expression: &Expression, variables: &HashMap<String, Value>) -> Result<Value, String> {
    match expression {
        Expression::String(value) => Ok(Value::Text(value.clone())),

        Expression::Number(digits) => parse_integer(digits),

        Expression::Identifier(name) => match variables.get(name) {
            Some(value) => Ok(value.clone()),
            None => Err(format!("Undefined variable '{}'", name)),
        },

        Expression::Binary { left, operator, right } => {
            let left_value = evaluate(left, variables)?;
            let right_value = evaluate(right, variables)?;

            match operator {
                BinaryOperator::Add => add(left_value, right_value),
                BinaryOperator::Subtract => subtract(left_value, right_value),
            }
        }
    }
}

fn parse_integer(digits: &str) -> Result<Value, String> {
    match digits.parse::<i64>() {
        Ok(number) => Ok(Value::Integer(number)),
        Err(_) => Err(format!(
            "Integer literal '{}' is outside the Integer range ({} to {})",
            digits,
            i64::MIN,
            i64::MAX
        )),
    }
}

fn add(left: Value, right: Value) -> Result<Value, String> {
    match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => match a.checked_add(b) {
            Some(result) => Ok(Value::Integer(result)),
            None => Err(format!(
                "Integer overflow: {} + {} is outside the Integer range ({} to {})",
                a,
                b,
                i64::MIN,
                i64::MAX
            )),
        },

        (Value::Text(a), Value::Text(b)) => {
            let mut joined = a;
            joined.push_str(&b);
            Ok(Value::Text(joined))
        }

        (left, right) => Err(format!(
            "Cannot add {} and {}",
            left.type_name(),
            right.type_name()
        )),
    }
}

fn subtract(left: Value, right: Value) -> Result<Value, String> {
    match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => match a.checked_sub(b) {
            Some(result) => Ok(Value::Integer(result)),
            None => Err(format!(
                "Integer overflow: {} - {} is outside the Integer range ({} to {})",
                a,
                b,
                i64::MIN,
                i64::MAX
            )),
        },

        (left, right) => Err(format!(
            "Cannot subtract {} from {}",
            right.type_name(),
            left.type_name()
        )),
    }
}

fn write_line<W: Write>(output: &mut W, text: &str) -> Result<(), String> {
    match writeln!(output, "{}", text) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("Output error: {}", error)),
    }
}

#[cfg(test)]
mod tests {
    use super::interpret_with_output;
    use crate::lexer::lex;
    use crate::parser::Parser;

    fn run(source: &str) -> (Result<(), String>, String) {
        let tokens = lex(source).expect("lexer should succeed");
        let mut parser = Parser::new(tokens);
        let statements = parser.parse_program().expect("parser should succeed");

        let mut buffer: Vec<u8> = Vec::new();
        let result = interpret_with_output(&statements, &mut buffer);
        let printed = String::from_utf8(buffer).expect("output should be valid UTF-8");

        (result, printed)
    }

    #[test]
    fn shows_string_literal() {
        let (result, printed) = run("show \"Hello from TAVIQ!\"");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "Hello from TAVIQ!\n");
    }

    #[test]
    fn shows_integer_literal() {
        let (result, printed) = run("show 2026");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "2026\n");
    }

    #[test]
    fn variable_declaration_prints_nothing() {
        let (result, printed) = run("let name = \"TAVIQ\"");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "");
    }

    #[test]
    fn shows_declared_variable() {
        let (result, printed) = run("let name = \"TAVIQ\"\nshow name");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "TAVIQ\n");
    }

    #[test]
    fn decimal_text_in_string_is_kept_as_text() {
        let (result, printed) = run("let version = \"0.1\"\nshow version");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "0.1\n");
    }

    #[test]
    fn redeclaring_variable_replaces_value() {
        let (result, printed) = run("let name = \"A\"\nlet name = \"B\"\nshow name");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "B\n");
    }

    #[test]
    fn variable_can_copy_another_variable() {
        let (result, printed) = run("let a = 7\nlet b = a\nshow b");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "7\n");
    }

    #[test]
    fn creates_intelligence() {
        let (result, printed) = run("create intelligence Assistant");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "Intelligence 'Assistant' created.\n");
    }

    #[test]
    fn runs_full_example_with_multiple_variables() {
        let source = "create intelligence Assistant\n\
                      \n\
                      let name = \"TAVIQ\"\n\
                      let version = \"0.1\"\n\
                      let year = 2026\n\
                      \n\
                      show name\n\
                      show version\n\
                      show year\n\
                      \n\
                      show \"Hello from TAVIQ!\"\n";

        let (result, printed) = run(source);
        assert_eq!(result, Ok(()));
        assert_eq!(
            printed,
            "Intelligence 'Assistant' created.\nTAVIQ\n0.1\n2026\nHello from TAVIQ!\n"
        );
    }

    #[test]
    fn showing_undefined_variable_is_runtime_error() {
        let (result, printed) = run("show unknown");
        assert_eq!(result, Err("Undefined variable 'unknown'".to_string()));
        assert_eq!(printed, "");
    }

    #[test]
    fn assigning_from_undefined_variable_is_runtime_error() {
        let (result, _) = run("let a = missing");
        assert_eq!(result, Err("Undefined variable 'missing'".to_string()));
    }

    #[test]
    fn runtime_error_stops_execution() {
        let (result, printed) = run("show \"before\"\nshow unknown\nshow \"after\"");
        assert_eq!(result, Err("Undefined variable 'unknown'".to_string()));
        assert_eq!(printed, "before\n");
    }

    #[test]
    fn adds_integers() {
        let (result, printed) = run("show 1 + 2\nshow 10 + 20");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "3\n30\n");
    }

    #[test]
    fn subtracts_integers() {
        let (result, printed) = run("show 5 - 3\nshow 7 - 1");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "2\n6\n");
    }

    #[test]
    fn subtraction_can_give_negative_result() {
        let (result, printed) = run("show 1 - 5");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "-4\n");
    }

    #[test]
    fn chained_operators_run_from_left_to_right() {
        let (result, printed) = run("show 10 - 3 - 2\nshow 1 + 2 - 3");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "5\n0\n");
    }

    #[test]
    fn joins_text_with_plus() {
        let (result, printed) = run("show \"Hello\" + \" World\"");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "Hello World\n");
    }

    #[test]
    fn digits_inside_text_are_joined_not_added() {
        let (result, printed) = run("show \"1\" + \"2\"");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "12\n");
    }

    #[test]
    fn stores_result_of_expression_in_variable() {
        let (result, printed) = run("let total = 1 + 2\nshow total");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "3\n");
    }

    #[test]
    fn uses_variables_in_arithmetic() {
        let (result, printed) = run("let price = 100\nlet discount = 15\nlet total = price - discount\nshow total + 1");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "86\n");
    }

    #[test]
    fn uses_variables_in_text_joining() {
        let (result, printed) = run("let first = \"TA\"\nlet second = \"VIQ\"\nshow first + second");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "TAVIQ\n");
    }

    #[test]
    fn adding_text_and_integer_is_runtime_error() {
        let (result, printed) = run("show \"Score: \" + 10");
        assert_eq!(result, Err("Cannot add Text and Integer".to_string()));
        assert_eq!(printed, "");
    }

    #[test]
    fn adding_integer_and_text_is_runtime_error() {
        let (result, _) = run("show 10 + \"Hello\"");
        assert_eq!(result, Err("Cannot add Integer and Text".to_string()));
    }

    #[test]
    fn digits_inside_text_are_not_converted_to_integer() {
        let (result, _) = run("show \"1\" + 2");
        assert_eq!(result, Err("Cannot add Text and Integer".to_string()));
    }

    #[test]
    fn subtracting_text_is_runtime_error() {
        let (result, _) = run("show \"Hello\" - \"World\"");
        assert_eq!(result, Err("Cannot subtract Text from Text".to_string()));
    }

    #[test]
    fn subtracting_text_from_integer_is_runtime_error() {
        let (result, _) = run("show 5 - \"a\"");
        assert_eq!(result, Err("Cannot subtract Text from Integer".to_string()));
    }

    #[test]
    fn type_error_inside_variable_is_runtime_error() {
        let (result, _) = run("let label = \"Score: \"\nlet score = 10\nshow label + score");
        assert_eq!(result, Err("Cannot add Text and Integer".to_string()));
    }

    #[test]
    fn largest_integer_is_allowed() {
        let (result, printed) = run("show 9223372036854775806 + 1");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "9223372036854775807\n");
    }

    #[test]
    fn smallest_integer_is_allowed() {
        let (result, printed) = run("show 0 - 9223372036854775807 - 1");
        assert_eq!(result, Ok(()));
        assert_eq!(printed, "-9223372036854775808\n");
    }

    #[test]
    fn addition_overflow_is_runtime_error() {
        let (result, _) = run("show 9223372036854775807 + 1");
        assert_eq!(
            result,
            Err("Integer overflow: 9223372036854775807 + 1 is outside the Integer range (-9223372036854775808 to 9223372036854775807)".to_string())
        );
    }

    #[test]
    fn subtraction_underflow_is_runtime_error() {
        let (result, _) = run("show 0 - 9223372036854775807 - 1 - 1");
        assert_eq!(
            result,
            Err("Integer overflow: -9223372036854775808 - 1 is outside the Integer range (-9223372036854775808 to 9223372036854775807)".to_string())
        );
    }

    #[test]
    fn integer_literal_too_large_is_runtime_error() {
        let (result, _) = run("show 9223372036854775808");
        assert_eq!(
            result,
            Err("Integer literal '9223372036854775808' is outside the Integer range (-9223372036854775808 to 9223372036854775807)".to_string())
        );
    }

    #[test]
    fn undefined_variable_inside_expression_is_runtime_error() {
        let (result, _) = run("show missing + 1");
        assert_eq!(result, Err("Undefined variable 'missing'".to_string()));
    }

    #[test]
    fn type_error_stops_execution() {
        let (result, printed) = run("show \"before\"\nshow \"a\" + 1\nshow \"after\"");
        assert_eq!(result, Err("Cannot add Text and Integer".to_string()));
        assert_eq!(printed, "before\n");
    }
}
