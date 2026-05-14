use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    cli::SearchArgs,
    credential::load_credential,
    provider::{RAGAAS_API_KEY_HEADER, RAGAAS_SEARCH_ENDPOINT, ensure_ragaas_provider},
};

#[derive(Serialize)]
struct SearchResult {
    title: String,
    content: String,
    score: Value,
}

pub fn handle(args: SearchArgs) -> Result<()> {
    ensure_ragaas_provider(&args.provider)?;

    if args.query.trim().is_empty() {
        bail!("query cannot be empty");
    }

    if args.index.trim().is_empty() {
        bail!("--index cannot be empty");
    }

    if args.top_k == 0 {
        bail!("--top-k must be greater than 0");
    }

    let credential = load_credential()?;
    ensure_ragaas_provider(&credential.provider)?;
    if credential.auth_type != "api_key" {
        bail!(
            "unsupported credential auth_type '{}'",
            credential.auth_type
        );
    }

    let results = search_ragaas(&credential.api_key, &args)?;
    println!("{}", serde_json::to_string(&results)?);

    Ok(())
}

fn search_ragaas(api_key: &str, args: &SearchArgs) -> Result<Vec<SearchResult>> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .context("failed to create HTTP client")?;

    let response = client
        .post(RAGAAS_SEARCH_ENDPOINT)
        .header(RAGAAS_API_KEY_HEADER, api_key)
        .json(&json!({
            "query": args.query,
            "index": args.index,
            "top_k": args.top_k
        }))
        .send()
        .context("failed to call RAGaaS search endpoint")?
        .error_for_status()
        .context("RAGaaS search request failed")?;

    let payload: Value = response
        .json()
        .context("RAGaaS search response was not valid JSON")?;

    normalize_search_results(payload)
}

fn normalize_search_results(payload: Value) -> Result<Vec<SearchResult>> {
    let items = match payload {
        Value::Array(items) => items,
        Value::Object(mut object) => match object.remove("results") {
            Some(Value::Array(items)) => items,
            _ => match object.remove("data") {
                Some(Value::Array(items)) => items,
                _ => bail!("RAGaaS response must be an array or contain a results/data array"),
            },
        },
        _ => bail!("RAGaaS response must be an array or contain a results/data array"),
    };

    items
        .into_iter()
        .map(|item| {
            let object = item
                .as_object()
                .ok_or_else(|| anyhow!("RAGaaS result item must be a JSON object"))?;

            Ok(SearchResult {
                title: json_string_field(object, "title"),
                content: json_string_field(object, "content"),
                score: object.get("score").cloned().unwrap_or(Value::Null),
            })
        })
        .collect()
}

fn json_string_field(object: &serde_json::Map<String, Value>, field: &str) -> String {
    object
        .get(field)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_array_response() {
        let payload = json!([
            {
                "title": "Doc A",
                "content": "Body",
                "score": 0.92
            }
        ]);

        let results = normalize_search_results(payload).unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Doc A");
        assert_eq!(results[0].content, "Body");
        assert_eq!(results[0].score, json!(0.92));
    }

    #[test]
    fn normalizes_wrapped_results_response() {
        let payload = json!({
            "results": [
                {
                    "title": "Doc B",
                    "content": "Chunk",
                    "score": 1
                }
            ]
        });

        let results = normalize_search_results(payload).unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Doc B");
        assert_eq!(results[0].content, "Chunk");
        assert_eq!(results[0].score, json!(1));
    }
}
