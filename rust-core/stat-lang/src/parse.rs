//! Lexer and parsers of the three script dialects. Each front end turns a
//! script into the shared [`Stmt`] intermediate representation; the subsets
//! are documented in `docs/literature/script-run.md`.

use crate::expr::{AggKind, BinOp, Expr, FnKind};

/// The script language of a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    /// Stata `.do` scripts.
    Stata,
    /// SPSS `.sps` scripts.
    Spss,
    /// EViews `.prg` programs.
    Eviews,
}

/// A human-readable error with a one-based line number.
#[derive(Debug, Clone, PartialEq)]
pub struct LangError {
    /// The line in the script where the problem is.
    pub line: usize,
    /// The message in Bahasa Indonesia.
    pub message_id: String,
    /// The message in English.
    pub message_en: String,
}

impl LangError {
    /// A new error at `line`.
    #[must_use]
    pub fn new(line: usize, message_id: impl Into<String>, message_en: impl Into<String>) -> Self {
        Self {
            line,
            message_id: message_id.into(),
            message_en: message_en.into(),
        }
    }
}

impl std::fmt::Display for LangError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message_en)
    }
}

impl std::error::Error for LangError {}

/// Whether an assignment creates, replaces, or requires a variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignMode {
    /// Stata `generate`: the variable must not exist yet.
    CreateOnly,
    /// Stata `replace`: the variable must exist.
    MustExist,
    /// SPSS `COMPUTE`/`IF` and EViews `series`: create or replace.
    CreateOrReplace,
}

/// One statement of the intermediate representation.
#[derive(Debug, Clone)]
pub enum Stmt {
    /// `generate`, `replace`, `COMPUTE`, `series`: compute values into a variable.
    Assign {
        /// The target variable.
        var: String,
        /// The values to compute.
        expr: Expr,
        /// Rows to touch, or all rows when `None`.
        cond: Option<Expr>,
        /// Creation rule of the target.
        mode: AssignMode,
    },
    /// EViews `scalar name = ...`.
    ScalarAssign {
        /// The scalar name.
        name: String,
        /// The scalar expression.
        expr: Expr,
    },
    /// Stata `drop varlist` (patterns may end with `*`).
    DropVars {
        /// Variable patterns to remove.
        vars: Vec<String>,
    },
    /// Stata `keep varlist` (patterns may end with `*`).
    KeepVars {
        /// Variable patterns to retain, in this order.
        vars: Vec<String>,
    },
    /// Stata `keep if cond` / SPSS `SELECT IF`: retain rows where `cond` holds.
    KeepIf {
        /// The retention condition.
        cond: Expr,
    },
    /// Stata `drop if cond`: remove rows where `cond` holds.
    DropIf {
        /// The removal condition.
        cond: Expr,
    },
    /// `sort` (Stata, EViews) / `SORT CASES BY` (SPSS), ascending.
    Sort {
        /// Sort variables, major first.
        vars: Vec<String>,
    },
    /// EViews `smpl a b` or `smpl @all`.
    Sample {
        /// First row of the sample, one-based.
        start: usize,
        /// Last row of the sample, one-based; `None` means through the last row.
        end: Option<usize>,
    },
    /// Stata `summarize`, SPSS `DESCRIPTIVES`/`FREQUENCIES`.
    Summarize {
        /// Variables to summarize; empty means all variables.
        vars: Vec<String>,
        /// Rows to use, or all rows when `None`.
        cond: Option<Expr>,
    },
    /// Stata `regress`, SPSS `REGRESSION`, EViews `equation ....ls`.
    Regress {
        /// The dependent variable.
        y: String,
        /// The regressors, without the constant.
        xs: Vec<String>,
        /// Whether a constant is included.
        constant: bool,
        /// Rows to use, or all rows when `None`.
        cond: Option<Expr>,
    },
    /// Stata `ttest y, by(g)`, SPSS `T-TEST`.
    TTest {
        /// The measured variable.
        y: String,
        /// The two-group variable.
        by: String,
        /// Rows to use, or all rows when `None`.
        cond: Option<Expr>,
    },
    /// Stata `correlate`.
    Correlate {
        /// Variables of the correlation matrix.
        vars: Vec<String>,
        /// Rows to use, or all rows when `None`.
        cond: Option<Expr>,
    },
    /// A file or housekeeping command with no effect here (`use`, `GET FILE`, `wfopen`, ...):
    /// the working data are supplied with the request.
    Noop,
    /// EViews `stop`: end the program.
    Stop,
}

/// A statement with the line it starts on.
#[derive(Debug, Clone)]
pub struct LineStmt {
    /// The one-based line number in the script.
    pub line: usize,
    /// The statement.
    pub stmt: Stmt,
}

/// A parsed script.
#[derive(Debug, Clone)]
pub struct Program {
    /// The statements in order.
    pub stmts: Vec<LineStmt>,
}

/// Parses `source` written in `dialect`.
///
/// # Errors
/// Returns a [`LangError`] at the offending line for anything outside the
/// documented subsets.
pub fn parse_program(source: &str, dialect: Dialect) -> Result<Program, LangError> {
    let toks = lex(source, dialect)?;
    let mut parser = Parser {
        toks,
        pos: 0,
        dialect,
    };
    let mut stmts = Vec::new();
    if dialect == Dialect::Spss {
        parser.parse_spss_program(&mut stmts)?;
    } else {
        parser.parse_line_program(&mut stmts)?;
    }
    Ok(Program { stmts })
}

// ---------------------------------------------------------------------
// Lexer
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Word(String),
    Num(f64),
    Str(String),
    Sym(&'static str),
    Newline,
}

#[derive(Debug, Clone)]
struct Token {
    tok: Tok,
    line: usize,
}

fn lex_error(line: usize, id: String, en: String) -> LangError {
    LangError::new(line, id, en)
}

