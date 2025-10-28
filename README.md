# Agentic Search System

An open-source, production-ready Elasticsearch drop-in replacement with an ~8B parameter LLM for intelligent query rewriting and agentic search. The system handles enterprise-scale workloads with sub-200ms p95 latency.

## Architecture Overview

The system consists of three main components:

1. **API Gateway (Rust)** - Elasticsearch REST API compatibility layer with authentication, rate limiting, and request validation
2. **Query Orchestrator (Rust)** - Agentic search loop with LLM query rewriting, caching, and adaptive retry logic
3. **LLM Service (Python)** - FastAPI service with vLLM/TGI for query rewriting and result evaluation

## Quick Start

### Prerequisites

- Rust 1.75+
- Python 3.11+
- Docker & Docker Compose
- Kubernetes (for production deployment)

### Development Setup

1. **Clone and setup environment:**
   ```bash
   git clone <repository-url>
   cd agentic-search
   make setup
   ```

2. **Start development environment:**
   ```bash
   make dev-up
   ```

3. **Run tests:**
   ```bash
   make test-all
   ```

### Production Deployment

```bash
# Deploy to Kubernetes
make deploy-prod
```

## Project Structure

```
agentic-search/
├── api-gateway/          # Rust API Gateway service
├── orchestrator/         # Rust Query Orchestrator
├── llm-service/         # Python LLM service
├── k8s/                 # Kubernetes configurations
├── monitoring/           # Prometheus, Grafana, Jaeger configs
├── scripts/             # Development and deployment scripts
├── docs/                # Documentation
└── docker-compose.yml   # Local development environment
```

## Features

- **Elasticsearch Compatibility**: Drop-in replacement with full REST API support
- **Intelligent Query Rewriting**: LLM-powered query optimization with multiple strategies
- **Agentic Search Loop**: Adaptive retry logic with quality evaluation
- **High Performance**: Sub-200ms p95 latency with caching and circuit breakers
- **Enterprise Ready**: Authentication, rate limiting, monitoring, and observability
- **Scalable**: Kubernetes-native with auto-scaling and multi-GPU support

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) for development guidelines and [docs/](docs/) for detailed documentation.

## License

MIT License - see [LICENSE](LICENSE) for details.
