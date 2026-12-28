use axum::{
    extract::{Request, State},
    http::header::AUTHORIZATION,
    middleware::Next,
    response::Response,
};
use subtle::ConstantTimeEq;

use super::{AppState, error::ApiError};

/// Shorter tokens are refused at startup because they can be guessed.
const MIN_LEN: usize = 32;

/// Client tokens, one per machine, so one can be revoked alone.
pub struct Tokens(Vec<String>);

impl Tokens {
    /// Reads a comma separated list.
    pub fn parse(list: &str) -> anyhow::Result<Self> {
        let tokens: Vec<_> = list.split(',').map(|t| t.trim().to_owned()).collect();
        anyhow::ensure!(
            tokens.iter().all(|t| t.len() >= MIN_LEN),
            "every client token needs at least {MIN_LEN} characters"
        );
        Ok(Self(tokens))
    }

    fn accepts(&self, given: &str) -> bool {
        let same = |token: &String| bool::from(token.as_bytes().ct_eq(given.as_bytes()));
        self.0.iter().any(same)
    }
}

pub async fn require_token(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let given = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok()?.strip_prefix("Bearer "));
    match given {
        Some(token) if state.tokens.accepts(token) => Ok(next.run(request).await),
        _ => Err(ApiError::Unauthorized),
    }
}

#[cfg(test)]
mod tests {
    use super::Tokens;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    #[test]
    fn accepts_only_listed_tokens() {
        let tokens = Tokens::parse(&format!("{A}, {B}")).unwrap();
        assert!(tokens.accepts(A) && tokens.accepts(B));
        assert!(!tokens.accepts("") && !tokens.accepts(&A[1..]));
    }

    #[test]
    fn refuses_empty_or_short_tokens() {
        for list in ["", "short", &format!("{A},")] {
            assert!(Tokens::parse(list).is_err(), "{list:?} was accepted");
        }
    }
}
