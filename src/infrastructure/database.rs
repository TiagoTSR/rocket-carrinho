extern crate rusqlite;
extern crate dotenv;

use rusqlite::Connection;
use dotenv::dotenv;
use std::env;
use std::fmt;

#[derive(Debug)]
pub enum DatabaseError {
    CaminhoNaoConfigurado,
    FalhaAoAbrir(rusqlite::Error),
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CaminhoNaoConfigurado => write!(f, "DATABASE_PATH não está configurado."),
            Self::FalhaAoAbrir(error) => write!(f, "Não foi possível abrir o banco de dados: {error}"),
        }
    }
}

impl std::error::Error for DatabaseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::CaminhoNaoConfigurado => None,
            Self::FalhaAoAbrir(error) => Some(error),
        }
    }
}

pub fn establish_connection() -> Result<Connection, DatabaseError> {
    dotenv().ok();

    let database_path = env::var("DATABASE_PATH").map_err(|_| DatabaseError::CaminhoNaoConfigurado)?;
    
    Connection::open(database_path)
        .map_err(DatabaseError::FalhaAoAbrir)
}
