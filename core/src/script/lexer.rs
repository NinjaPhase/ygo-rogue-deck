//! Tokens of a `.ygo` file. Whitespace and newlines only separate tokens
//! (rule `structure-over-prose`); `//` and `/* */` are comments.

use super::Error;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    /// `$user`, `$opp`, `$target`, ... (without the `$`).
    Var(String),
    Int(i64),
    Str(String),
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    LParen,
    RParen,
    Colon,
    Semi,
    Comma,
    Dot,
    Amp,
    Pipe,
    Bang,
    /// `*` and `/`: numbers multiplied, divided (Time Wizard's half).
    Star,
    Slash,
    Plus,
    Minus,
    /// `=`: a named argument's value (`select = true`).
    Assign,
    EqEq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tok: Tok,
    pub line: u32,
    pub col: u32,
}

pub fn lex(file: &str, src: &str) -> Result<Vec<Token>, Error> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let (mut i, mut line, mut col) = (0usize, 1u32, 1u32);
    let err = |line, col, msg: String| Error { file: file.to_string(), line, col, msg };
    while i < chars.len() {
        let c = chars[i];
        let (tl, tc) = (line, col);
        let bump = |n: usize, i: &mut usize, line: &mut u32, col: &mut u32| {
            for _ in 0..n {
                if chars[*i] == '\n' {
                    *line += 1;
                    *col = 1;
                } else {
                    *col += 1;
                }
                *i += 1;
            }
        };
        if c.is_whitespace() {
            bump(1, &mut i, &mut line, &mut col);
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                bump(1, &mut i, &mut line, &mut col);
            }
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            bump(2, &mut i, &mut line, &mut col);
            loop {
                if i + 1 >= chars.len() {
                    return Err(err(tl, tc, "unclosed comment".into()));
                }
                if chars[i] == '*' && chars[i + 1] == '/' {
                    bump(2, &mut i, &mut line, &mut col);
                    break;
                }
                bump(1, &mut i, &mut line, &mut col);
            }
            continue;
        }
        let word = |i: usize| {
            let mut j = i;
            while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '_') {
                j += 1;
            }
            chars[i..j].iter().collect::<String>()
        };
        let (tok, n) = if c.is_ascii_alphabetic() || c == '_' {
            let w = word(i);
            let n = w.len();
            (Tok::Ident(w), n)
        } else if c == '$' {
            let w = word(i + 1);
            if w.is_empty() {
                return Err(err(tl, tc, "expected a name after `$`".into()));
            }
            let n = w.len() + 1;
            (Tok::Var(w), n)
        } else if c == '-'
            && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())
            // After a value it is a minus: `count(...) - 1`.
            && !out.last().is_some_and(|t: &Token| matches!(t.tok, Tok::Int(_) | Tok::Ident(_) | Tok::Var(_) | Tok::RParen | Tok::RBracket))
        {
            // A negative number: `-200` (Umi's Machines and Pyros).
            let w = word(i + 1);
            if !w.bytes().all(|b| b.is_ascii_digit()) {
                return Err(err(tl, tc, format!("bad number `-{w}`")));
            }
            let v = w.parse::<i64>().map_err(|_| err(tl, tc, format!("bad number `-{w}`")))?;
            (Tok::Int(-v), w.len() + 1)
        } else if c.is_ascii_digit() {
            // `30_000_year_white_turtle` is a name; `30000` a number.
            let w = word(i);
            let n = w.len();
            // A card named by digits only ("7"): after `card`, or after
            // `name ==` / `name !=`, it is a name.
            let is_name = match out.as_slice() {
                [.., Token { tok: Tok::Ident(k), .. }] if k == "card" => true,
                [.., Token { tok: Tok::Ident(k), .. }, Token { tok: Tok::EqEq | Tok::Ne, .. }] if k == "name" => true,
                _ => false,
            };
            if is_name {
                (Tok::Ident(w), n)
            } else if w.bytes().all(|b| b.is_ascii_digit()) {
                let v = w.parse::<i64>().map_err(|_| err(tl, tc, format!("bad number `{w}`")))?;
                (Tok::Int(v), n)
            } else {
                (Tok::Ident(w), n)
            }
        } else if c == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            loop {
                match chars.get(j) {
                    None | Some('\n') => return Err(err(tl, tc, "unclosed string".into())),
                    Some('"') => break,
                    Some('\\') => {
                        match chars.get(j + 1) {
                            Some('n') => s.push('\n'),
                            Some(&e @ ('"' | '\\')) => s.push(e),
                            _ => return Err(err(tl, tc, "bad escape in string".into())),
                        }
                        j += 2;
                    }
                    Some(&ch) => {
                        s.push(ch);
                        j += 1;
                    }
                }
            }
            (Tok::Str(s), j + 1 - i)
        } else {
            let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
            match two.as_str() {
                "==" => (Tok::EqEq, 2),
                "!=" => (Tok::Ne, 2),
                "<=" => (Tok::Le, 2),
                ">=" => (Tok::Ge, 2),
                _ => (
                    match c {
                        '{' => Tok::LBrace,
                        '}' => Tok::RBrace,
                        '[' => Tok::LBracket,
                        ']' => Tok::RBracket,
                        '(' => Tok::LParen,
                        ')' => Tok::RParen,
                        ':' => Tok::Colon,
                        ';' => Tok::Semi,
                        ',' => Tok::Comma,
                        '.' => Tok::Dot,
                        '&' => Tok::Amp,
                        '|' => Tok::Pipe,
                        '!' => Tok::Bang,
                        '*' => Tok::Star,
                        '+' => Tok::Plus,
                        '-' => Tok::Minus,
                        '/' => Tok::Slash,
                        '<' => Tok::Lt,
                        '>' => Tok::Gt,
                        '=' => Tok::Assign,
                        _ => return Err(err(tl, tc, format!("unexpected character `{c}`"))),
                    },
                    1,
                ),
            }
        };
        bump(n, &mut i, &mut line, &mut col);
        out.push(Token { tok, line: tl, col: tc });
    }
    out.push(Token { tok: Tok::Eof, line, col });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_and_tokens() {
        let t = lex("t.ygo", "card x {\n  // hi\n  $user.hand | 12 >= \"a\\\"b\";\n}").unwrap();
        let toks: Vec<&Tok> = t.iter().map(|t| &t.tok).collect();
        assert_eq!(toks[3], &Tok::Var("user".into()));
        assert_eq!((t[3].line, t[3].col), (3, 3));
        assert!(toks.contains(&&Tok::Ge));
        assert!(toks.contains(&&Tok::Str("a\"b".into())));
    }

    #[test]
    fn errors_name_the_place() {
        let e = lex("t.ygo", "card x {\n  @\n}").unwrap_err();
        assert_eq!((e.line, e.col), (2, 3));
    }
}
