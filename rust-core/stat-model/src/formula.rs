use std::fmt;

use crate::design_error::DesignError;

const MAX_DEPTH: usize = 50;
const MAX_TERMS: usize = 2_000;

/// Something that contributes columns to a design matrix.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Factor {
    /// Numbers as they are, or categories, depending on the variable.
    Variable(String),
    /// Categories, also if the variable is numeric.
    Categories(String),
    /// Orthogonal polynomials of the degrees 1 to `degree`.
    Polynomial { variable: String, degree: usize },
    /// Restricted cubic spline with this number of knots.
    RestrictedCubic { variable: String, knots: usize },
    /// Cubic B-spline with this number of columns.
    BSpline { variable: String, columns: usize },
}

impl Factor {
    pub fn variable(&self) -> &str {
        match self {
            Self::Variable(variable)
            | Self::Categories(variable)
            | Self::Polynomial { variable, .. }
            | Self::RestrictedCubic { variable, .. }
            | Self::BSpline { variable, .. } => variable,
        }
    }
}

impl fmt::Display for Factor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Variable(variable) => write!(f, "{variable}"),
            Self::Categories(variable) => write!(f, "factor({variable})"),
            Self::Polynomial { variable, degree } => write!(f, "poly({variable}, {degree})"),
            Self::RestrictedCubic { variable, knots } => write!(f, "rcs({variable}, {knots})"),
            Self::BSpline { variable, columns } => write!(f, "bs({variable}, {columns})"),
        }
    }
}

/// A model formula such as `y ~ a * b + poly(x, 2)`.
///
/// ```
/// use stat_model::Formula;
///
/// let formula = Formula::parse("score ~ (group + time) ^ 2 - 1").unwrap();
/// assert_eq!(formula.response(), Some("score"));
/// assert!(!formula.intercept());
/// assert_eq!(formula.term_names(), ["group", "time", "group:time"]);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Formula {
    response: Option<String>,
    intercept: bool,
    factors: Vec<Factor>,
    terms: Vec<Vec<usize>>,
}

impl Formula {
    /// The language is described in `docs/literature/design.md`.
    pub fn parse(text: &str) -> Result<Self, DesignError> {
        let tokens = tokens(text)?;
        let mut parser = Parser {
            tokens,
            next: 0,
            end: text.chars().count(),
            factors: Vec::new(),
        };
        let tildes = parser
            .tokens
            .iter()
            .filter(|t| t.1 == Token::Symbol('~'))
            .count();
        let mut response = None;
        if tildes == 1 {
            if let Some(Token::Name(name)) = parser.peek().cloned() {
                parser.next += 1;
                response = Some(name);
            }
            parser.expect('~', "the response has to be a single variable")?;
        }
        let mut terms = parser.sum(vec![Vec::new()], 0)?;
        if parser.next < parser.tokens.len() {
            return Err(parser.error("this does not belong here"));
        }
        let all = terms.len();
        terms.retain(|term| !term.is_empty());
        Ok(Self::assemble(
            response,
            all > terms.len(),
            parser.factors,
            terms,
        ))
    }

    /// A model with these terms, given as sets of positions in `factors`.
    pub fn new(
        response: Option<String>,
        intercept: bool,
        factors: Vec<Factor>,
        terms: Vec<Vec<usize>>,
    ) -> Result<Self, DesignError> {
        if terms.iter().flatten().any(|&f| f >= factors.len()) {
            return Err(DesignError::Shape(
                "a term refers to a factor that does not exist",
            ));
        }
        let mut sets: Vec<Vec<usize>> = Vec::new();
        for mut term in terms {
            term = union(&term, &[]);
            if !term.is_empty() && !contains(&sets, &term) {
                sets.push(term);
            }
        }
        Ok(Self::assemble(response, intercept, factors, sets))
    }

    /// Lower-order terms first, and only the factors that occur.
    fn assemble(
        response: Option<String>,
        intercept: bool,
        factors: Vec<Factor>,
        mut terms: Vec<Vec<usize>>,
    ) -> Self {
        terms.sort_by_key(Vec::len);
        let used: Vec<usize> = (0..factors.len())
            .filter(|f| terms.iter().any(|t| t.contains(f)))
            .collect();
        for factor in terms.iter_mut().flatten() {
            *factor = used.iter().position(|u| u == factor).unwrap_or(0);
        }
        let factors = (factors.into_iter().enumerate())
            .filter(|(f, _)| used.contains(f))
            .map(|(_, factor)| factor)
            .collect();
        Self {
            response,
            intercept,
            factors,
            terms,
        }
    }

