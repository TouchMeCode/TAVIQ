#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Create,
    Intelligence,
    Show,
    Let,
    Brain,
    Function,
    Return,

    Identifier(String),
    String(String),
    Number(String),

    Colon,
    Equal,
    LeftParen,
    RightParen,
    Comma,
    Plus,
    Minus,
    Newline,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

pub fn lex(source: &str) -> Result<Vec<Token>, String> {

    let chars: Vec<char> = source.chars().collect();

    let mut tokens = Vec::new();

    let mut i = 0;
    let mut line = 1;
    let mut column = 1;

    while i < chars.len() {

        let ch = chars[i];

        match ch {

           ' ' | '\t' => {
    i += 1;
    column += 1;
}

'\r' => {
    i += 1;
}

            '\n' => {

                tokens.push(Token {
                    kind: TokenKind::Newline,
                    line,
                    column,
                });

                i += 1;
                line += 1;
                column = 1;
            }

            '"' => {

                let start_column = column;

                i += 1;
                column += 1;

                let mut value = String::new();

                while i < chars.len()
                    && chars[i] != '"'
                    && chars[i] != '\n'
                {
                    value.push(chars[i]);

                    i += 1;
                    column += 1;
                }

                if i >= chars.len() || chars[i] != '"' {
                    return Err(format!(
                        "Unterminated string at line {}, column {}",
                        line, start_column
                    ));
                }

                i += 1;
                column += 1;

                tokens.push(Token {
                    kind: TokenKind::String(value),
                    line,
                    column: start_column,
                });
            }

            ':' => {
                tokens.push(Token {
                    kind: TokenKind::Colon,
                    line,
                    column,
                });

                i += 1;
                column += 1;
            }

            '=' => {
                tokens.push(Token {
                    kind: TokenKind::Equal,
                    line,
                    column,
                });

                i += 1;
                column += 1;
            }

            '(' => {
                tokens.push(Token {
                    kind: TokenKind::LeftParen,
                    line,
                    column,
                });

                i += 1;
                column += 1;
            }

            ')' => {
                tokens.push(Token {
                    kind: TokenKind::RightParen,
                    line,
                    column,
                });

                i += 1;
                column += 1;
            }

            ',' => {
                tokens.push(Token {
                    kind: TokenKind::Comma,
                    line,
                    column,
                });

                i += 1;
                column += 1;
            }

            '+' => {
                tokens.push(Token {
                    kind: TokenKind::Plus,
                    line,
                    column,
                });

                i += 1;
                column += 1;
            }

            '-' => {
                tokens.push(Token {
                    kind: TokenKind::Minus,
                    line,
                    column,
                });

                i += 1;
                column += 1;
            }

            c if c.is_ascii_alphabetic() || c == '_' => {

                let start = i;
                let start_column = column;

                while i < chars.len()
                    && (chars[i].is_ascii_alphanumeric()
                        || chars[i] == '_')
                {
                    i += 1;
                    column += 1;
                }

                let word: String = chars[start..i].iter().collect();

                let kind = match word.as_str() {

                    "create" => TokenKind::Create,
                    "intelligence" => TokenKind::Intelligence,
                    "show" => TokenKind::Show,
                    "brain" => TokenKind::Brain,
                    "function" => TokenKind::Function,
                    "return" => TokenKind::Return,
                    "let" => TokenKind::Let,

                    _ => TokenKind::Identifier(word),
                };

                tokens.push(Token {
                    kind,
                    line,
                    column: start_column,
                });
            }

            c if c.is_ascii_digit() => {

                let start = i;
                let start_column = column;

                while i < chars.len()
                    && chars[i].is_ascii_digit()
                {
                    i += 1;
                    column += 1;
                }

                let number: String =
                    chars[start..i].iter().collect();

                tokens.push(Token {
                    kind: TokenKind::Number(number),
                    line,
                    column: start_column,
                });
            }

            _ => {
                return Err(format!(
                    "Unexpected character '{}' at line {}, column {}",
                    ch, line, column
                ));
            }
        }
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        line,
        column,
    });

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::{lex, TokenKind};

    fn kinds(source: &str) -> Vec<TokenKind> {
        let tokens = lex(source).expect("lexer should succeed");
        let mut result = Vec::new();
        for token in tokens {
            result.push(token.kind);
        }
        result
    }

    #[test]
    fn lexes_plus_and_minus() {
        assert_eq!(
            kinds("1 + 2 - 3"),
            vec![
                TokenKind::Number("1".to_string()),
                TokenKind::Plus,
                TokenKind::Number("2".to_string()),
                TokenKind::Minus,
                TokenKind::Number("3".to_string()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn lexes_operators_without_spaces() {
        assert_eq!(
            kinds("10+20"),
            vec![
                TokenKind::Number("10".to_string()),
                TokenKind::Plus,
                TokenKind::Number("20".to_string()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn multiplication_is_not_supported_yet() {
        assert_eq!(
            lex("show 2 * 3"),
            Err("Unexpected character '*' at line 1, column 8".to_string())
        );
    }
}