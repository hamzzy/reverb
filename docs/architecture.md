# Agentic Search - Architecture Documentation

## System Overview

The Agentic Search system is a production-ready Elasticsearch drop-in replacement that uses an ~8B parameter LLM for intelligent query rewriting and agentic search. The system is designed to handle enterprise-scale workloads with sub-200ms p95 latency.

## Architecture Components

### 1. API Gateway (Rust)
**Purpose**: Elasticsearch REST API compatibility layer with enterprise features

**Key Features**:
- Full Elasticsearch REST API compatibility
- Authentication (API keys, JWT, mTLS)
- Rate limiting per tenant
- Request validation and sanitization
- OpenTelemetry tracing
- Prometheus metrics

**Technology Stack**:
- Axum web framework
- Tower middleware stack
- Redis for rate limiting state
- JWT for authentication

### 2. Query Orchestrator (Rust)
**Purpose**: Agentic search loop with intelligent query rewriting and adaptive retry logic

**Key Features**:
- State machine-based query pipeline
- LLM query rewriting with multiple strategies
- Semantic caching with Redis
- Circuit breakers for external services
- Result quality evaluation
- Adaptive retry logic (max 3 iterations)
- Result fusion and re-ranking

**Technology Stack**:
- Tokio async runtime
- Elasticsearch client
- Redis client with clustering
- Circuit breaker pattern
- Concurrent data structures

### 3. LLM Service (Python)
**Purpose**: FastAPI service for LLM inference with vLLM/TGI integration

**Key Features**:
- vLLM/TGI model serving
- Query rewriting with prompt templates
- Result quality scoring
- Batch inference optimization
- GPU memory management
- Prometheus metrics

**Technology Stack**:
- FastAPI web framework
- vLLM for model serving
- Pydantic for data validation
- Async/await for concurrency

## Data Flow

### Agentic Search Loop

1. **Request Reception**: API Gateway receives Elasticsearch-compatible request
2. **Authentication**: Validate API key/JWT and extract tenant context
3. **Cache Lookup**: Check semantic cache for similar queries
4. **Query Analysis**: Extract intent, entities, and search strategy
5. **LLM Rewriting**: Generate optimized query variants
6. **Parallel Execution**: Execute original + rewritten queries against ES
7. **Quality Evaluation**: Score results and determine if retry needed
8. **Adaptive Retry**: If quality < threshold, retry with different strategy
9. **Result Fusion**: Merge and re-rank results from all iterations
10. **Response**: Return enriched results with debug headers

### Caching Strategy

- **Semantic Cache**: Vector similarity search for query embeddings
- **Result Cache**: Cached search results with TTL
- **Session Cache**: User session state and preferences
- **Rate Limit Cache**: Per-tenant rate limiting state

## Performance Characteristics

### Latency Targets
- **P95 Latency**: <200ms
- **P99 Latency**: <500ms
- **Cache Hit Latency**: <50ms

### Throughput Targets
- **Single Node**: 10,000+ QPS
- **Cluster**: 100,000+ QPS
- **Cache Hit Rate**: >70%

### Resource Requirements
- **API Gateway**: 2 CPU cores, 2GB RAM
- **Orchestrator**: 4 CPU cores, 4GB RAM
- **LLM Service**: 8 CPU cores, 32GB RAM, 1 GPU
- **Redis Cluster**: 6 nodes, 4GB RAM each
- **Elasticsearch**: 3 nodes, 8GB RAM each

## Deployment Architecture

### Kubernetes Deployment
- **Namespace**: `agentic-search`
- **Auto-scaling**: HPA based on CPU/memory usage
- **Service Mesh**: Istio for traffic management
- **Storage**: Persistent volumes for models and data

### Monitoring Stack
- **Prometheus**: Metrics collection and alerting
- **Grafana**: Dashboards and visualization
- **Jaeger**: Distributed tracing
- **AlertManager**: Alert routing and notification

### Security
- **Network Policies**: Pod-to-pod communication restrictions
- **RBAC**: Role-based access control
- **Secrets Management**: Kubernetes secrets for sensitive data
- **TLS**: End-to-end encryption

## Scalability Considerations

### Horizontal Scaling
- **API Gateway**: Stateless, scales horizontally
- **Orchestrator**: Stateless, scales horizontally
- **LLM Service**: GPU-bound, scales with GPU nodes
- **Redis**: Cluster mode with sharding
- **Elasticsearch**: Multi-node cluster with sharding

### Vertical Scaling
- **GPU Memory**: Adjustable GPU memory utilization
- **Batch Size**: Configurable inference batch sizes
- **Cache Size**: Adjustable Redis memory limits
- **ES Heap**: Configurable JVM heap sizes

## Operational Considerations

### Health Checks
- **Liveness Probes**: HTTP health endpoints
- **Readiness Probes**: Service readiness checks
- **Startup Probes**: Long startup time handling

### Backup & Recovery
- **ES Snapshots**: Automated snapshot creation
- **Model Backups**: S3/GCS model storage
- **Configuration**: GitOps with Kustomize

### Disaster Recovery
- **Multi-region**: Cross-region deployment
- **Data Replication**: ES cross-cluster replication
- **Failover**: Automatic failover mechanisms

## Development Workflow

### Local Development
- **Docker Compose**: Full stack local environment
- **Hot Reload**: Development with auto-reload
- **Testing**: Unit, integration, and load tests

### CI/CD Pipeline
- **GitHub Actions**: Automated testing and building
- **Docker Registry**: Container image management
- **Kubernetes**: Automated deployment

### Code Quality
- **Linting**: Automated code quality checks
- **Testing**: Comprehensive test coverage
- **Documentation**: Automated documentation generation
