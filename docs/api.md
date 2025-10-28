# Agentic Search - API Documentation

## Overview

The Agentic Search system provides a drop-in replacement for Elasticsearch with enhanced intelligent search capabilities. All standard Elasticsearch REST API endpoints are supported, with additional features for agentic search.

## Base URL

```
http://localhost:9200
```

## Authentication

The API supports multiple authentication methods:

### API Key Authentication
```bash
curl -H "Authorization: ApiKey <your-api-key>" \
     -X POST "http://localhost:9200/_search"
```

### JWT Authentication
```bash
curl -H "Authorization: Bearer <your-jwt-token>" \
     -X POST "http://localhost:9200/_search"
```

### mTLS Authentication
```bash
curl --cert client.crt --key client.key \
     -X POST "http://localhost:9200/_search"
```

## Standard Elasticsearch Endpoints

### Search API

#### Single Search
```bash
POST /<index>/_search
POST /_search
```

**Request Body:**
```json
{
  "query": {
    "match": {
      "title": "laptop programming"
    }
  },
  "size": 10
}
```

**Response:**
```json
{
  "took": 45,
  "timed_out": false,
  "_shards": {
    "total": 1,
    "successful": 1,
    "skipped": 0,
    "failed": 0
  },
  "hits": {
    "total": {
      "value": 100,
      "relation": "eq"
    },
    "max_score": 1.0,
    "hits": [
      {
        "_index": "products",
        "_id": "1",
        "_score": 1.0,
        "_source": {
          "title": "Best Laptop for Programming",
          "content": "High performance laptop..."
        }
      }
    ]
  }
}
```

#### Multi-Search
```bash
POST /<index>/_msearch
POST /_msearch
```

**Request Body:**
```
{"index": "products"}
{"query": {"match": {"title": "laptop"}}}
{"index": "products"}
{"query": {"match": {"title": "desktop"}}}
```

### Bulk API
```bash
POST /_bulk
```

**Request Body:**
```
{"index": {"_index": "products", "_id": "1"}}
{"title": "Laptop", "price": 999}
{"index": {"_index": "products", "_id": "2"}}
{"title": "Desktop", "price": 799}
```

### Index Management
```bash
# Create index
PUT /<index>

# Get index mapping
GET /<index>/_mapping

# Delete index
DELETE /<index>
```

## Enhanced Features

### Debug Headers

All responses include debug headers for monitoring and troubleshooting:

```
X-Search-Iterations: 2
X-Cache-Hit: false
X-Strategy: hybrid_semantic_expansion
X-Quality-Score: 0.87
X-Trace-ID: abc123-def456
X-Query-Rewrites: 3
X-LLM-Inference-Time: 45ms
```

### Query Rewriting

The system automatically rewrites queries using LLM intelligence. You can control this behavior:

#### Enable Debug Mode
```bash
curl -H "X-Debug-Mode: true" \
     -X POST "http://localhost:9200/_search" \
     -d '{"query": {"match": {"title": "good computer coding"}}}'
```

#### Disable LLM Rewriting
```bash
curl -H "X-Disable-LLM: true" \
     -X POST "http://localhost:9200/_search" \
     -d '{"query": {"match": {"title": "laptop"}}}'
```

### Quality Thresholds

Set custom quality thresholds for query rewriting:

```bash
curl -H "X-Quality-Threshold: 0.9" \
     -X POST "http://localhost:9200/_search" \
     -d '{"query": {"match": {"title": "laptop"}}}'
```

## LLM Service API

The LLM service provides additional endpoints for query rewriting and evaluation:

### Query Rewriting
```bash
POST http://localhost:8000/api/v1/rewrite
```

**Request:**
```json
{
  "query": "best laptop for programming",
  "context": {
    "index": "products",
    "schema": {
      "title": "text",
      "price": "integer"
    }
  },
  "iteration": 1
}
```

**Response:**
```json
{
  "original_query": "best laptop for programming",
  "rewrites": [
    {
      "es_query": {
        "bool": {
          "must": [
            {"match": {"title": "laptop"}},
            {"match": {"title": "programming"}}
          ],
          "should": [
            {"match": {"title": "computer"}},
            {"match": {"title": "development"}}
          ]
        }
      },
      "reasoning": "Expanded with synonyms and related terms",
      "strategy": "semantic_expansion"
    }
  ],
  "iteration": 1
}
```

### Result Evaluation
```bash
POST http://localhost:8000/api/v1/evaluate
```

**Request:**
```json
{
  "query": "laptop programming",
  "results": [
    {
      "_score": 1.0,
      "_source": {
        "title": "Best Laptop for Programming"
      }
    }
  ],
  "expected_quality_score": 0.8
}
```

**Response:**
```json
{
  "quality_score": 0.85,
  "should_retry": false,
  "issues": [],
  "suggestions": ["Consider adding price filters"]
}
```

## Health Endpoints

### API Gateway Health
```bash
GET http://localhost:9200/health
```

**Response:**
```json
{
  "status": "healthy",
  "timestamp": "2024-01-01T00:00:00Z",
  "services": {
    "orchestrator": "healthy",
    "redis": "healthy",
    "elasticsearch": "healthy"
  }
}
```

### LLM Service Health
```bash
GET http://localhost:8000/api/v1/health
```

**Response:**
```json
{
  "status": "healthy",
  "model": "/models/llama-8b-search",
  "gpu_available": true,
  "memory_usage": "8.5GB/16GB"
}
```

## Metrics Endpoints

### Prometheus Metrics
```bash
GET http://localhost:9200/metrics
GET http://localhost:8000/api/v1/metrics
```

## Rate Limiting

The API implements per-tenant rate limiting:

- **Default**: 1000 requests per minute
- **Headers**: `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset`
- **Response**: `429 Too Many Requests` when exceeded

## Error Handling

### Standard Error Response
```json
{
  "error": {
    "type": "search_phase_execution_exception",
    "reason": "all shards failed",
    "phase": "query",
    "grouped": true,
    "failed_shards": [
      {
        "shard": 0,
        "index": "products",
        "node": "node1",
        "reason": {
          "type": "query_shard_exception",
          "reason": "failed to create query"
        }
      }
    ]
  },
  "status": 400
}
```

### Custom Error Codes
- `AGENTIC_SEARCH_ERROR`: LLM service error
- `CACHE_ERROR`: Cache service error
- `QUALITY_THRESHOLD_NOT_MET`: Query quality below threshold
- `MAX_ITERATIONS_EXCEEDED`: Maximum retry iterations reached

## Examples

### Basic Search
```bash
curl -X POST "http://localhost:9200/products/_search" \
  -H "Content-Type: application/json" \
  -d '{
    "query": {
      "match": {
        "title": "laptop"
      }
    }
  }'
```

### Complex Query with Filters
```bash
curl -X POST "http://localhost:9200/products/_search" \
  -H "Content-Type: application/json" \
  -d '{
    "query": {
      "bool": {
        "must": [
          {"match": {"title": "laptop"}}
        ],
        "filter": [
          {"range": {"price": {"lte": 1000}}}
        ]
      }
    },
    "aggs": {
      "price_ranges": {
        "range": {
          "field": "price",
          "ranges": [
            {"to": 500},
            {"from": 500, "to": 1000},
            {"from": 1000}
          ]
        }
      }
    }
  }'
```

### Search with Aggregations
```bash
curl -X POST "http://localhost:9200/products/_search" \
  -H "Content-Type: application/json" \
  -d '{
    "query": {"match_all": {}},
    "aggs": {
      "categories": {
        "terms": {
          "field": "category.keyword"
        }
      }
    },
    "size": 0
  }'
```
