use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Erro de rede: {0}")]
    Network(#[from] reqwest::Error),

    #[error("Erro de I/O: {0}")]
    Io(#[from] std::io::Error),

    #[error("Erro de serialização: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Erro na API Proton ({code}): {message}")]
    ProtonApi { code: i64, message: String },

    #[error("Autenticação em duas etapas (2FA) necessária")]
    TwoFactorRequired,

    #[error("Erro criptográfico SRP: {0}")]
    Srp(String),

    #[error("Configuração inválida: {0}")]
    Config(String),

    #[error("WireSock não encontrado no sistema")]
    WireSockNotFound,

    #[error("Falha ao executar WireSock: {0}")]
    WireSockExecution(String),

    #[error("Erro no cofre de credenciais: {0}")]
    Vault(String),
}

impl From<AppError> for String {
    fn from(err: AppError) -> Self {
        err.to_string()
    }
}