fn scan_string(chars: &[char], start: usize, quote: char) -> Option<(String, usize, usize)> {
    let mut text = String::new();
    let mut newlines = 0usize;
    let mut j = start + 1;
    while j < chars.len() && chars[j] != quote {
        if chars[j] == '\n' {
            newlines += 1;
        }
        text.push(chars[j]);
        j += 1;
    }
    if j >= chars.len() {
        None
    } else {
        Some((text, j + 1, newlines))
    }
}

fn lex(source: &str, dialect: Dialect) -> Result<Vec<Token>, LangError> {
    let chars: Vec<char> = source.chars().collect();
    let mut toks: Vec<Token> = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;
    let peek = |chars: &[char], j: usize| chars.get(j).copied();
    while i < chars.len() {
        let c = chars[i];
        let line_start = matches!(
            toks.last(),
            None | Some(Token {
                tok: Tok::Newline,
                ..
            })
        );
        let stmt_start = matches!(
            toks.last(),
            None | Some(Token {
                tok: Tok::Sym("."),
                ..
            })
        );
        match c {
            '\n' => {
                toks.push(Token {
                    tok: Tok::Newline,
                    line,
                });
                line += 1;
                i += 1;
            }
            ' ' | '\t' | '\r' => {
                i += 1;
            }
            '/' if peek(&chars, i + 1) == Some('*') => {
                // Block comment in every dialect.
                let mut j = i + 2;
                while j < chars.len() && !(chars[j] == '*' && peek(&chars, j + 1) == Some('/')) {
                    if chars[j] == '\n' {
                        line += 1;
                    }
                    j += 1;
                }
                i = if j < chars.len() { j + 2 } else { j };
            }
            '/' if dialect == Dialect::Stata && peek(&chars, i + 1) == Some('/') => {
                if peek(&chars, i + 2) == Some('/') {
                    // Line continuation: swallow through the end of the line,
                    // but emit no newline, so the statement continues.
                    i += 3;
                }
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '*' if dialect == Dialect::Spss && stmt_start => {
                // An SPSS comment runs to its terminating period.
                i += 1;
                while i < chars.len() && chars[i] != '.' {
                    if chars[i] == '\n' {
                        line += 1;
                    }
                    i += 1;
                }
                if i < chars.len() {
                    i += 1;
                }
            }
            '*' if dialect == Dialect::Stata && line_start => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '\'' if dialect == Dialect::Eviews => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '"' | '\'' if c == '"' || dialect == Dialect::Spss => {
                let (text, next, newlines) = scan_string(&chars, i, c).ok_or_else(|| {
                    lex_error(
                        line,
                        "String yang tidak ditutup.".to_string(),
                        "Unterminated string.".to_string(),
                    )
                })?;
                toks.push(Token {
                    tok: Tok::Str(text),
                    line,
                });
                line += newlines;
                i = next;
            }
            '.' if dialect == Dialect::Stata
                && !peek(&chars, i + 1).is_some_and(|d| d.is_ascii_digit()) =>
            {
                toks.push(Token {
                    tok: Tok::Num(f64::NAN),
                    line,
                });
                i += 1;
            }
            '.' | '0'..='9'
                if c.is_ascii_digit()
                    || (c == '.' && peek(&chars, i + 1).is_some_and(|d| d.is_ascii_digit())) =>
            {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                if peek(&chars, i) == Some('.')
                    && peek(&chars, i + 1).is_some_and(|d| d.is_ascii_digit())
                {
                    i += 1;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                let e = peek(&chars, i);
                if e == Some('e') || e == Some('E') {
                    let after = peek(&chars, i + 1);
                    let signed = after == Some('+') || after == Some('-');
                    let digit_at = if signed { i + 2 } else { i + 1 };
                    if peek(&chars, digit_at).is_some_and(|d| d.is_ascii_digit()) {
                        i = digit_at;
                        while i < chars.len() && chars[i].is_ascii_digit() {
                            i += 1;
                        }
                    }
                }
                let text: String = chars[start..i].iter().collect();
                let value: f64 = text.parse().map_err(|_| {
                    lex_error(
                        line,
                        format!("Angka `{text}` tidak valid."),
                        format!("Invalid number `{text}`."),
                    )
                })?;
                toks.push(Token {
                    tok: Tok::Num(value),
                    line,
                });
            }
            _ if c.is_ascii_alphabetic() || c == '_' => {
                // `T-TEST` is a single SPSS command name.
                let is_ttest = dialect == Dialect::Spss
                    && chars[i..]
                        .iter()
                        .take(6)
                        .collect::<String>()
                        .eq_ignore_ascii_case("T-TEST")
                    && !chars
                        .get(i + 6)
                        .is_some_and(|d| d.is_ascii_alphanumeric() || *d == '_' || *d == '-');
                let mut word = String::new();
                if is_ttest {
                    word.push_str("T-TEST");
                    i += 6;
                }
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    word.push(chars[i]);
                    i += 1;
                }
                if dialect == Dialect::Eviews {
                    // `eq1.ls` is one word in EViews.
                    while peek(&chars, i) == Some('.')
                        && peek(&chars, i + 1).is_some_and(|d| d.is_ascii_alphabetic() || d == '_')
                    {
                        word.push('.');
                        i += 1;
                        while i < chars.len()
                            && (chars[i].is_ascii_alphanumeric() || chars[i] == '_')
                        {
                            word.push(chars[i]);
                            i += 1;
                        }
                    }
                }
                toks.push(Token {
                    tok: Tok::Word(word),
                    line,
                });
            }
            _ => {
                let (sym, adv): (&'static str, usize) = match (c, peek(&chars, i + 1)) {
                    ('+', _) => ("+", 1),
                    ('-', _) => ("-", 1),
                    ('*', _) => ("*", 1),
                    ('/', _) => ("/", 1),
                    ('^', _) => ("^", 1),
                    ('(', _) => ("(", 1),
                    (')', _) => (")", 1),
                    (',', _) => (",", 1),
                    ('@', _) => ("@", 1),
                    (';', _) => (";", 1),
                    ('.', _) => (".", 1),
                    ('=', Some('=')) => ("==", 2),
                    ('=', _) => ("=", 1),
                    ('!', Some('=')) => ("!=", 2),
                    ('!', _) => ("!", 1),
                    ('<', Some('=')) => ("<=", 2),
                    ('<', Some('>')) => ("<>", 2),
                    ('<', _) => ("<", 1),
                    ('>', Some('=')) => (">=", 2),
                    ('>', _) => (">", 1),
                    ('&', Some('&')) => ("&", 2),
                    ('&', _) => ("&", 1),
                    ('|', Some('|')) => ("|", 2),
                    ('|', _) => ("|", 1),
                    _ => {
                        return Err(lex_error(
                            line,
                            format!("Karakter `{c}` tidak dikenal."),
                            format!("Unexpected character `{c}`."),
                        ));
                    }
                };
                toks.push(Token {
                    tok: Tok::Sym(sym),
                    line,
                });
                i += adv;
            }
        }
    }
    Ok(toks)
}

// ---------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------

struct Parser {
    toks: Vec<Token>,
    pos: usize,
    dialect: Dialect,
}

type ParseResult<T> = Result<T, LangError>;

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos).map(|t| &t.tok)
    }

    fn peek_token(&self) -> Option<&Token> {
        self.toks.get(self.pos)
    }

    fn bump(&mut self) -> Option<Token> {
        let tok = self.toks.get(self.pos).cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn line_here(&self) -> usize {
        self.peek_token()
            .map_or_else(|| self.toks.last().map_or(1, |t| t.line), |t| t.line)
    }

    fn fail<T>(&self, line: usize, id: String, en: String) -> ParseResult<T> {
        Err(LangError::new(line, id, en))
    }

    fn err_expected<T>(&self, what_id: &str, what_en: &str) -> ParseResult<T> {
        let line = self.line_here();
        self.fail(
            line,
            format!("Diharapkan {what_id}."),
            format!("Expected {what_en}."),
        )
    }

    fn peek_sym(&self, sym: &str) -> bool {
        matches!(self.peek(), Some(Tok::Sym(s)) if *s == sym)
    }

    fn eat_sym(&mut self, sym: &str) -> bool {
        if self.peek_sym(sym) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect_sym(&mut self, sym: &str) -> ParseResult<()> {
        if self.eat_sym(sym) {
            Ok(())
        } else {
            self.err_expected(&format!("`{sym}`"), &format!("`{sym}`"))
        }
    }

    /// The next word, lowercased when the dialect folds case in commands.
    fn peek_word(&self) -> Option<String> {
        match self.peek() {
            Some(Tok::Word(w)) => Some(match self.dialect {
                Dialect::Stata | Dialect::Eviews => w.to_ascii_lowercase(),
                Dialect::Spss => w.to_ascii_uppercase(),
            }),
            _ => None,
        }
    }

    fn eat_word(&mut self, word: &str) -> bool {
        if self.peek_word().is_some_and(|w| w == word) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect_word(&mut self, word: &str) -> ParseResult<()> {
        if self.eat_word(word) {
            Ok(())
        } else {
            self.err_expected(word, word)
        }
    }

    /// Normalizes a variable name for the dialect: Stata names are
    /// case-sensitive, SPSS and EViews names are folded to lowercase.
    fn norm(&self, word: &str) -> String {
        match self.dialect {
            Dialect::Stata => word.to_string(),
            Dialect::Spss | Dialect::Eviews => word.to_ascii_lowercase(),
        }
    }

    fn expect_name(&mut self) -> ParseResult<String> {
        match self.bump() {
            Some(Token {
                tok: Tok::Word(w), ..
            }) => Ok(self.norm(&w)),
            _ => self.err_expected("nama variabel", "a variable name"),
        }
    }

    fn expect_num(&mut self) -> ParseResult<f64> {
        match self.bump() {
            Some(Token {
                tok: Tok::Num(v), ..
            }) => Ok(v),
            _ => self.err_expected("bilangan", "a number"),
        }
    }

    fn expect_int(&mut self) -> ParseResult<usize> {
        match self.bump() {
            Some(Token {
                tok: Tok::Num(v), ..
            }) if v.fract() == 0.0 && (1.0..=1_000_000_000.0).contains(&v) =>
            {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                Ok(v as usize)
            }
            _ => self.err_expected("bilangan bulat positif", "a positive whole number"),
        }
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek(), Some(Tok::Newline) | Some(Tok::Sym(";"))) {
            self.pos += 1;
        }
    }

    fn expect_line_end(&mut self) -> ParseResult<()> {
        match self.peek() {
            None => Ok(()),
            Some(Tok::Newline) | Some(Tok::Sym(";")) => {
                self.pos += 1;
                Ok(())
            }
            Some(_) => {
                let line = self.line_here();
                self.fail(
                    line,
                    "Token setelah perintah tidak dikenal.".to_string(),
                    "Unexpected token after the command.".to_string(),
                )
            }
        }
    }

    fn skip_line(&mut self) {
        while matches!(self.peek(), Some(tok) if *tok != Tok::Newline) {
            self.pos += 1;
        }
    }

    fn unknown_command<T>(&self, line: usize, name: &str) -> ParseResult<T> {
        self.fail(
            line,
            format!("Perintah `{name}` berada di luar subset yang didukung."),
            format!("The command `{name}` is outside the supported subset."),
        )
    }

    fn unsupported<T>(&self, line: usize, what_id: &str, what_en: &str) -> ParseResult<T> {
        self.fail(
            line,
            format!("{what_id} berada di luar subset yang didukung."),
            format!("{what_en} is outside the supported subset."),
        )
    }

    // -- whole programs ------------------------------------------------

    fn parse_line_program(&mut self, stmts: &mut Vec<LineStmt>) -> ParseResult<()> {
        loop {
            self.skip_newlines();
            let Some(token) = self.peek_token().cloned() else {
                break;
            };
            let Tok::Word(_) = token.tok else {
                return self.fail(
                    token.line,
                    "Perintah harus dimulai dengan nama perintah.".to_string(),
                    "A command must start with a command name.".to_string(),
                );
            };
            let stmt = match self.dialect {
                Dialect::Stata => self.parse_stata_statement(token.line)?,
                Dialect::Eviews => self.parse_eviews_statement(token.line)?,
                Dialect::Spss => unreachable!("handled by parse_spss_program"),
            };
            self.expect_line_end()?;
            stmts.push(LineStmt {
                line: token.line,
                stmt,
            });
        }
        Ok(())
    }

    fn parse_spss_program(&mut self, stmts: &mut Vec<LineStmt>) -> ParseResult<()> {
        loop {
            self.skip_newlines();
            let Some(token) = self.peek_token().cloned() else {
                break;
            };
            if token.tok == Tok::Sym(".") {
                self.pos += 1;
                continue;
            }
            if token.tok == Tok::Sym("*") {
                // A comment runs to the statement-terminating period.
                self.pos += 1;
                while !self.peek_sym(".") && self.peek().is_some() {
                    self.pos += 1;
                }
                self.expect_sym(".")?;
                continue;
            }
            let Tok::Word(_) = token.tok else {
                return self.fail(
                    token.line,
                    "Perintah harus dimulai dengan nama perintah.".to_string(),
                    "A command must start with a command name.".to_string(),
                );
            };
            let stmt = self.parse_spss_statement(token.line)?;
            self.expect_sym(".")?;
            stmts.push(LineStmt {
                line: token.line,
                stmt,
            });
        }
        Ok(())
    }

    // -- Stata ----------------------------------------------------------

    fn opt_if(&mut self) -> ParseResult<Option<Expr>> {
        if self.eat_word("if") {
            Ok(Some(self.parse_expr()?))
        } else {
            Ok(None)
        }
    }

    fn no_comma_options(&mut self, line: usize) -> ParseResult<()> {
        if self.eat_sym(",") && !matches!(self.peek(), None | Some(Tok::Newline)) {
            return self.unsupported(
                line,
                "Opsi perintah setelah koma",
                "Command options after a comma",
            );
        }
        Ok(())
    }

    fn stata_varlist(&mut self, stop_at_if: bool) -> ParseResult<Vec<String>> {
        let mut vars = Vec::new();
        while let Some(Token {
            tok: Tok::Word(w), ..
        }) = self.peek_token().cloned()
        {
            if stop_at_if && w.eq_ignore_ascii_case("if") {
                break;
            }
            self.pos += 1;
            let mut pattern = self.norm(&w);
            if self.eat_sym("*") {
                pattern.push('*');
            }
            vars.push(pattern);
        }
        Ok(vars)
    }

    fn parse_stata_statement(&mut self, line: usize) -> ParseResult<Stmt> {
        // `quietly` only suppresses output; the estimates are still reported.
        if (self.eat_word("quietly") || self.eat_word("qui")) && self.peek().is_none() {
            return self.err_expected("perintah setelah `quietly`", "a command after `quietly`");
        }
        let Some(cmd) = self.peek_word() else {
            return self.err_expected("nama perintah", "a command name");
        };
        match cmd.as_str() {
            "use" | "sysuse" | "set" | "version" | "clear" => {
                self.skip_line();
                Ok(Stmt::Noop)
            }
            "generate" | "gen" | "replace" => {
                self.pos += 1;
                let mode = if cmd == "replace" {
                    AssignMode::MustExist
                } else {
                    AssignMode::CreateOnly
                };
                let var = self.expect_name()?;
                self.expect_sym("=")?;
                let expr = self.parse_expr()?;
                let cond = self.opt_if()?;
                Ok(Stmt::Assign {
                    var,
                    expr,
                    cond,
                    mode,
                })
            }
            "drop" | "keep" => {
                self.pos += 1;
                if self.eat_word("if") {
                    let cond = self.parse_expr()?;
                    Ok(if cmd == "drop" {
                        Stmt::DropIf { cond }
                    } else {
                        Stmt::KeepIf { cond }
                    })
                } else {
                    let vars = self.stata_varlist(false)?;
                    if vars.is_empty() {
                        return self.err_expected("daftar variabel", "a variable list");
                    }
                    Ok(if cmd == "drop" {
                        Stmt::DropVars { vars }
                    } else {
                        Stmt::KeepVars { vars }
                    })
                }
            }
            "sort" => {
                self.pos += 1;
                let vars = self.stata_varlist(false)?;
                if vars.is_empty() {
                    return self.err_expected("daftar variabel", "a variable list");
                }
                Ok(Stmt::Sort { vars })
            }
            "summarize" | "sum" => {
                self.pos += 1;
                let vars = self.stata_varlist(true)?;
                let cond = self.opt_if()?;
                self.no_comma_options(line)?;
                Ok(Stmt::Summarize { vars, cond })
            }
            "regress" | "reg" => {
                self.pos += 1;
                let y = self.expect_name()?;
                let xs = self.stata_varlist(true)?;
                if xs.iter().any(|x| x.ends_with('*')) {
                    return self.unsupported(
                        line,
                        "Pola nama variabel pada `regress`",
                        "Variable name patterns in `regress`",
                    );
                }
                let cond = self.opt_if()?;
                self.no_comma_options(line)?;
                Ok(Stmt::Regress {
                    y,
                    xs,
                    constant: true,
                    cond,
                })
            }
            "ttest" => {
                self.pos += 1;
                let y = self.expect_name()?;
                if matches!(self.peek(), Some(Tok::Sym("=="))) {
                    return self.unsupported(
                        line,
                        "Bentuk satu sampel `ttest`",
                        "The one-sample form of `ttest`",
                    );
                }
                let cond = self.opt_if()?;
                self.expect_sym(",")?;
                self.expect_word("by")?;
                self.expect_sym("(")?;
                let by = self.expect_name()?;
                self.expect_sym(")")?;
                Ok(Stmt::TTest { y, by, cond })
            }
            "correlate" | "corr" => {
                self.pos += 1;
                let vars = self.stata_varlist(true)?;
                if vars.len() < 2 {
                    return self.fail(
                        line,
                        "`correlate` membutuhkan sedikitnya dua variabel.".to_string(),
                        "`correlate` needs at least two variables.".to_string(),
                    );
                }
                let cond = self.opt_if()?;
                self.no_comma_options(line)?;
                Ok(Stmt::Correlate { vars, cond })
            }
            "display" => self.unsupported(line, "`display`", "`display`"),
            other => self.unknown_command(line, other),
        }
    }

    // -- SPSS -----------------------------------------------------------

    fn spss_varlist(&mut self) -> Vec<String> {
        let mut vars = Vec::new();
        while let Some(Token {
            tok: Tok::Word(w), ..
        }) = self.peek_token().cloned()
        {
            self.pos += 1;
            vars.push(self.norm(&w));
            if self.eat_sym("*")
                && let Some(last) = vars.last_mut()
            {
                last.push('*');
            }
        }
        vars
    }

    fn spss_skip_subcommand(&mut self) {
        while !self.peek_sym("/") && !self.peek_sym(".") && self.peek().is_some() {
            self.pos += 1;
        }
    }

    fn parse_spss_statement(&mut self, line: usize) -> ParseResult<Stmt> {
        let Some(cmd) = self.peek_word() else {
            return self.err_expected("nama perintah", "a command name");
        };
        self.pos += 1;
        match cmd.as_str() {
            "GET" => {
                self.expect_word("FILE")?;
                self.expect_sym("=")?;
                match self.bump() {
                    Some(Token {
                        tok: Tok::Str(_), ..
                    }) => Ok(Stmt::Noop),
                    _ => self.err_expected("nama berkas", "a file name"),
                }
            }
            "EXECUTE" => Ok(Stmt::Noop),
            "COMPUTE" => {
                let var = self.expect_name()?;
                self.expect_sym("=")?;
                let expr = self.parse_expr()?;
                Ok(Stmt::Assign {
                    var,
                    expr,
                    cond: None,
                    mode: AssignMode::CreateOrReplace,
                })
            }
            "IF" => {
                let cond = if self.eat_sym("(") {
                    let cond = self.parse_expr()?;
                    self.expect_sym(")")?;
                    cond
                } else {
                    self.parse_expr()?
                };
                let var = self.expect_name()?;
                self.expect_sym("=")?;
                let expr = self.parse_expr()?;
                Ok(Stmt::Assign {
                    var,
                    expr,
                    cond: Some(cond),
                    mode: AssignMode::CreateOrReplace,
                })
            }
            "SELECT" => {
                self.expect_word("IF")?;
                let cond = if self.eat_sym("(") {
                    let cond = self.parse_expr()?;
                    self.expect_sym(")")?;
                    cond
                } else {
                    self.parse_expr()?
                };
                Ok(Stmt::KeepIf { cond })
            }
            "SORT" => {
                self.expect_word("CASES")?;
                self.expect_word("BY")?;
                let vars = self.spss_varlist();
                if vars.is_empty() {
                    return self.err_expected("daftar variabel", "a variable list");
                }
                Ok(Stmt::Sort { vars })
            }
            "DESCRIPTIVES" => {
                self.expect_word("VARIABLES")?;
                self.expect_sym("=")?;
                let vars = self.spss_varlist();
                if vars.is_empty() {
                    return self.err_expected("daftar variabel", "a variable list");
                }
                while self.eat_sym("/") {
                    let Some(sub) = self.peek_word() else {
                        return self.err_expected("subperintah", "a subcommand");
                    };
                    self.pos += 1;
                    match sub.as_str() {
                        "STATISTICS" => {
                            self.expect_sym("=")?;
                            while let Some(word) = self.peek_word() {
                                self.pos += 1;
                                if !matches!(word.as_str(), "MEAN" | "STDDEV" | "MIN" | "MAX") {
                                    return self.unsupported(
                                        line,
                                        &format!("Statistik `{word}` pada `DESCRIPTIVES`"),
                                        &format!("The `{word}` statistic of `DESCRIPTIVES`"),
                                    );
                                }
                            }
                        }
                        "MISSING" => {
                            self.expect_sym("=")?;
                            self.spss_skip_subcommand();
                        }
                        other => return self.unknown_command(line, other),
                    }
                }
                Ok(Stmt::Summarize { vars, cond: None })
            }
            "FREQUENCIES" => {
                self.expect_word("VARIABLES")?;
                self.expect_sym("=")?;
                let vars = self.spss_varlist();
                if vars.is_empty() {
                    return self.err_expected("daftar variabel", "a variable list");
                }
                self.spss_skip_subcommand();
                while self.eat_sym("/") {
                    self.spss_skip_subcommand();
                }
                Ok(Stmt::Summarize { vars, cond: None })
            }
            "REGRESSION" => self.parse_spss_regression(line),
            "T-TEST" => self.parse_spss_ttest(line),
            "TEMPORARY" => self.unsupported(line, "`TEMPORARY`", "`TEMPORARY`"),
            other => self.unknown_command(line, other),
        }
    }

    fn parse_spss_regression(&mut self, line: usize) -> ParseResult<Stmt> {
        let mut y: Option<String> = None;
        let mut xs: Vec<String> = Vec::new();
        let mut constant = true;
        while self.eat_sym("/") {
            let Some(sub) = self.peek_word() else {
                return self.err_expected("subperintah", "a subcommand");
            };
            self.pos += 1;
            match sub.as_str() {
                "DEPENDENT" => {
                    let _ = self.eat_sym("=");
                    y = Some(self.expect_name()?);
                }
                "INTERCEPT" => {
                    let _ = self.eat_sym("=");
                    if self.eat_word("INCLUDE") {
                        constant = true;
                    } else if self.eat_word("EXCLUDE") {
                        constant = false;
                    } else {
                        return self
                            .err_expected("`INCLUDE` atau `EXCLUDE`", "`INCLUDE` or `EXCLUDE`");
                    }
                }
                "METHOD" => {
                    self.expect_sym("=")?;
                    if !self.eat_word("ENTER") {
                        return self.unsupported(
                            line,
                            "Metode selain `ENTER` pada `REGRESSION`",
                            "Methods other than `ENTER` in `REGRESSION`",
                        );
                    }
                    xs = self.spss_varlist();
                }
                "MISSING" | "STATISTICS" | "CRITERIA" => {
                    self.spss_skip_subcommand();
                }
                other => return self.unknown_command(line, other),
            }
        }
        let Some(y) = y else {
            return self.fail(
                line,
                "`REGRESSION` membutuhkan `/DEPENDENT`.".to_string(),
                "`REGRESSION` needs `/DEPENDENT`.".to_string(),
            );
        };
        if xs.is_empty() && !constant {
            return self.fail(
                line,
                "`REGRESSION` membutuhkan prediktor atau intersep.".to_string(),
                "`REGRESSION` needs a predictor or an intercept.".to_string(),
            );
        }
        Ok(Stmt::Regress {
            y,
            xs,
            constant,
            cond: None,
        })
    }

    fn parse_spss_ttest(&mut self, line: usize) -> ParseResult<Stmt> {
        let mut by: Option<String> = None;
        let mut y: Option<String> = None;
        // In SPSS syntax the `GROUPS` specification comes first, without
        // a slash: `T-TEST GROUPS=g(0 1) /VARIABLES=y`.
        if self.eat_word("GROUPS") {
            self.expect_sym("=")?;
            by = Some(self.expect_name()?);
            self.expect_sym("(")?;
            let _ = self.expect_num()?;
            let _ = self.expect_num()?;
            self.expect_sym(")")?;
        }
        while self.eat_sym("/") {
            let Some(sub) = self.peek_word() else {
                return self.err_expected("subperintah", "a subcommand");
            };
            self.pos += 1;
            match sub.as_str() {
                "GROUPS" => {
                    self.expect_sym("=")?;
                    by = Some(self.expect_name()?);
                    self.expect_sym("(")?;
                    // The two group values are parsed but not needed: the
                    // engine takes the two observed groups, as documented.
                    let _ = self.expect_num()?;
                    let _ = self.expect_num()?;
                    self.expect_sym(")")?;
                }
                "VARIABLES" => {
                    self.expect_sym("=")?;
                    y = Some(self.expect_name()?);
                }
                "MISSING" | "CRITERIA" => {
                    self.spss_skip_subcommand();
                }
                other => return self.unknown_command(line, other),
            }
        }
        match (y, by) {
            (Some(y), Some(by)) => Ok(Stmt::TTest { y, by, cond: None }),
            _ => self.fail(
                line,
                "`T-TEST` membutuhkan `/GROUPS` dan `/VARIABLES`.".to_string(),
                "`T-TEST` needs `/GROUPS` and `/VARIABLES`.".to_string(),
            ),
        }
    }

    // -- EViews -----------------------------------------------------------

    fn parse_eviews_statement(&mut self, line: usize) -> ParseResult<Stmt> {
        let Some(raw) = (match self.peek() {
            Some(Tok::Word(w)) => Some(w.clone()),
            _ => None,
        }) else {
            return self.err_expected("nama perintah", "a command name");
        };
        let cmd = raw.to_ascii_lowercase();
        self.pos += 1;
        let (head, _rest) = match cmd.split_once('.') {
            Some((h, r)) => (h.to_string(), Some(r.to_string())),
            None => (cmd.clone(), None),
        };
        match head.as_str() {
            "wfopen" | "workfile" | "fetch" | "import" | "read" => {
                self.skip_line();
                Ok(Stmt::Noop)
            }
            "series" | "genr" => {
                let var = self.expect_name()?;
                self.expect_sym("=")?;
                let expr = self.parse_expr()?;
                Ok(Stmt::Assign {
                    var,
                    expr,
                    cond: None,
                    mode: AssignMode::CreateOrReplace,
                })
            }
            "scalar" => {
                let name = self.expect_name()?;
                self.expect_sym("=")?;
                let expr = self.parse_expr()?;
                Ok(Stmt::ScalarAssign { name, expr })
            }
            "equation" => {
                // `equation eq1.ls y c x`: the method follows the object name.
                let Some(Token {
                    tok: Tok::Word(object),
                    ..
                }) = self.bump()
                else {
                    return self.err_expected("nama persamaan", "an equation name");
                };
                let Some((_, method)) = object.split_once('.') else {
                    return self.fail(
                        line,
                        "Persamaan membutuhkan metode, misalnya `eq1.ls`.".to_string(),
                        "An equation needs a method, for example `eq1.ls`.".to_string(),
                    );
                };
                if !method.eq_ignore_ascii_case("ls") {
                    return self.unsupported(
                        line,
                        &format!("Metode persamaan `{method}`"),
                        &format!("The equation method `{method}`"),
                    );
                }
                if self.eat_sym("(") {
                    return self.unsupported(
                        line,
                        "Opsi persamaan dalam kurung",
                        "Parenthesised equation options",
                    );
                }
                let y = self.expect_name()?;
                let mut xs = self.stata_varlist(false)?;
                let constant = xs.iter().any(|x| x == "c");
                xs.retain(|x| x != "c");
                if xs.is_empty() && !constant {
                    return self.fail(
                        line,
                        "Persamaan membutuhkan regresor atau konstanta `c`.".to_string(),
                        "An equation needs a regressor or the constant `c`.".to_string(),
                    );
                }
                Ok(Stmt::Regress {
                    y,
                    xs,
                    constant,
                    cond: None,
                })
            }
            "smpl" => {
                if self.eat_sym("@") {
                    let Some(what) = self.peek_word() else {
                        return self.err_expected("kata setelah `@`", "a word after `@`");
                    };
                    self.pos += 1;
                    if what == "all" {
                        return Ok(Stmt::Sample {
                            start: 1,
                            end: None,
                        });
                    }
                    return self.fail(
                        line,
                        format!("Bentuk sampel `smpl @{what}` berada di luar subset."),
                        format!("The sample form `smpl @{what}` is outside the supported subset."),
                    );
                }
                let start = self.expect_int()?;
                let end = self.expect_int()?;
                if end < start {
                    return self.fail(
                        line,
                        "Akhir sampel berada sebelum awalnya.".to_string(),
                        "The end of the sample is before its start.".to_string(),
                    );
                }
                Ok(Stmt::Sample {
                    start,
                    end: Some(end),
                })
            }
            "sort" => {
                let vars = self.stata_varlist(false)?;
                if vars.is_empty() {
                    return self.err_expected("nama seri", "a series name");
                }
                Ok(Stmt::Sort { vars })
            }
            "stop" => Ok(Stmt::Stop),
            "freeze" | "show" | "print" | "save" | "wfcreate" => self.unsupported(
                line,
                &format!("Perintah `{head}`"),
                &format!("The `{head}` command"),
            ),
            other => self.unknown_command(line, other),
        }
    }

    // -- expressions --------------------------------------------------------

    fn parse_expr(&mut self) -> ParseResult<Expr> {
        self.parse_bp(0)
    }

    fn parse_bp(&mut self, min_bp: u8) -> ParseResult<Expr> {
        let mut lhs = self.parse_unary()?;
        while let Some((op, l_bp, r_bp)) = self.infix_op() {
            if l_bp < min_bp {
                break;
            }
            self.pos += 1;
            let rhs = if op == BinOp::Pow {
                self.parse_bp(l_bp)
            } else {
                self.parse_bp(r_bp)
            }?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn infix_op(&self) -> Option<(BinOp, u8, u8)> {
        let tok = self.peek()?;
        let (op, l_bp, r_bp) = match tok {
            Tok::Sym("|") => (BinOp::Or, 1, 2),
            Tok::Sym("&") => (BinOp::And, 3, 4),
            Tok::Sym("==") => (BinOp::Eq, 5, 6),
            Tok::Sym("=") if self.dialect != Dialect::Stata => (BinOp::Eq, 5, 6),
            Tok::Sym("!=") | Tok::Sym("<>") => (BinOp::Ne, 5, 6),
            Tok::Sym("<") => (BinOp::Lt, 5, 6),
            Tok::Sym("<=") => (BinOp::Le, 5, 6),
            Tok::Sym(">") => (BinOp::Gt, 5, 6),
            Tok::Sym(">=") => (BinOp::Ge, 5, 6),
            Tok::Sym("+") => (BinOp::Add, 7, 8),
            Tok::Sym("-") => (BinOp::Sub, 7, 8),
            Tok::Sym("*") => (BinOp::Mul, 9, 10),
            Tok::Sym("/") => (BinOp::Div, 9, 10),
            Tok::Sym("^") => (BinOp::Pow, 12, 11),
            Tok::Word(w) => {
                let up = w.to_ascii_uppercase();
                let low = w.to_ascii_lowercase();
                let word_op = match self.dialect {
                    Dialect::Spss => match up.as_str() {
                        "AND" => Some((BinOp::And, 3, 4)),
                        "OR" => Some((BinOp::Or, 1, 2)),
                        "EQ" => Some((BinOp::Eq, 5, 6)),
                        "NE" => Some((BinOp::Ne, 5, 6)),
                        "LT" => Some((BinOp::Lt, 5, 6)),
                        "LE" => Some((BinOp::Le, 5, 6)),
                        "GT" => Some((BinOp::Gt, 5, 6)),
                        "GE" => Some((BinOp::Ge, 5, 6)),
                        _ => None,
                    },
                    Dialect::Eviews => match low.as_str() {
                        "and" => Some((BinOp::And, 3, 4)),
                        "or" => Some((BinOp::Or, 1, 2)),
                        _ => None,
                    },
                    Dialect::Stata => None,
                };
                return word_op;
            }
            _ => return None,
        };
        Some((op, l_bp, r_bp))
    }

    fn parse_unary(&mut self) -> ParseResult<Expr> {
        if self.eat_sym("-") {
            // The power operator binds tighter than the unary minus.
            return Ok(Expr::Neg(Box::new(self.parse_bp(11)?)));
        }
        if self.eat_sym("!") {
            return Ok(Expr::Not(Box::new(self.parse_bp(13)?)));
        }
        let not_word = match self.dialect {
            Dialect::Spss => self.eat_word("NOT"),
            Dialect::Eviews => self.eat_word("not"),
            Dialect::Stata => false,
        };
        if not_word {
            return Ok(Expr::Not(Box::new(self.parse_bp(13)?)));
        }
        self.parse_atom()
    }

    fn parse_call_args(&mut self) -> ParseResult<Vec<Expr>> {
        self.expect_sym("(")?;
        let mut args = Vec::new();
        if self.eat_sym(")") {
            return Ok(args);
        }
        loop {
            args.push(self.parse_expr()?);
            if self.eat_sym(",") {
                continue;
            }
            self.expect_sym(")")?;
            return Ok(args);
        }
    }

    fn fn_kind(name: &str) -> Option<FnKind> {
        match name.to_ascii_lowercase().as_str() {
            "abs" => Some(FnKind::Abs),
            "sqrt" => Some(FnKind::Sqrt),
            "log" | "ln" => Some(FnKind::Log),
            "log10" | "lg10" => Some(FnKind::Log10),
            "exp" => Some(FnKind::Exp),
            "min" => Some(FnKind::Min),
            "max" => Some(FnKind::Max),
            _ => None,
        }
    }

    fn agg_kind(name: &str) -> Option<AggKind> {
        match name.to_ascii_lowercase().as_str() {
            "mean" => Some(AggKind::Mean),
            "sum" => Some(AggKind::Sum),
            "sd" => Some(AggKind::Sd),
            "var" => Some(AggKind::Var),
            "min" => Some(AggKind::Min),
            "max" => Some(AggKind::Max),
            _ => None,
        }
    }

    fn parse_atom(&mut self) -> ParseResult<Expr> {
        let Some(token) = self.bump() else {
            return self.err_expected("nilai", "a value");
        };
        let line = token.line;
        match token.tok {
            Tok::Num(v) => Ok(Expr::Num(v)),
            Tok::Sym("(") => {
                let inner = self.parse_expr()?;
                self.expect_sym(")")?;
                Ok(inner)
            }
            Tok::Sym("@") => {
                let Some(Token {
                    tok: Tok::Word(fname),
                    ..
                }) = self.bump()
                else {
                    return self
                        .err_expected("nama fungsi setelah `@`", "a function name after `@`");
                };
                if let Some(kind) = Self::agg_kind(&fname) {
                    self.expect_sym("(")?;
                    let var = self.expect_name()?;
                    self.expect_sym(")")?;
                    return Ok(Expr::Agg(kind, var));
                }
                if let Some(kind) = Self::fn_kind(&fname) {
                    let args = self.parse_call_args()?;
                    return self.checked_call(line, kind, &fname, args);
                }
                self.fail(
                    line,
                    format!("Fungsi `@{fname}` berada di luar subset yang didukung."),
                    format!("The function `@{fname}` is outside the supported subset."),
                )
            }
            Tok::Word(w) => {
                if self.peek_sym("(") {
                    let Some(kind) = Self::fn_kind(&w) else {
                        return self.fail(
                            line,
                            format!("Fungsi `{w}` berada di luar subset yang didukung."),
                            format!("The function `{w}` is outside the supported subset."),
                        );
                    };
                    let args = self.parse_call_args()?;
                    return self.checked_call(line, kind, &w, args);
                }
                Ok(Expr::Var(self.norm(&w)))
            }
            _ => self.fail(
                line,
                "Nilai diharapkan.".to_string(),
                "Expected a value.".to_string(),
            ),
        }
    }

    fn checked_call(
        &self,
        line: usize,
        kind: FnKind,
        fname: &str,
        args: Vec<Expr>,
    ) -> ParseResult<Expr> {
        let arity_ok = match kind {
            FnKind::Min | FnKind::Max => args.len() >= 2,
            _ => args.len() == 1,
        };
        if !arity_ok {
            return self.fail(
                line,
                format!("Jumlah argumen fungsi `{fname}` salah."),
                format!("Wrong number of arguments for the function `{fname}`."),
            );
        }
        Ok(Expr::Call(kind, args))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(source: &str, dialect: Dialect) -> Stmt {
        let program = parse_program(source, dialect).expect("parses");
        assert_eq!(program.stmts.len(), 1);
        program.stmts[0].stmt.clone()
    }

    #[test]
    fn stata_generate_with_condition() {
        let stmt = first("generate w = 2*x + z if g == 1\n", Dialect::Stata);
        match stmt {
            Stmt::Assign {
                var,
                cond: Some(_),
                mode: AssignMode::CreateOnly,
                ..
            } => assert_eq!(var, "w"),
            other => panic!("unexpected statement {other:?}"),
        }
    }

    #[test]
    fn stata_rejects_single_equal_in_expression() {
        assert!(parse_program("generate w = x = 1\n", Dialect::Stata).is_err());
    }

    #[test]
    fn spss_compute_and_if() {
        let stmt = first("COMPUTE W = 2*X + Z.", Dialect::Spss);
        assert!(matches!(stmt, Stmt::Assign { .. }));
        let stmt = first("IF (G EQ 1) W = W + 1.", Dialect::Spss);
        match stmt {
            Stmt::Assign { cond: Some(_), .. } => {}
            other => panic!("unexpected statement {other:?}"),
        }
    }

    #[test]
    fn eviews_equation_with_constant() {
        let stmt = first("equation eq1.ls y c x\n", Dialect::Eviews);
        match stmt {
            Stmt::Regress {
                y,
                xs,
                constant: true,
                ..
            } => {
                assert_eq!(y, "y");
                assert_eq!(xs, ["x"]);
            }
            other => panic!("unexpected statement {other:?}"),
        }
    }

    #[test]
    fn eviews_scalar_aggregate() {
        let stmt = first("scalar mx = @mean(x)\n", Dialect::Eviews);
        assert!(matches!(stmt, Stmt::ScalarAssign { .. }));
    }

    #[test]
    fn unknown_command_is_an_error_with_line() {
        let err = parse_program("\n\nfrobnicate x\n", Dialect::Stata).expect_err("must fail");
        assert_eq!(err.line, 3);
        assert!(err.message_en.contains("frobnicate"));
    }
}
