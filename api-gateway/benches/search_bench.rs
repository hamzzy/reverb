use criterion::{criterion_group, criterion_main, Criterion};
use serde_json::json;

fn benchmark_search_request_parsing(c: &mut Criterion) {
    let search_request = json!({
        "query": {
            "bool": {
                "must": [
                    {"match": {"title": "test"}},
                    {"range": {"price": {"gte": 100}}}
                ]
            }
        },
        "size": 20,
        "from": 0,
        "sort": [
            {"_score": {"order": "desc"}},
            {"created_at": {"order": "desc"}}
        ],
        "aggs": {
            "price_ranges": {
                "range": {
                    "field": "price",
                    "ranges": [
                        {"to": 100},
                        {"from": 100, "to": 500},
                        {"from": 500}
                    ]
                }
            }
        }
    });

    c.bench_function("parse_search_request", |b| {
        b.iter(|| {
            let _: api_gateway::models::SearchRequest = serde_json::from_value(search_request.clone()).unwrap();
        })
    });
}

fn benchmark_error_creation(c: &mut Criterion) {
    c.bench_function("create_api_error", |b| {
        b.iter(|| {
            let _ = api_gateway::error::ApiError::bad_request("test error message");
        })
    });
}

criterion_group!(benches, benchmark_search_request_parsing, benchmark_error_creation);
criterion_main!(benches);
