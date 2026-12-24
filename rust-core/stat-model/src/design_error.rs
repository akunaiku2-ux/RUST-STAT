use std::fmt;

/// Problems with a formula or the data that it refers to.
#[derive(Debug, Clone, PartialEq)]
pub enum DesignError {
    /// `position` counts characters from zero.
    Syntax {
        position: usize,
        message: &'static str,
    },
    Shape(&'static str),
    UnknownVariable(String),
    /// A polynomial or spline of categories.
    NotNumeric(String),
    NotFinite {
        variable: String,
        row: usize,
    },
    /// The variable has only one category in the complete rows.
    OneCategory(String),
    /// A reference category or a category of new data that the design does not have.
    UnknownCategory {
        variable: String,
        category: String,
    },
    /// The contrast matrix does not fit the number of categories or is singular with the constant.
    InvalidContrast(String),
    /// Too few different values, or a number of columns or knots that is not supported.
    InvalidBasis {
        variable: String,
        message: &'static str,
    },
    /// A B-spline is not defined outside the range of the data.
    OutsideRange {
        variable: String,
        row: usize,
    },
    /// All rows have missing values or no weight.
    NoRows,
    TooLarge {
        columns: usize,
    },
}

impl fmt::Display for DesignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { position, message } => {
                write!(f, "formula, character {}: {message}", position + 1)
            }
            Self::Shape(message) => write!(f, "{message}"),
            Self::UnknownVariable(name) => write!(f, "there is no variable {name}"),
            Self::NotNumeric(name) => write!(f, "{name} is not numeric"),
            Self::NotFinite { variable, row } => {
                write!(f, "{variable} is infinite in row {row}")
            }
            Self::OneCategory(name) => {
                write!(f, "{name} has only one category in the complete rows")
            }
            Self::UnknownCategory { variable, category } => {
                write!(f, "{variable} has no category {category}")
            }
            Self::InvalidContrast(name) => {
                write!(f, "the contrasts for {name} do not separate its categories")
            }
            Self::InvalidBasis { variable, message } => write!(f, "{variable}: {message}"),
            Self::OutsideRange { variable, row } => {
                write!(
                    f,
                    "{variable} is outside the range of the spline in row {row}"
                )
            }
            Self::NoRows => write!(f, "no row has values for all variables"),
            Self::TooLarge { columns } => {
                write!(
                    f,
                    "the design matrix would have {columns} columns, which is too many"
                )
            }
        }
    }
}

impl std::error::Error for DesignError {}
