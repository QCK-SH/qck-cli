use thiserror::Error;

#[derive(Error, Debug)]
pub enum CliError {
    #[error("Not authenticated. Run `qck auth login` or set QCK_API_KEY environment variable.")]
    NotAuthenticated,

    #[error("API error ({status}): {message}")]
    Api { status: u16, message: String },

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("Invalid URL \"{url}\" — must include protocol (https://...)")]
    InvalidUrl { url: String },

    #[error("{0}")]
    Validation(String),

    #[error("Config error: {0}")]
    Config(String),

    #[error("File error: {0}")]
    File(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),
}

impl CliError {
    pub fn exit_code(&self) -> i32 {
        match self {
            CliError::NotAuthenticated
            | CliError::InvalidUrl { .. }
            | CliError::Validation(_) => 1,
            CliError::Api { .. } => 2,
            CliError::Network(_) => 3,
            CliError::Config(_) => 4,
            CliError::File(_) | CliError::Csv(_) => 5,
            CliError::Json(_) => 6,
        }
    }
}
