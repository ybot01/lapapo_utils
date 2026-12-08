#[derive(Debug)]
pub enum GlobalError {
    Const(&'static str),
    NonConst(String)
}

impl<T: ToString> From<T> for GlobalError{
    fn from(value: T) -> Self {
        Self::NonConst(value.to_string())
    }
}

impl GlobalError{
    pub fn to_string(&self) -> String{
        match self{
            Self::Const(value) => value.to_string(),
            Self::NonConst(value) => value.clone()
        }
    }
}

pub type GlobalResult<T> = Result<T, GlobalError>;

/*impl Display for GlobalError{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self{
            Self::Const(value) => write!(f, "{}", value),
            Self::NonConst(value) => write!(f, "{}", value)
        }
    }
}*/

impl GlobalError{
    pub const RETURNED_NONE: Self = Self::Const("returned none");
}