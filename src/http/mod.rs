use crate::error::IndexNowError;

#[derive(Default, Debug)]
pub(crate) struct HttpClient {}

impl HttpClient {
    pub async fn post<U>(url: &str, params: U) -> Result<(), IndexNowError>
    where
        U: serde::Serialize,
    {
        let response = reqwest::Client::new()
            .post(url)
            .json(&params)
            .send()
            .await
            .map_err(|err| IndexNowError::Connection(err.to_string()))?;
        let status = response.status().as_u16();
        let body = response
            .text()
            .await
            .map_err(|err| IndexNowError::Connection(err.to_string()))?;
        check_status(status, body)
    }
}

/// IndexNow answers 200 (OK) or 202 (Accepted, key validation pending) on success.
fn check_status(status: u16, body: String) -> Result<(), IndexNowError> {
    match status {
        200 | 202 => Ok(()),
        code => Err(IndexNowError::Status { code, body }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_and_accepted_are_success() {
        assert_eq!(check_status(200, String::new()), Ok(()));
        assert_eq!(check_status(202, String::new()), Ok(()));
    }

    #[test]
    fn other_status_returns_code_and_body() {
        let err = check_status(422, "Invalid URL".to_string()).unwrap_err();
        assert_eq!(
            err,
            IndexNowError::Status {
                code: 422,
                body: "Invalid URL".to_string()
            }
        );
        assert_eq!(
            err.to_string(),
            "IndexNow API returned status 422: Invalid URL"
        );
    }
}
