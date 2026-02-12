pub enum ErrCode{
    UserNotFound,
    InvalidUser,
}

impl ErrCode {
    pub fn code(&self) -> i32 {
        match self {
            ErrCode::UserNotFound => 4004,
            ErrCode::InvalidUser => 4003,
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            ErrCode::UserNotFound => "User not found",
            ErrCode::InvalidUser => "Invalid user",
        }
    }
}