    pub fn response(&self) -> Option<&str> {
        self.response.as_deref()
    }

    pub fn intercept(&self) -> bool {
        self.intercept
    }

    pub fn factors(&self) -> &[Factor] {
        &self.factors
    }

    /// Positions of the factors of every term, without the constant.
    pub fn terms(&self) -> &[Vec<usize>] {
        &self.terms
    }

    pub fn term_name(&self, term: usize) -> String {
        let names: Vec<String> = self.terms[term]
            .iter()
            .map(|&f| self.factors[f].to_string())
            .collect();
        names.join(":")
    }

    pub fn term_names(&self) -> Vec<String> {
        (0..self.terms.len()).map(|t| self.term_name(t)).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Name(String),
    Number(usize),
    /// One character; `^` also stands for `**`.
    Symbol(char),
}

/// Tokens with their positions in characters.
fn tokens(text: &str) -> Result<Vec<(usize, Token)>, DesignError> {
    let characters: Vec<char> = text.chars().collect();
    let is_name = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
    let mut result = Vec::new();
    let mut i = 0;
    while i < characters.len() {
        let start = i;
        let c = characters[i];
        let token = if c.is_whitespace() {
            i += 1;
            continue;
        } else if c == '`' {
            let mut name = String::new();
            loop {
                i += 1;
                match (characters.get(i), characters.get(i + 1)) {
                    (Some('`'), Some('`')) => {
                        name.push('`');
                        i += 1;
                    }
                    (Some('`'), _) => break,
                    (Some(c), _) => name.push(*c),
                    (None, _) => {
                        return Err(DesignError::Syntax {
                            position: start,
                            message: "the closing backtick is missing",
                        });
                    }
                }
            }
            i += 1;
            Token::Name(name)
        } else if c.is_ascii_digit() || is_name(c) {
            while i < characters.len() && is_name(characters[i]) {
                i += 1;
            }
            let word: String = characters[start..i].iter().collect();
            if c.is_ascii_digit() {
                Token::Number(word.parse().map_err(|_| DesignError::Syntax {
                    position: start,
                    message: "a name that starts with a digit needs backticks, and numbers are whole",
                })?)
            } else {
                Token::Name(word)
            }
        } else if "~+-*/:^(),".contains(c) {
            i += 1;
            if c == '*' && characters.get(i) == Some(&'*') {
                i += 1;
                Token::Symbol('^')
            } else {
                Token::Symbol(c)
            }
        } else {
            return Err(DesignError::Syntax {
                position: start,
                message: "this character is not allowed; put unusual names in backticks",
            });
        };
        result.push((start, token));
    }
    Ok(result)
}

type Terms = Vec<Vec<usize>>;

/// The factors of both terms in the order in which they are written.
fn union(a: &[usize], b: &[usize]) -> Vec<usize> {
    let mut all = Vec::with_capacity(a.len() + b.len());
    for &factor in a.iter().chain(b) {
        if !all.contains(&factor) {
            all.push(factor);
        }
    }
    all
}

/// The order of the factors does not make a term different.
fn contains(terms: &[Vec<usize>], term: &[usize]) -> bool {
    (terms.iter()).any(|other| other.len() == term.len() && other.iter().all(|f| term.contains(f)))
}

struct Parser {
    tokens: Vec<(usize, Token)>,
    next: usize,
    /// Length of the text.
    end: usize,
    factors: Vec<Factor>,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.next).map(|t| &t.1)
    }

    fn error(&self, message: &'static str) -> DesignError {
        DesignError::Syntax {
            position: self.tokens.get(self.next).map_or(self.end, |t| t.0),
            message,
        }
    }

    fn take(&mut self, symbol: char) -> bool {
        let found = self.peek() == Some(&Token::Symbol(symbol));
        self.next += usize::from(found);
        found
    }

    fn expect(&mut self, symbol: char, message: &'static str) -> Result<(), DesignError> {
        if self.take(symbol) {
            Ok(())
        } else {
            Err(self.error(message))
        }
    }

    /// Adds the items of a sum to `terms`.
    fn sum(&mut self, mut terms: Terms, depth: usize) -> Result<Terms, DesignError> {
        if depth > MAX_DEPTH {
            return Err(self.error("the parentheses are nested too deeply"));
        }
        let mut add = !self.take('-');
        if add {
            self.take('+');
        }
        loop {
            if self.peek() == Some(&Token::Number(0)) {
                if !add {
                    return Err(self.error("0 cannot be subtracted; write + 1 for the constant"));
                }
                self.next += 1;
                terms.retain(|term| !term.is_empty());
            } else {
                let item = self.item(depth)?;
                if add {
                    self.join(&mut terms, item)?;
                } else {
                    terms.retain(|term| !contains(&item, term));
                }
            }
            add = self.take('+');
            if !add && !self.take('-') {
                return Ok(terms);
            }
        }
    }

    fn join(&self, terms: &mut Terms, more: Terms) -> Result<(), DesignError> {
        for term in more {
            if !contains(terms, &term) {
                terms.push(term);
            }
        }
        if terms.len() > MAX_TERMS {
            return Err(self.error("the formula has too many terms"));
        }
        Ok(())
    }

    fn item(&mut self, depth: usize) -> Result<Terms, DesignError> {
        let mut left = self.nest(depth)?;
        loop {
            if self.take('*') {
                let right = self.nest(depth)?;
                left = self.cross(left, &right)?;
            } else if self.take('/') {
                let right = self.nest(depth)?;
                let all = left.iter().fold(Vec::new(), |all, term| union(&all, term));
                let nested = self.interact(&[all], &right)?;
                self.join(&mut left, nested)?;
            } else {
                return Ok(left);
            }
        }
    }

    /// `a * b`
    fn cross(&self, mut left: Terms, right: &Terms) -> Result<Terms, DesignError> {
        let both = self.interact(&left, right)?;
        self.join(&mut left, right.clone())?;
        self.join(&mut left, both)?;
        Ok(left)
    }

    /// `a : b`
    fn interact(&self, left: &[Vec<usize>], right: &Terms) -> Result<Terms, DesignError> {
        let mut result = Vec::new();
        for a in left {
            for b in right {
                self.join(&mut result, vec![union(a, b)])?;
            }
        }
        Ok(result)
    }

    fn nest(&mut self, depth: usize) -> Result<Terms, DesignError> {
        let mut left = self.power(depth)?;
        while self.take(':') {
            let right = self.power(depth)?;
            left = self.interact(&left, &right)?;
        }
        Ok(left)
    }

    fn power(&mut self, depth: usize) -> Result<Terms, DesignError> {
        let base = self.atom(depth)?;
        if !self.take('^') {
            return Ok(base);
        }
        let Some(&Token::Number(n @ 1..)) = self.peek() else {
            return Err(self.error("the power has to be a positive whole number"));
        };
        self.next += 1;
        let mut result = base.clone();
        for _ in 1..n {
            let before = result.len();
            result = self.cross(result, &base)?;
            if result.len() == before {
                break;
            }
        }
        Ok(result)
    }

    fn atom(&mut self, depth: usize) -> Result<Terms, DesignError> {
        if self.take('(') {
            let terms = self.sum(Vec::new(), depth + 1)?;
            self.expect(')', "a closing parenthesis is missing")?;
            return Ok(terms);
        }
        match self.peek().cloned() {
            Some(Token::Number(1)) => {
                self.next += 1;
                Ok(vec![Vec::new()])
            }
            Some(Token::Number(_)) => Err(self.error("only 0 and 1 can stand for a term")),
            Some(Token::Name(name)) => {
                self.next += 1;
                let factor = if self.take('(') {
                    self.function(&name)?
                } else {
                    Factor::Variable(name)
                };
                let position = self.factors.iter().position(|f| *f == factor);
                let position = position.unwrap_or_else(|| {
                    self.factors.push(factor);
                    self.factors.len() - 1
                });
                Ok(vec![vec![position]])
            }
            _ => Err(self.error("a variable is expected here")),
        }
    }

    /// The part after the opening parenthesis.
    fn function(&mut self, name: &str) -> Result<Factor, DesignError> {
        let known = ["factor", "poly", "rcs", "bs"];
        if !known.contains(&name) {
            self.next -= 2;
            return Err(self.error("the functions are factor, poly, rcs and bs"));
        }
        let Some(Token::Name(variable)) = self.peek().cloned() else {
            return Err(self.error("a variable is expected here"));
        };
        self.next += 1;
        let mut number = 0;
        if name != "factor" {
            self.expect(',', "a number is missing, as in poly(x, 2)")?;
            let Some(&Token::Number(value)) = self.peek() else {
                return Err(self.error("a whole number is expected here"));
            };
            self.next += 1;
            number = value;
        }
        self.expect(')', "a closing parenthesis is missing")?;
        Ok(match name {
            "factor" => Factor::Categories(variable),
            "poly" => Factor::Polynomial {
                variable,
                degree: number,
            },
            "rcs" => Factor::RestrictedCubic {
                variable,
                knots: number,
            },
            _ => Factor::BSpline {
                variable,
                columns: number,
            },
        })
    }
}
