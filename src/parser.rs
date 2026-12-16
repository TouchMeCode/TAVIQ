use crate::ast::{BinaryOperator, Expression, Statement};
use crate::lexer::{Token, TokenKind};



// ==========================================
// PARSER ENGINE
// ==========================================

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

// ==========================================
// PARSER IMPLEMENTATION
// ==========================================

impl Parser {

    // Constructor
    pub fn new(tokens: Vec<Token>) -> Self {

        Self {
            tokens,
            current: 0,
        }

    }

    // Read current token
    fn peek(&self) -> &Token {
    self.tokens
        .get(self.current)
        .unwrap_or_else(|| self.tokens.last().expect("Token list cannot be empty"))
}

    // Move to next token
    fn advance(&mut self) -> Token {

        let token = self.peek().clone();

        if !matches!(&token.kind, TokenKind::Eof) {
            self.current += 1;
        }

        token

    }

    // Skip empty lines
    fn skip_newlines(&mut self) {

        while matches!(
            &self.peek().kind,
            TokenKind::Newline
        ) {

            self.advance();

        }

    }

    // Parse CREATE INTELLIGENCE
    fn parse_create(&mut self) -> Result<Statement, String> {

        self.advance();

        let intelligence = self.advance();

        if !matches!(
            &intelligence.kind,
            TokenKind::Intelligence
        ) {

            return Err(format!(
                "Expected 'intelligence' at line {}",
                intelligence.line
            ));

        }

        let name_token = self.advance();

        let name = match name_token.kind {

            TokenKind::Identifier(name) => name,

            _ => {

                return Err(format!(
                    "Expected intelligence name at line {}",
                    name_token.line
                ));

            }

        };

        Ok(Statement::CreateIntelligence {
            name,
        })

    }

    // Parse VARIABLE DECLARATION
fn parse_variable(&mut self) -> Result<Statement, String> {

    self.advance(); // consume let

    // Read variable name
    let name_token = self.advance();

    let name = match name_token.kind {
        TokenKind::Identifier(name) => name,
        _ => {
            return Err(format!(
                "Expected variable name at line {}",
                name_token.line
            ));
        }
    };

    // Check equal sign
    let equal_token = self.advance();

    if !matches!(equal_token.kind, TokenKind::Equal) {
        return Err(format!(
            "Expected '=' at line {}",
            equal_token.line
        ));
    }

    // Read variable value
    let value = self.parse_expression()?;

    Ok(Statement::VariableDeclaration {
        name,
        value,
    })
}

    // Parse SHOW
    fn parse_show(&mut self) -> Result<Statement, String> {

        self.advance();

        let value = self.parse_expression()?;

        Ok(Statement::Show {
            value,
        })

    }

    fn parse_expression(&mut self) -> Result<Expression, String> {

        let mut left = self.parse_primary()?;

        while let Some(operator) = binary_operator(&self.peek().kind) {

            self.advance();

            let right = self.parse_primary()?;

            left = Expression::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };

        }

        Ok(left)

    }

    fn parse_primary(&mut self) -> Result<Expression, String> {

        let token = self.advance();

        match token.kind {

            TokenKind::String(value) => Ok(Expression::String(value)),

            TokenKind::Number(value) => Ok(Expression::Number(value)),

            TokenKind::Identifier(name) => Ok(Expression::Identifier(name)),

            _ => Err(format!(
                "Expected string, number, or variable name at line {}, column {}",
                token.line,
                token.column
            )),

        }

    }

    // Parse individual statement
    fn parse_statement(&mut self) -> Result<Statement, String> {

       match &self.peek().kind {

    TokenKind::Create => {
        self.parse_create()
    }

    TokenKind::Let => {
        self.parse_variable()
    }

    TokenKind::Show => {
        self.parse_show()
    }

    _ => {
        let token = self.peek();

        Err(format!(
            "Unexpected token at line {}, column {}",
            token.line,
            token.column
        ))
    }
}

    }

    // Parse entire program
    pub fn parse_program(&mut self) -> Result<Vec<Statement>, String> {

        let mut statements = Vec::new();

        self.skip_newlines();

        while !matches!(
            &self.peek().kind,
            TokenKind::Eof
        ) {

            let statement = self.parse_statement()?;

            statements.push(statement);

            if matches!(
                &self.peek().kind,
                TokenKind::Newline
            ) {

                self.skip_newlines();

            } else if !matches!(
                &self.peek().kind,
                TokenKind::Eof
            ) {

                let token = self.peek();

                return Err(format!(
                    "Expected newline at line {}, column {}",
                    token.line,
                    token.column
                ));

            }

        }

        Ok(statements)

    }

}

fn binary_operator(kind: &TokenKind) -> Option<BinaryOperator> {

    match kind {

        TokenKind::Plus => Some(BinaryOperator::Add),

        TokenKind::Minus => Some(BinaryOperator::Subtract),

        _ => None,

    }

}

#[cfg(test)]
mod tests {
    use super::Parser;
    use crate::ast::{BinaryOperator, Expression, Statement};
    use crate::lexer::lex;

    fn parse(source: &str) -> Result<Vec<Statement>, String> {
        let tokens = lex(source).expect("lexer should succeed");
        let mut parser = Parser::new(tokens);
        parser.parse_program()
    }

    fn number(value: &str) -> Expression {
        Expression::Number(value.to_string())
    }

    fn binary(left: Expression, operator: BinaryOperator, right: Expression) -> Expression {
        Expression::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }
    }

    fn show(value: Expression) -> Vec<Statement> {
        vec![Statement::Show { value }]
    }

    #[test]
    fn parses_addition() {
        assert_eq!(
            parse("show 1 + 2"),
            Ok(show(binary(number("1"), BinaryOperator::Add, number("2"))))
        );
    }

    #[test]
    fn parses_subtraction() {
        assert_eq!(
            parse("show 5 - 3"),
            Ok(show(binary(number("5"), BinaryOperator::Subtract, number("3"))))
        );
    }

    #[test]
    fn parses_multi_digit_addition() {
        assert_eq!(
            parse("show 10 + 20"),
            Ok(show(binary(number("10"), BinaryOperator::Add, number("20"))))
        );
    }

    #[test]
    fn parses_subtraction_with_result_below_operands() {
        assert_eq!(
            parse("show 7 - 1"),
            Ok(show(binary(number("7"), BinaryOperator::Subtract, number("1"))))
        );
    }

    #[test]
    fn parses_operators_without_spaces() {
        assert_eq!(
            parse("show 10+20"),
            Ok(show(binary(number("10"), BinaryOperator::Add, number("20"))))
        );
    }

    #[test]
    fn chains_operators_from_left_to_right() {
        let one_plus_two = binary(number("1"), BinaryOperator::Add, number("2"));
        assert_eq!(
            parse("show 1 + 2 - 3"),
            Ok(show(binary(one_plus_two, BinaryOperator::Subtract, number("3"))))
        );
    }

    #[test]
    fn parses_binary_expression_in_let() {
        assert_eq!(
            parse("let total = count + 1"),
            Ok(vec![Statement::VariableDeclaration {
                name: "total".to_string(),
                value: binary(
                    Expression::Identifier("count".to_string()),
                    BinaryOperator::Add,
                    number("1"),
                ),
            }])
        );
    }

    #[test]
    fn still_parses_single_number() {
        assert_eq!(parse("show 1"), Ok(show(number("1"))));
    }

    #[test]
    fn still_parses_string() {
        assert_eq!(
            parse("show \"hello\""),
            Ok(show(Expression::String("hello".to_string())))
        );
    }

    #[test]
    fn still_parses_identifier() {
        assert_eq!(
            parse("show name"),
            Ok(show(Expression::Identifier("name".to_string())))
        );
    }

    #[test]
    fn binary_expression_is_followed_by_next_statement() {
        assert_eq!(
            parse("show 1 + 2\nshow 3"),
            Ok(vec![
                Statement::Show {
                    value: binary(number("1"), BinaryOperator::Add, number("2")),
                },
                Statement::Show { value: number("3") },
            ])
        );
    }

    #[test]
    fn missing_right_operand_is_error() {
        assert_eq!(
            parse("show 1 +"),
            Err("Expected string, number, or variable name at line 1, column 9".to_string())
        );
    }

    #[test]
    fn missing_right_operand_before_newline_is_error() {
        assert_eq!(
            parse("show 1 -\nshow 2"),
            Err("Expected string, number, or variable name at line 1, column 9".to_string())
        );
    }

    #[test]
    fn missing_left_operand_is_error() {
        assert_eq!(
            parse("show + 2"),
            Err("Expected string, number, or variable name at line 1, column 6".to_string())
        );
    }

    #[test]
    fn double_operator_is_error() {
        assert_eq!(
            parse("show 1 + + 2"),
            Err("Expected string, number, or variable name at line 1, column 10".to_string())
        );
    }

    #[test]
    fn missing_operator_between_values_is_error() {
        assert_eq!(
            parse("show 1 2"),
            Err("Expected newline at line 1, column 8".to_string())
        );
    }

    #[test]
    fn keyword_as_operand_is_error() {
        assert_eq!(
            parse("show 1 + show"),
            Err("Expected string, number, or variable name at line 1, column 10".to_string())
        );
    }
}
